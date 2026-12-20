#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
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
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_295394a8 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3701589a {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_3701589a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3701589a { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4c634254 {
pub f_0: Tstrata_types_TransitionResult,
pub f_1: Tstrata_kernel_evolution_PinBook,
}

impl Tstd_Tuple2_4c634254 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4c634254 { f_0: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } }, f_1: Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_676a67dc {
pub f_0: Tstrata_kernel_transition_Draft,
pub f_1: Arc<Vec<Arc<str>>>,
}

impl Tstd_Tuple2_676a67dc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_676a67dc { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_7892ccf0 {
pub f_0: Tstd_Tuple2_8c5ecf16,
pub f_1: Tstrata_kernel_evolution_Projection,
}

impl Tstd_Tuple2_7892ccf0 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_7892ccf0 { f_0: Tstd_Tuple2_8c5ecf16 { f_0: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") } }, f_1: 0u64 }, f_1: Tstrata_kernel_evolution_Projection { f_0: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_1: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_2: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_a1f209cb {
pub f_0: Tstrata_types_Result_a3dd50c8,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_a1f209cb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a1f209cb { f_0: Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_181949d9 {
pub f_0: Tstrata_types_Result_a3dd50c8,
pub f_1: Tstrata_kernel_transition_Draft,
pub f_2: Tstrata_kernel_evolution_PinBook,
}

impl Tstd_Tuple3_181949d9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_181949d9 { f_0: Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_2: Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_4d7ab815 {
pub f_0: u8,
pub f_1: Tstrata_types_TenantSchema,
pub f_2: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple3_4d7ab815 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_2: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_62490a0d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstrata_kernel_dependencies_Reads,
pub f_2: Tstrata_kernel_dependencies_Reads,
}

impl Tstd_Tuple3_62490a0d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_62490a0d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } }, f_2: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } } }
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
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_dependencies_ChangeClass,
pub f_2: Tstrata_kernel_dependencies_Footprint,
pub f_3: Tstd_Option_feeb1bd6,
pub f_4: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Tuple5_c2e1e322 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_c2e1e322 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) }, f_2: Tstrata_kernel_dependencies_Footprint { f_0: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } }, f_3: Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) }, f_4: Arc::new(Vec::new()) } }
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
pub f_2: Arc<str>,
pub f_3: Tstrata_kernel_dependencies_ChangeClass,
pub f_4: Tstd_Set_af8caed9,
}

impl Tstrata_kernel_dependencies_Assessment {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_Assessment { f_0: Tstrata_kernel_dependencies_Footprint { f_0: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } }, f_1: Arc::new(Vec::new()), f_2: Arc::<str>::from(""), f_3: Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) }, f_4: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } }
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
C1(Arc<str>),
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
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Row { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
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
pub struct Tstrata_kernel_rules_Lookup {
pub f_0: Tstrata_types_TenantState,
pub f_1: Tstrata_types_Coverage,
}

impl Tstrata_kernel_rules_Lookup {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_transition_Migration {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Arc<Vec<Arc<str>>>,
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
pub fn __nm_zero() -> Self { Tstrata_kernel_transition_Violation { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: Tstrata_types_Check { f_0: Arc::<str>::from(""), f_1: 0u8, f_2: Arc::<str>::from("") }, f_3: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(Tstd_Tuple2_4c634254 { f_0: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } }, f_1: Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_2: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } })) } }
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
C1(Arc<str>),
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 })) } }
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
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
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
return a0.f_0.clone();
}

fn k_std_map_empty_1508a53d__nm_init() -> Tstd_Map_3fb0a56e {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_295394a8>::new());
return Tstd_Map_3fb0a56e { f_0: t_0 };
}

pub fn k_std_map_empty_1508a53d() -> Tstd_Map_3fb0a56e {
thread_local! { static __NM_C: Tstd_Map_3fb0a56e = k_std_map_empty_1508a53d__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_4822490b__nm_init() -> Tstd_Map_f6f6da5f {
let mut t_0: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_7892ccf0>::new());
return Tstd_Map_f6f6da5f { f_0: t_0 };
}

pub fn k_std_map_empty_4822490b() -> Tstd_Map_f6f6da5f {
thread_local! { static __NM_C: Tstd_Map_f6f6da5f = k_std_map_empty_4822490b__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_ea108baa(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
return a0.f_0.clone();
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
return __nm_bofu((((t_0.len() as u64)) as u128));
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

pub fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("agent:");
}

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa(mut a0: Arc<Vec<Arc<str>>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u64 = 0u64;
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u64 = 0u64;
let mut x_21: Arc<str> = Arc::<str>::from("");
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
let mut r_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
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
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
x_6 = k_std_str_find_f01bda8b_u(t_2.clone(), Arc::<str>::from(":"));
t_7 = Big::S(0i64);
t_8 = __nm_blt(x_6.clone(), t_7);
if (t_8) != 0 {
r_33 = 1u8;
} else {
t_9 = Big::S(0i64);
t_10 = __nm_bofu(((__nm_sblen(&*(t_2.clone()))) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(x_6.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), t_9.clone()), x_6.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_11 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(x_6.clone())) as u64));
if ((((((__nm_sbound(&*(t_2.clone()), ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_2.clone()), t_11)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_12 = __nm_sslice(&*(t_2.clone()), ((__nm_btos(t_9)) as u64), ((__nm_btos(x_6.clone())) as u64));
t_13 = Big::S(1i64);
t_14 = __nm_badd(x_6.clone(), t_13);
t_15 = __nm_bofu(((__nm_sblen(&*(t_2.clone()))) as u128));
t_16 = __nm_bsub(t_15, x_6);
t_17 = Big::S(1i64);
t_18 = __nm_bsub(t_16, t_17);
t_19 = __nm_bofu(((__nm_sblen(&*(t_2.clone()))) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), t_14.clone())) | (__nm_blt(__nm_bsub(t_19.clone(), t_14.clone()), t_18.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_20 = (((__nm_btos(t_14.clone())) as u64)).wrapping_add(((__nm_btos(t_18.clone())) as u64));
if ((((((__nm_sbound(&*(t_2.clone()), ((__nm_btos(t_14.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_2.clone()), t_20)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_21 = __nm_sslice(&*(t_2.clone()), ((__nm_btos(t_14)) as u64), ((__nm_btos(t_18)) as u64));
t_22 = __nm_seq(&*(x_12.clone()), &*(Arc::<str>::from("read")));
t_23 = __nm_seq(&*(x_12.clone()), &*(Arc::<str>::from("create")));
t_24 = __nm_seq(&*(x_12.clone()), &*(Arc::<str>::from("update")));
t_25 = __nm_seq(&*(x_12), &*(Arc::<str>::from("delete")));
t_26 = ((t_24) | (t_25));
t_27 = ((t_23) | (t_26));
t_28 = ((t_22) | (t_27));
t_29 = ((t_28) ^ (1u8));
t_30 = __nm_bofu(((__nm_sblen(&*(x_21))) as u128));
t_31 = Big::S(0i64);
t_32 = __nm_beq(t_30, t_31);
r_33 = ((t_29) | (t_32));
}
if (r_33) != 0 {
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_2)) };
} else {
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_36 = r_34;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
r_36 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_36;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_agents_agent_named_60dd6bb0(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u64 = 0u64;
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(0u8);
t_2 = k_std_str_starts_with_27c40306_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(0u8);
t_5 = __nm_bofu(((__nm_sblen(&*(t_4))) as u128));
t_6 = a0.f_0.clone();
t_7 = __nm_bofu(((__nm_sblen(&*(t_6))) as u128));
t_8 = k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(0u8);
t_9 = __nm_bofu(((__nm_sblen(&*(t_8))) as u128));
t_10 = __nm_bsub(t_7, t_9);
t_11 = __nm_bofu(((__nm_sblen(&*(t_3.clone()))) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_11.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_11.clone(), t_5.clone()), t_10.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.agent_named", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_12 = (((__nm_btos(t_5.clone())) as u64)).wrapping_add(((__nm_btos(t_10.clone())) as u64));
if ((((((__nm_sbound(&*(t_3.clone()), ((__nm_btos(t_5.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_3.clone()), t_12)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.agent_named", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_13 = __nm_sslice(&*(t_3), ((__nm_btos(t_5)) as u64), ((__nm_btos(t_10)) as u64));
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
} else {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
return r_14;
}

pub fn k_strata_kernel_agents_approver_of_d0501944_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_HeldChange) -> Tstrata_types_CapabilityName {
let mut t_0: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_3: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
t_0 = k_strata_kernel_holds_rule_holding_1b376d7c_u(a0, a1, a2);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e1c79640::C0 => {
t_1 = k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(0u8);
r_3 = Tstrata_types_CapabilityName { f_0: t_1 };
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_8: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_9: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_32: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut v_52: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_53: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut v_59: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_60: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut v_66: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_67: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut v_73: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut v_75: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut v_81: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut v_87: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_95: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_96: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_97: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut r_105: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_108: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_109: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_110: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_111: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_112: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut r_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_122: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_123: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_124: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_125: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_126: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut r_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_135: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_136: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_137: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_138: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_139: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut v_145: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_146: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_147: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_148: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_149: u64 = 0u64;
let mut t_150: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_153: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_154: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_155: u8 = 0u8;
let mut t_156: u8 = 0u8;
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut r_161: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_162: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_163: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_164: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_167: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_168: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_170: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut v_176: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_177: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_178: u8 = 0u8;
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut r_184: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_185: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_186: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut v_192: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut v_198: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_199: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut v_219: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_220: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_221: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut v_227: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_228: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_229: u64 = 0u64;
let mut v_230: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut v_236: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_237: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_238: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut r_244: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = a1.f_0.clone();
t_3 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_4 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_3));
t_5 = __nm_cat(&*(t_2), &*(t_4));
t_6 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_5));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_6)) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
t_10 = a1.f_0.clone();
t_11 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_12 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_11));
t_13 = __nm_cat(&*(t_10), &*(t_12));
t_14 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_13));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_14)) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
t_17 = a1.f_0.clone();
t_18 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_19 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_18));
t_20 = __nm_cat(&*(t_17), &*(t_19));
t_21 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_20));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_21)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
t_26 = a1.f_0.clone();
t_27 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_28 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_27));
t_29 = __nm_cat(&*(t_26), &*(t_28));
t_30 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_29));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_30)) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
t_33 = a1.f_0.clone();
t_34 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_35 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_34));
t_36 = __nm_cat(&*(t_33), &*(t_35));
t_37 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_36));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = a1.f_0.clone();
t_41 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_42 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_41));
t_43 = __nm_cat(&*(t_40), &*(t_42));
t_44 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_43));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_44)) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = a1.f_0.clone();
t_48 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_49 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_48));
t_50 = __nm_cat(&*(t_47), &*(t_49));
t_51 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_50));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_51)) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
t_54 = a1.f_0.clone();
t_55 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_56 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_55));
t_57 = __nm_cat(&*(t_54), &*(t_56));
t_58 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_57));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_58)) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
t_61 = a1.f_0.clone();
t_62 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_63 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_62));
t_64 = __nm_cat(&*(t_61), &*(t_63));
t_65 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_64));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_65)) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
t_68 = a1.f_0.clone();
t_69 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_70 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_69));
t_71 = __nm_cat(&*(t_68), &*(t_70));
t_72 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_71));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_72)) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
v_75 = __f2.clone();
t_76 = a1.f_0.clone();
t_77 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_78 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_77));
t_79 = __nm_cat(&*(t_76), &*(t_78));
t_80 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_79));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_80)) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_81 = __f0.clone();
t_82 = a1.f_0.clone();
t_83 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_84 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_83));
t_85 = __nm_cat(&*(t_82), &*(t_84));
t_86 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_85));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_86)) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_87 = __f0.clone();
t_88 = a1.f_0.clone();
t_89 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_90 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_89));
t_91 = __nm_cat(&*(t_88), &*(t_90));
t_92 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_91));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_92)) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
t_95 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_96 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_97 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_93.clone())) };
t_98 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_95, t_96, t_97);
t_99 = ((t_98) ^ (1u8));
if (t_99) != 0 {
t_100 = a1.f_0.clone();
t_101 = v_93.f_0.clone();
t_102 = __nm_cat(&*(Arc::<str>::from(" does not allow creating a record of ")), &*(t_101));
t_103 = __nm_cat(&*(t_100), &*(t_102));
t_104 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_103));
r_105 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_104)) };
} else {
r_105 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_244 = r_105;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
v_108 = __f2.clone();
v_109 = __f3.clone();
t_110 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_111 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_112 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_106.clone())) };
t_113 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_110, t_111, t_112);
t_114 = ((t_113) ^ (1u8));
if (t_114) != 0 {
t_115 = a1.f_0.clone();
t_116 = v_106.f_0.clone();
t_117 = __nm_cat(&*(Arc::<str>::from(" does not allow updating a record of ")), &*(t_116));
t_118 = __nm_cat(&*(t_115), &*(t_117));
t_119 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_118));
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_119)) };
} else {
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_244 = r_120;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
t_124 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_125 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
t_126 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_121.clone())) };
t_127 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_124, t_125, t_126);
t_128 = ((t_127) ^ (1u8));
if (t_128) != 0 {
t_129 = a1.f_0.clone();
t_130 = v_121.f_0.clone();
t_131 = __nm_cat(&*(Arc::<str>::from(" does not allow deleting a record of ")), &*(t_130));
t_132 = __nm_cat(&*(t_129), &*(t_131));
t_133 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_132));
r_134 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_133)) };
} else {
r_134 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_244 = r_134;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
v_137 = __f2.clone();
v_138 = __f3.clone();
v_139 = __f4.clone();
t_140 = a1.f_0.clone();
t_141 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_142 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_141));
t_143 = __nm_cat(&*(t_140), &*(t_142));
t_144 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_143));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_144)) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_145 = __f0.clone();
v_146 = __f1.clone();
v_147 = __f2.clone();
v_148 = __f3.clone();
v_149 = __f4.clone();
t_150 = k_strata_kernel_agents_setting_capability_57ddfc6d(v_146);
{ let __nm_s = t_150;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_162 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_151 = __f0.clone();
t_152 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_153 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_151.clone())) };
t_154 = k_std_set_singleton_448112f6(t_153);
t_155 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, t_152, t_154);
t_156 = ((t_155) ^ (1u8));
if (t_156) != 0 {
t_157 = a1.f_0.clone();
t_158 = __nm_cat(&*(Arc::<str>::from(" does not hold the capability ")), &*(v_151));
t_159 = __nm_cat(&*(t_157), &*(t_158));
t_160 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_159));
r_161 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_160)) };
} else {
r_161 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_162 = r_161;
}
_ => {
__nm_trap();
}
}
}
r_244 = r_162;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
v_165 = __f2.clone();
t_166 = a0.f_5.clone();
t_167 = t_166.f_12.clone();
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_170 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_168 = __f0.clone();
t_169 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_170 = k_std_map_get_086d788b_u(t_169, v_168, v_163.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_170;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
t_171 = a1.f_0.clone();
t_172 = v_163.f_0.clone();
t_173 = __nm_cat(&*(Arc::<str>::from(" does not allow invoking operation ")), &*(t_172));
t_174 = __nm_cat(&*(t_171), &*(t_173));
t_175 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_174));
r_185 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_175)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_176 = __f0.clone();
t_177 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_178 = k_strata_kernel_agents_may_invoke_d72525f1_u(a0, t_177, v_176);
if (t_178) != 0 {
r_184 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
} else {
t_179 = a1.f_0.clone();
t_180 = v_163.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from(" does not allow invoking operation ")), &*(t_180));
t_182 = __nm_cat(&*(t_179), &*(t_181));
t_183 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_182));
r_184 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_183)) };
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
r_244 = r_185;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_186 = __f0.clone();
t_187 = a1.f_0.clone();
t_188 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_189 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_188));
t_190 = __nm_cat(&*(t_187), &*(t_189));
t_191 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_190));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_191)) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_192 = __f0.clone();
t_193 = a1.f_0.clone();
t_194 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_195 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_194));
t_196 = __nm_cat(&*(t_193), &*(t_195));
t_197 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_196));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_197)) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_198 = __f0.clone();
v_199 = __f1.clone();
t_200 = a1.f_0.clone();
t_201 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_202 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_201));
t_203 = __nm_cat(&*(t_200), &*(t_202));
t_204 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_203));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_204)) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_205 = __f0.clone();
v_206 = __f1.clone();
t_207 = a1.f_0.clone();
t_208 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_209 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_208));
t_210 = __nm_cat(&*(t_207), &*(t_209));
t_211 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_210));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_211)) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
t_214 = a1.f_0.clone();
t_215 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_216 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_215));
t_217 = __nm_cat(&*(t_214), &*(t_216));
t_218 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_217));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_218)) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
v_221 = __f2.clone();
t_222 = a1.f_0.clone();
t_223 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_224 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_223));
t_225 = __nm_cat(&*(t_222), &*(t_224));
t_226 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_225));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_226)) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_227 = __f0.clone();
v_228 = __f1.clone();
v_229 = __f2.clone();
v_230 = __f3.clone();
t_231 = a1.f_0.clone();
t_232 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_233 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_232));
t_234 = __nm_cat(&*(t_231), &*(t_233));
t_235 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_234));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_235)) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_236 = __f0.clone();
v_237 = __f1.clone();
v_238 = __f2.clone();
t_239 = a1.f_0.clone();
t_240 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_241 = __nm_cat(&*(Arc::<str>::from(" allows no ")), &*(t_240));
t_242 = __nm_cat(&*(t_239), &*(t_241));
t_243 = __nm_cat(&*(Arc::<str>::from("the ceiling of ")), &*(t_242));
r_244 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_243)) };
}
_ => {
__nm_trap();
}
}
}
return r_244;
}

pub fn k_strata_kernel_agents_gate_3956e953_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_AgentCall, mut a3: Tstrata_types_Intent) -> Tstrata_types_Result_43d5a869 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_26: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_27: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_39: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_40: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_41: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_53: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_55: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut t_56: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_58: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_59: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_60: Tstrata_kernel_agents_Gate = Tstrata_kernel_agents_Gate::__nm_zero();
let mut r_61: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut t_62: Tstrata_kernel_agents_Gate = Tstrata_kernel_agents_Gate::__nm_zero();
let mut r_63: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut r_72: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_80: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_89: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut r_90: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut r_91: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C34) };
t_3 = k_strata_kernel_agents_refuse_765ed80c_u(t_1, t_2, Arc::<str>::from("agent:acts_for_a_person"), Arc::<str>::from("an agent acts only for a signed-in person"));
r_91 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_3)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_4 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C34) };
t_6 = k_strata_kernel_agents_refuse_765ed80c_u(t_4, t_5, Arc::<str>::from("agent:acts_for_a_person"), Arc::<str>::from("an agent acts only for a signed-in person"));
r_91 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_6)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_7 = __f0.clone();
x_8 = a2.f_0.clone();
x_9 = a2.f_1.clone();
t_10 = k_strata_kernel_agents_agent_named_60dd6bb0(x_8.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_11 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C34) };
t_13 = x_8.f_0.clone();
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" is not an agent principal id")));
t_15 = k_strata_kernel_agents_refuse_765ed80c_u(t_11, t_12, Arc::<str>::from("agent:is_an_agent_principal"), t_14);
r_90 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_15)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0.clone();
t_17 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_18 = x_8.f_0.clone();
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(" for ")));
t_20 = v_7.f_0.clone();
t_21 = __nm_cat(&*(t_19), &*(t_20));
t_22 = Tstrata_types_Check { f_0: Arc::<str>::from("agent:acts_for"), f_1: 1u8, f_2: t_21 };
x_23 = { let mut __t = t_17; let __v = t_22; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
t_24 = k_strata_kernel_agents_admin_scope_fc12d2aa(x_9.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_25 = a0.f_6.clone();
t_26 = a0.f_5.clone();
x_27 = k_strata_kernel_agents_admin_powers_9aa32daf_u(t_25, t_26, x_8.clone());
t_28 = k_std_set_elements_d9bfcab4(x_27);
t_29 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.agents.gate");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
{ let __nm_s = t_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_31)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_36;
t_32 = (t_32).wrapping_add(1u64);
}
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_37 = x_8.f_0.clone();
t_38 = Tstrata_types_Check { f_0: Arc::<str>::from("agent:no_admin_power"), f_1: 1u8, f_2: t_37 };
x_39 = { let mut __t = x_23; let __v = t_38; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
x_40 = k_strata_kernel_agents_policy_of_ae46c8a6_u(a0.clone(), a3.clone());
t_41 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
t_42 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_40.clone(), t_41);
if (t_42) != 0 {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C35) };
t_44 = k_strata_kernel_intent_Intent_name_5451fcbd(a3);
t_45 = __nm_cat(&*(Arc::<str>::from("the agent policy of ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" is deny")));
t_47 = k_strata_kernel_agents_refuse_765ed80c_u(x_39, t_43, Arc::<str>::from("agent:policy"), t_46);
r_72 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_47)) };
} else {
t_48 = k_strata_kernel_debug_types_AgentPolicy_52f85771(x_40.clone());
t_49 = Tstrata_types_Check { f_0: Arc::<str>::from("agent:policy"), f_1: 1u8, f_2: t_48 };
x_50 = { let mut __t = x_39; let __v = t_49; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
t_51 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u(a0.clone(), x_8, a3.clone());
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_52 = k_strata_kernel_agents_scope_problem_e5050292_u(a0.clone(), x_9, a3.clone());
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_53 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C2) };
t_54 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_40, t_53);
if (t_54) != 0 {
t_55 = k_strata_kernel_holds_change_of_433a459d(a3);
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_78041ebc::C0 => {
t_56 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C35) };
t_57 = k_strata_kernel_agents_refuse_765ed80c_u(x_50, t_56, Arc::<str>::from("agent:policy"), Arc::<str>::from("this call cannot be held for approval"));
r_61 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_57)) };
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
v_58 = __f0.clone();
t_59 = k_strata_kernel_agents_approver_of_d0501944_u(a0, a1, v_58);
t_60 = Tstrata_kernel_agents_Gate { v: Arc::new(__nm_Tstrata_kernel_agents_Gate::C1(t_59)) };
r_61 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C0(t_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
} else {
t_62 = Tstrata_kernel_agents_Gate { v: Arc::new(__nm_Tstrata_kernel_agents_Gate::C0) };
r_63 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C0(t_62)) };
}
r_67 = r_63;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_64 = __f0.clone();
t_65 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C34) };
t_66 = k_strata_kernel_agents_refuse_765ed80c_u(x_50, t_65, Arc::<str>::from("agent:token_scope"), v_64);
r_67 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_66)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_67;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_68 = __f0.clone();
t_69 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C34) };
t_70 = k_strata_kernel_agents_refuse_765ed80c_u(x_50, t_69, Arc::<str>::from("agent:ceiling"), v_68);
r_71 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_70)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
r_80 = r_72;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_73 = __f0.clone();
t_74 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) };
t_75 = x_8.f_0.clone();
t_76 = __nm_cat(&*(Arc::<str>::from("the agent ")), &*(t_75));
t_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" holds an administration power: ")));
t_78 = __nm_cat(&*(t_77), &*(v_73));
t_79 = k_strata_kernel_agents_refuse_765ed80c_u(x_23, t_74, Arc::<str>::from("agent:no_admin_power"), t_78);
r_80 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_80;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_81 = __f0.clone();
t_82 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) };
t_83 = x_8.f_0.clone();
t_84 = __nm_cat(&*(Arc::<str>::from("the token of ")), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" names the scope ")));
t_86 = __nm_cat(&*(t_85), &*(v_81));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(", which is no record scope")));
t_88 = k_strata_kernel_agents_refuse_765ed80c_u(x_23, t_82, Arc::<str>::from("agent:no_admin_scope"), t_87);
r_89 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_88)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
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
return r_91;
}

pub fn k_strata_kernel_agents_policy_of_ae46c8a6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent) -> Tstrata_types_AgentPolicy {
let mut v_0: Arc<str> = Arc::<str>::from("");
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
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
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
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_51: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_52: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_54: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_55: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_56: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut v_57: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_58: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_59: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_60: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut v_61: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_62: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_63: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_64: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_69: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_70: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_71: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_72: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_73: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_74: u64 = 0u64;
let mut v_75: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_77: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_79: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C0) };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C0) };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C0) };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
v_41 = __f4.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
v_46 = __f4.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C2) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
t_50 = a0.f_5.clone();
t_51 = t_50.f_12.clone();
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_60 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_52 = __f0.clone();
t_53 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_54 = k_std_map_get_086d788b_u(t_53, v_52, v_47);
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_59 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_55 = __f0.clone();
t_56 = v_55.f_7.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_f2a84d40::C0 => {
r_58 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_57 = __f0.clone();
r_58 = v_57;
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
r_79 = r_60;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_61 = __f0.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_62 = __f0.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
v_71 = __f2.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
v_75 = __f3.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
r_79 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}
_ => {
__nm_trap();
}
}
}
return r_79;
}

pub fn k_strata_kernel_agents_refuse_765ed80c_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.agents.refuse", &mut __t, __v); __t };
t_4 = k_std_array_concat_a022c4f7_u(a0, t_3);
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_4);
}

pub fn k_strata_kernel_agents_scope_covers_d271e7a8_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Arc<str>, mut a2: Tstd_Option_e247e6e2) -> u8 {
let mut t_26: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_26 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_agents_scope_covers_d271e7a8_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
return k_std_array_any_2cbde623_u(t_26, a0);
}

pub fn k_strata_kernel_agents_scope_covers_d271e7a8_u_l_0(mut cp_17: Arc<str>, mut cp_20: Tstd_Option_e247e6e2, mut a0: Arc<str>) -> u8 {
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from(":"));
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_25 = 0u8;
} else {
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_7 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(1i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_11 = __nm_bsub(t_10, x_1);
t_12 = Big::S(1i64);
t_13 = __nm_bsub(t_11, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_16 = __nm_sslice(&*(a0), ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_18 = __nm_seq(&*(x_7), &*(cp_17));
t_19 = __nm_seq(&*(x_16.clone()), &*(Arc::<str>::from("*")));
{ let __nm_s = cp_20;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_21 = __f0.clone();
t_22 = v_21.f_0.clone();
r_23 = __nm_seq(&*(x_16), &*(t_22));
}
_ => {
__nm_trap();
}
}
}
t_24 = ((t_19) | (r_23));
r_25 = ((t_18) & (t_24));
}
return r_25;
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Arc<str>>>, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut v_0: Arc<str> = Arc::<str>::from("");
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
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_39: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_40: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_41: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_50: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_51: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_59: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_60: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_61: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_62: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_64: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_65: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_66: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_67: u64 = 0u64;
let mut t_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut r_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_71: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_72: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_75: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_76: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_78: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_79: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_80: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut v_81: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_83: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_84: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut r_89: u8 = 0u8;
let mut x_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut r_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_95: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_96: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_101: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_102: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_103: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_104: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_105: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_106: u64 = 0u64;
let mut v_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_108: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_109: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_110: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_111: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
t_30 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_28.clone())) };
t_31 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, Arc::<str>::from("create"), t_30);
t_32 = ((t_31) ^ (1u8));
if (t_32) != 0 {
t_33 = v_28.f_0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("create:")), &*(t_33));
t_35 = __nm_cat(&*(Arc::<str>::from("the scope of the token does not hold ")), &*(t_34));
r_36 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_35)) };
} else {
r_36 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_111 = r_36;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
t_41 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_37.clone())) };
t_42 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, Arc::<str>::from("update"), t_41);
t_43 = ((t_42) ^ (1u8));
if (t_43) != 0 {
t_44 = v_37.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("update:")), &*(t_44));
t_46 = __nm_cat(&*(Arc::<str>::from("the scope of the token does not hold ")), &*(t_45));
r_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_46)) };
} else {
r_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_111 = r_47;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
t_51 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_48.clone())) };
t_52 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, Arc::<str>::from("delete"), t_51);
t_53 = ((t_52) ^ (1u8));
if (t_53) != 0 {
t_54 = v_48.f_0.clone();
t_55 = __nm_cat(&*(Arc::<str>::from("delete:")), &*(t_54));
t_56 = __nm_cat(&*(Arc::<str>::from("the scope of the token does not hold ")), &*(t_55));
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_56)) };
} else {
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_111 = r_57;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
v_61 = __f3.clone();
v_62 = __f4.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
v_66 = __f3.clone();
v_67 = __f4.clone();
t_68 = k_strata_kernel_agents_scope_writes_4201444a(a1);
t_69 = ((t_68) ^ (1u8));
if (t_69) != 0 {
r_70 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold a scope that writes"))) };
} else {
r_70 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_111 = r_70;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
v_73 = __f2.clone();
t_74 = a0.f_5.clone();
t_75 = t_74.f_12.clone();
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_78 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_76 = __f0.clone();
t_77 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_78 = k_std_map_get_086d788b_u(t_77, v_76, v_71);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_78;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_84 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_79 = __f0.clone();
t_80 = v_79.f_4.clone();
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
r_83 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_81 = __f0.clone();
t_82 = v_81.f_0.clone();
r_83 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_82)) };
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
{ let __nm_s = r_84;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_89 = k_strata_kernel_agents_scope_writes_4201444a(a1);
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_85 = __f0.clone();
t_86 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_85)) };
t_87 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1.clone(), Arc::<str>::from("update"), t_86);
t_88 = k_strata_kernel_agents_scope_writes_4201444a(a1);
r_89 = ((t_87) | (t_88));
}
_ => {
__nm_trap();
}
}
}
x_90 = r_89;
t_91 = ((x_90) ^ (1u8));
if (t_91) != 0 {
r_92 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold a scope that writes"))) };
} else {
r_92 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_111 = r_92;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_93 = __f0.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_94 = __f0.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
v_106 = __f2.clone();
v_107 = __f3.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
v_110 = __f2.clone();
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the scope of the token does not hold no scope"))) };
}
_ => {
__nm_trap();
}
}
}
return r_111;
}

pub fn k_strata_kernel_agents_scope_writes_4201444a(mut a0: Arc<Vec<Arc<str>>>) -> u8 {
let mut t_22: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_22 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_agents_scope_writes_4201444a_l_0(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
return k_std_array_any_2cbde623_u(t_22, a0);
}

pub fn k_strata_kernel_agents_scope_writes_4201444a_l_0(mut a0: Arc<str>) -> u8 {
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from(":"));
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_21 = 0u8;
} else {
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_7 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(1i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_11 = __nm_bsub(t_10, x_1);
t_12 = Big::S(1i64);
t_13 = __nm_bsub(t_11, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_16 = __nm_sslice(&*(a0), ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = __nm_seq(&*(x_7.clone()), &*(Arc::<str>::from("create")));
t_18 = __nm_seq(&*(x_7.clone()), &*(Arc::<str>::from("update")));
t_19 = __nm_seq(&*(x_7), &*(Arc::<str>::from("delete")));
t_20 = ((t_18) | (t_19));
r_21 = ((t_17) | (t_20));
}
return r_21;
}

pub fn k_strata_kernel_agents_setting_capability_57ddfc6d(mut a0: Tstrata_types_SettingLevel) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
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
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_capabilities_is_declared_8719de03_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> u8 {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut t_3: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_3 = Tstrata_types_CapabilityName { f_0: a1 };
r_4 = k_std_map_has_0c120a9d_u(t_2, v_1, t_3);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_capabilities_is_product_fo_509ee255(mut a0: Arc<str>) -> u8 {
return k_std_str_contains_d3ca5232_u(a0, Arc::<str>::from("__"));
}

pub fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(mut a0: Tstrata_kernel_dependencies_ChangeClass) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_0 = Arc::<str>::from("compatible");
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_0 = Arc::<str>::from("adaptable");
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_0 = Arc::<str>::from("breaking");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_dependencies_classify_e5e4b57f_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_ChangeClass {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_5: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: u8 = 0u8;
let mut t_13: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_14: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_21: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_24: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_25: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_26: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_27: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_28: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_29: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_30: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_31: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_32: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_33: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_34: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_35: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_36: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_37: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_42: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_43: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_44: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_45: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_46: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_47: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_48: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_49: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: u8 = 0u8;
let mut v_64: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_65: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_66: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_67: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_70: Arc<str> = Arc::<str>::from("");
let mut v_71: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_72: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_94: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_95: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_96: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_97: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
t_4 = v_3.f_0.clone();
t_5 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_2, t_4);
t_6 = v_3.f_2.clone();
r_97 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_5, t_6);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
v_11 = __f4.clone();
v_12 = __f5.clone();
t_13 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_7, v_8);
t_14 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(v_10, v_11)) };
r_97 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_13, t_14);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_21 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_24 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_25 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_26 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_27 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_28 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_29 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_30 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_31 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_32 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_33 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_34 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_35 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_36 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_37 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_42 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_43 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_44 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_45 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_46 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_47 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_48 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_49 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_52 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_55 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_58 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_61 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_64 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_65 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_66 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_67 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_68 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_69 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_70 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_71 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_72 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_75 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_76 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C1) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
v_83 = __f3.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C1) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
v_87 = __f3.clone();
v_88 = __f4.clone();
v_89 = __f5.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_92 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_93 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_94 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_95 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_96 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

pub fn k_strata_kernel_dependencies_entity_of_3712c0fe(mut a0: Tstrata_types_SchemaChange) -> Tstd_Option_2c93d708 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_14: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_15: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_18: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_19: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_22: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_23: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_24: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_25: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_26: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_27: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_28: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_29: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_30: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_31: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_32: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_33: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_34: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_35: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_36: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_37: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_38: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_39: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_40: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_41: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_42: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_43: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_44: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_49: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_51: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_52: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_56: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_57: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_62: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_63: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_64: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_65: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_66: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_67: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_68: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: u8 = 0u8;
let mut v_83: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_84: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_85: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_86: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_87: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_88: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_91: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_109: Arc<str> = Arc::<str>::from("");
let mut v_110: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut v_112: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_113: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_114: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_115: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_116: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = v_13.f_0.clone();
t_15 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(v_12, t_14)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_15)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(v_16, v_17)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_18)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_19 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_0.clone();
t_24 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_23)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_25 = __f0.clone();
t_26 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_25)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_26)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0.clone();
t_28 = v_27.f_0.clone();
t_29 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_28)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_29)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(v_30)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_31)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_0.clone();
t_34 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_33)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_34)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_35 = __f0.clone();
t_36 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(v_35)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_37 = __f0.clone();
t_38 = v_37.f_0.clone();
t_39 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_38)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_39)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_40 = __f0.clone();
t_41 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(v_40)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_41)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_42 = __f0.clone();
t_43 = v_42.f_0.clone();
t_44 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_43)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0.clone();
t_46 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(v_45)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_46)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_0.clone();
t_49 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_48)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_49)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(v_50)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_51)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_52 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
t_56 = v_55.f_0.clone();
t_57 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(v_54, t_56)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_57)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(v_58, v_59)) };
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_60)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_62 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_63 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_64 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_65 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_66 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_67 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_68 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_71 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_74 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_77 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_80 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_83 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_84 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_85 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_86 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_87 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_88 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_89 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_90 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_91 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_94 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_95 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
v_98 = __f2.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
v_102 = __f3.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
v_106 = __f3.clone();
v_107 = __f4.clone();
v_108 = __f5.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_111 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_112 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_113 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_114 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_115 = __f0.clone();
r_116 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_116;
}

pub fn k_strata_kernel_dependencies_existing_fiel_baf0d425_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstd_Option_0e9265c3 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_6: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_6 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_5 = v_3.f_2.clone();
r_6 = k_std_map_get_57f6cd71_u(t_4, t_5, a2);
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_dependencies_field_class_4d8fae92_u(mut a0: Tstd_Option_0e9265c3, mut a1: Tstrata_types_FieldType) -> Tstrata_kernel_dependencies_ChangeClass {
let mut v_0: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut r_4: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_4 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_2.clone();
t_2 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u(t_1, a1);
if (t_2) != 0 {
r_3 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
} else {
r_3 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_Footprint {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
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
let mut t_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_19: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_20: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_21: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_22: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_23: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_30: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_33: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_34: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_35: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_36: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_37: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_38: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_39: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_40: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_41: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_42: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_48: u8 = 0u8;
let mut t_49: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_50: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_51: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_55: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_56: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_57: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_58: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_59: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_60: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_61: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_62: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_63: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_64: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_65: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_66: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_70: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_71: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_72: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_73: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_74: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_75: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_76: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_77: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_78: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_81: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_82: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_83: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_84: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_85: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_86: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_87: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_88: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_90: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_91: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_92: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_93: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_96: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_97: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_98: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_99: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_100: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_101: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_102: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_103: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_105: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_106: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_107: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_108: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_109: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_110: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_111: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_112: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_113: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_114: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_115: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_116: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_117: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_118: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_119: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_120: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_121: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_122: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_123: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_124: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_125: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_126: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_127: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_128: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_129: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_130: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_131: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_132: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_133: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_134: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_135: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_136: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_137: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_138: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_139: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_140: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_141: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_142: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_143: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_144: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_145: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_146: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_148: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_149: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_150: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_151: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_152: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_153: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_154: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_155: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_156: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_157: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_158: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_159: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_160: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_161: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_162: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_163: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_164: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_165: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_166: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_167: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_168: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_169: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_170: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_171: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_172: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_173: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_174: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_175: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_176: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_177: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_178: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_179: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_180: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_181: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_182: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_183: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_184: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_185: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_186: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_187: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_188: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_189: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_190: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_191: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_192: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_193: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_194: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_195: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_196: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_197: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_198: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_199: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_200: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_201: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_202: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_203: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_204: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_205: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_206: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_207: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_208: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_209: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_210: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_211: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_212: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_213: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_214: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_215: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_216: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_217: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_218: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_219: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_220: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_221: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_222: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_223: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_224: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_225: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_226: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_227: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_228: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_229: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_230: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_231: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_232: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_233: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_234: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_235: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_236: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_237: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_238: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_239: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_240: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_241: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_242: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_243: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_244: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_245: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_246: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_247: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_248: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_249: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_250: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_251: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_252: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_253: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_254: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_255: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_256: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_257: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_258: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_259: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_260: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_261: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_262: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_263: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_264: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_265: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_266: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_267: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_268: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_269: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_270: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_271: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_272: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_273: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_274: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_275: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_276: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_277: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_278: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_279: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_280: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_281: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_282: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_283: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_284: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_285: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_286: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_287: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_288: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_289: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_290: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_291: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_292: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_293: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_294: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_295: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_296: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_297: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_298: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_299: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_300: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_301: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_302: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_303: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_304: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_305: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_306: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_307: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_308: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_309: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_310: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_311: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_312: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_313: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_314: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_315: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_316: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_317: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_318: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_319: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_320: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_321: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_322: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_323: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_324: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_325: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_326: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_327: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_328: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_329: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_330: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_331: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_332: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_333: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_334: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_335: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_336: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_337: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_338: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_339: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_340: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_341: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_342: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_343: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_344: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_345: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_346: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_347: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_348: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_350: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_351: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_352: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_353: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_354: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_355: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_356: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_357: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_358: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_359: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_360: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_361: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_362: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_363: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_364: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_365: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_366: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_367: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_368: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_369: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_370: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_371: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_372: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_373: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_374: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_375: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_376: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_377: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_378: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_379: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_380: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_381: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_382: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_383: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_384: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_385: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_386: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_387: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_388: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_389: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_390: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_391: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_392: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_393: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_394: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_395: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_396: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_397: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_398: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_399: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_400: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_401: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_402: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_403: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_404: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_405: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_406: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_407: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_408: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_409: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_410: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_411: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_412: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_413: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_414: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_415: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_416: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_417: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_418: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_419: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_420: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_421: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_422: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_423: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_424: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_425: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_426: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_427: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_428: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_429: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_430: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_431: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_432: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_433: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_434: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_435: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_436: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_437: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_438: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_439: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_440: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_441: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_442: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_443: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_444: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_445: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_446: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_447: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_448: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_449: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_450: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_451: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_452: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_453: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_454: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_455: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_456: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_457: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_458: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_459: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_460: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_461: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_462: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_463: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_464: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_465: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_466: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_467: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_468: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_469: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_470: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_471: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_472: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_473: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_474: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_475: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_476: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_477: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_478: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_479: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_480: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_481: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_482: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_483: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_484: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_485: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_486: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_487: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_488: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_489: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_490: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_491: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_492: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_493: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_494: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_495: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_496: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_497: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_498: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_499: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_500: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_501: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_502: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_503: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_504: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_505: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_506: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_507: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_508: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_509: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_510: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_511: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_512: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_513: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_514: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_515: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_516: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_517: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_518: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_519: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_520: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_521: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_522: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_523: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_524: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_525: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_526: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_527: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_528: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_529: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_530: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_531: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_532: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_533: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_534: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_535: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_536: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_537: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_538: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_539: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_540: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_541: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_542: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_543: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_544: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_545: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_546: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_547: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_548: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_549: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_550: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_551: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_552: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_553: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_554: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_555: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_556: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_557: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_558: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_559: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_560: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_561: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_562: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_563: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_564: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_565: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_566: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_567: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_568: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_569: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_570: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_571: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_572: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_573: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_574: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_575: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_576: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_577: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_578: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_579: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_580: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_581: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_582: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_583: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_584: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_585: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_586: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_587: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_588: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_589: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_590: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_591: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_592: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_593: u8 = 0u8;
let mut t_594: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_595: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_596: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_597: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_598: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_599: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_600: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_601: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_602: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_603: u64 = 0u64;
let mut t_604: u64 = 0u64;
let mut t_606: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_607: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_608: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_609: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_610: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_611: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_612: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_613: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_614: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_615: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_616: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_617: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_618: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_619: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_620: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_621: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_622: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_623: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_624: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_625: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_626: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_627: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_628: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_629: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_630: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_631: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_632: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_633: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_634: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_635: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_636: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_637: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_638: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_639: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_640: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_641: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_642: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_643: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_644: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_645: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_646: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_647: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_648: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_649: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_650: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_651: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_652: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_653: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_654: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_655: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_656: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_657: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_658: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_659: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_660: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_661: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_662: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_663: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_664: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_665: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_666: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_667: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_668: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_669: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_670: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_671: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_672: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_673: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_674: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_675: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_676: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_677: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_678: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_679: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_680: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_681: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_682: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_683: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_684: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_685: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_686: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_687: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_688: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_689: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_690: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_691: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_692: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_693: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_694: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_695: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_696: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_697: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_698: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_699: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_700: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_701: Arc<str> = Arc::<str>::from("");
let mut t_702: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_703: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_704: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_705: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_706: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_707: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_708: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_709: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_710: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_711: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_712: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_713: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_714: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_715: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_716: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_717: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_718: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_719: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_720: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_721: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_722: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_723: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_724: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_725: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_726: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_727: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_728: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_729: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_730: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_731: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_732: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_733: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_734: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_735: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_736: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_737: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_738: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_739: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_740: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_741: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_742: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_743: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_744: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_745: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_746: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_747: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_748: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_749: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_750: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_751: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_752: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_753: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_754: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_755: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_756: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_757: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_758: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_759: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_760: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_761: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_762: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_763: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_764: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_765: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_766: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_767: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_768: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_769: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_770: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_771: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_772: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_773: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_774: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_775: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_776: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_777: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_778: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_779: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_780: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_781: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_782: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_783: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_784: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_785: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_786: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_787: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_788: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_789: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_790: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_791: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_792: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_793: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_794: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_795: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_796: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_797: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_798: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_799: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_800: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_801: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_802: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_803: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_804: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_805: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_806: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_807: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_808: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_809: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_810: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_811: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_812: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_813: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_814: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_815: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_816: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_817: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_818: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_819: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_820: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_821: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_822: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_823: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_824: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_825: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_826: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_827: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_828: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_829: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_830: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_831: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_832: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_833: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_834: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_835: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_836: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_837: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_838: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_839: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_840: u8 = 0u8;
let mut t_841: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_842: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_843: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_844: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_845: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_846: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_847: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_848: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_849: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_850: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_851: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_852: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_853: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_854: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_855: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_856: Arc<str> = Arc::<str>::from("");
let mut v_857: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_858: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_859: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_860: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_861: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_862: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_863: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_864: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_865: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_866: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_867: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_868: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_869: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_870: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_871: Arc<str> = Arc::<str>::from("");
let mut t_872: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_873: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_874: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_875: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_876: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_877: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_878: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_879: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_880: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_881: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_882: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_883: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_884: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_885: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_886: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_887: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_888: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_889: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_890: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_891: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_892: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_893: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_894: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_895: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_896: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_897: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_898: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_899: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_900: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_901: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_902: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_903: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_904: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_905: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_906: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_907: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_908: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_909: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_910: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_911: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_912: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_913: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_914: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_915: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_916: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_917: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_918: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_919: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_920: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_921: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_922: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_923: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_924: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_925: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_926: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_927: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_928: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_929: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_930: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_931: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_932: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_933: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_934: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_935: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_936: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_937: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_938: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_939: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_940: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_941: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_3 = k_std_set_empty_3e935d9a();
t_4 = k_std_set_empty_a40026b3();
t_5 = k_std_set_empty_d71be67b();
t_6 = k_std_set_empty_3e935d9a();
r_14 = Tstrata_kernel_dependencies_Footprint { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_6 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_7 = __f0.clone();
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
r_941 = r_14;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
t_17 = v_16.f_0.clone();
t_18 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_15.clone(), t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_19 = k_std_set_empty_3e935d9a();
t_20 = k_std_set_empty_a40026b3();
t_21 = k_std_set_empty_d71be67b();
t_22 = k_std_set_empty_3e935d9a();
r_42 = Tstrata_kernel_dependencies_Footprint { f_0: t_19, f_1: t_20, f_2: t_21, f_3: t_22 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_types_FieldDef_eq_2d64e660_u(v_23, v_16.clone());
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_27 = k_std_Tuple2_cmp_04ec56b6(t_26);
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = (&*(t_27))(t_28);
t_30 = k_std_set_empty_3e935d9a();
t_31 = v_16.f_0.clone();
t_32 = Tstd_Tuple2_8f02d251 { f_0: v_15, f_1: t_31 };
t_33 = k_std_set_insert_cf303724_u(t_29, t_30, t_32);
t_34 = k_std_set_empty_a40026b3();
t_35 = k_std_set_empty_d71be67b();
t_36 = k_std_set_empty_3e935d9a();
r_41 = Tstrata_kernel_dependencies_Footprint { f_0: t_33, f_1: t_34, f_2: t_35, f_3: t_36 };
} else {
t_37 = k_std_set_empty_3e935d9a();
t_38 = k_std_set_empty_a40026b3();
t_39 = k_std_set_empty_d71be67b();
t_40 = k_std_set_empty_3e935d9a();
r_41 = Tstrata_kernel_dependencies_Footprint { f_0: t_37, f_1: t_38, f_2: t_39, f_3: t_40 };
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
r_941 = r_42;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
v_45 = __f2.clone();
v_46 = __f3.clone();
v_47 = __f4.clone();
v_48 = __f5.clone();
t_49 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_43.clone(), v_44.clone());
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_51 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_50 = __f0.clone();
r_51 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_51) != 0 {
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = k_std_Tuple2_cmp_04ec56b6(t_52);
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = (&*(t_53))(t_54);
t_56 = k_std_set_empty_3e935d9a();
t_57 = Tstd_Tuple2_8f02d251 { f_0: v_43, f_1: v_44 };
t_58 = k_std_set_insert_cf303724_u(t_55, t_56, t_57);
t_59 = k_std_set_empty_a40026b3();
t_60 = k_std_set_empty_d71be67b();
t_61 = k_std_set_empty_3e935d9a();
r_66 = Tstrata_kernel_dependencies_Footprint { f_0: t_58, f_1: t_59, f_2: t_60, f_3: t_61 };
} else {
t_62 = k_std_set_empty_3e935d9a();
t_63 = k_std_set_empty_a40026b3();
t_64 = k_std_set_empty_d71be67b();
t_65 = k_std_set_empty_3e935d9a();
r_66 = Tstrata_kernel_dependencies_Footprint { f_0: t_62, f_1: t_63, f_2: t_64, f_3: t_65 };
}
r_941 = r_66;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
t_69 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_70 = k_std_Tuple2_cmp_04ec56b6(t_69);
t_71 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_72 = (&*(t_70))(t_71);
t_73 = k_std_set_empty_3e935d9a();
t_74 = Tstd_Tuple2_8f02d251 { f_0: v_67, f_1: v_68 };
t_75 = k_std_set_insert_cf303724_u(t_72, t_73, t_74);
t_76 = k_std_set_empty_a40026b3();
t_77 = k_std_set_empty_d71be67b();
t_78 = k_std_set_empty_3e935d9a();
r_941 = Tstrata_kernel_dependencies_Footprint { f_0: t_75, f_1: t_76, f_2: t_77, f_3: t_78 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
t_81 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_81;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_82 = k_std_set_empty_3e935d9a();
t_83 = k_std_set_empty_a40026b3();
t_84 = k_std_set_empty_d71be67b();
t_85 = k_std_set_empty_3e935d9a();
r_93 = Tstrata_kernel_dependencies_Footprint { f_0: t_82, f_1: t_83, f_2: t_84, f_3: t_85 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_86 = __f0.clone();
t_87 = k_std_set_empty_3e935d9a();
t_88 = k_std_set_empty_a40026b3();
t_89 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_90 = k_std_set_empty_d71be67b();
t_91 = k_std_set_insert_a9d5ad60_u(t_89, t_90, v_86);
t_92 = k_std_set_empty_3e935d9a();
r_93 = Tstrata_kernel_dependencies_Footprint { f_0: t_87, f_1: t_88, f_2: t_91, f_3: t_92 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_93;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
t_96 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_97 = k_std_set_empty_3e935d9a();
t_98 = k_std_set_empty_a40026b3();
t_99 = k_std_set_empty_d71be67b();
t_100 = k_std_set_empty_3e935d9a();
r_108 = Tstrata_kernel_dependencies_Footprint { f_0: t_97, f_1: t_98, f_2: t_99, f_3: t_100 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_101 = __f0.clone();
t_102 = k_std_set_empty_3e935d9a();
t_103 = k_std_set_empty_a40026b3();
t_104 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_105 = k_std_set_empty_d71be67b();
t_106 = k_std_set_insert_a9d5ad60_u(t_104, t_105, v_101);
t_107 = k_std_set_empty_3e935d9a();
r_108 = Tstrata_kernel_dependencies_Footprint { f_0: t_102, f_1: t_103, f_2: t_106, f_3: t_107 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_108;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_111 = k_std_set_empty_3e935d9a();
t_112 = k_std_set_empty_a40026b3();
t_113 = k_std_set_empty_d71be67b();
t_114 = k_std_set_empty_3e935d9a();
r_122 = Tstrata_kernel_dependencies_Footprint { f_0: t_111, f_1: t_112, f_2: t_113, f_3: t_114 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_115 = __f0.clone();
t_116 = k_std_set_empty_3e935d9a();
t_117 = k_std_set_empty_a40026b3();
t_118 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_119 = k_std_set_empty_d71be67b();
t_120 = k_std_set_insert_a9d5ad60_u(t_118, t_119, v_115);
t_121 = k_std_set_empty_3e935d9a();
r_122 = Tstrata_kernel_dependencies_Footprint { f_0: t_116, f_1: t_117, f_2: t_120, f_3: t_121 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_122;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
t_125 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_126 = k_std_set_empty_3e935d9a();
t_127 = k_std_set_empty_a40026b3();
t_128 = k_std_set_empty_d71be67b();
t_129 = k_std_set_empty_3e935d9a();
r_137 = Tstrata_kernel_dependencies_Footprint { f_0: t_126, f_1: t_127, f_2: t_128, f_3: t_129 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_130 = __f0.clone();
t_131 = k_std_set_empty_3e935d9a();
t_132 = k_std_set_empty_a40026b3();
t_133 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_134 = k_std_set_empty_d71be67b();
t_135 = k_std_set_insert_a9d5ad60_u(t_133, t_134, v_130);
t_136 = k_std_set_empty_3e935d9a();
r_137 = Tstrata_kernel_dependencies_Footprint { f_0: t_131, f_1: t_132, f_2: t_135, f_3: t_136 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_137;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_138 = __f0.clone();
t_139 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_140 = k_std_set_empty_3e935d9a();
t_141 = k_std_set_empty_a40026b3();
t_142 = k_std_set_empty_d71be67b();
t_143 = k_std_set_empty_3e935d9a();
r_151 = Tstrata_kernel_dependencies_Footprint { f_0: t_140, f_1: t_141, f_2: t_142, f_3: t_143 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_144 = __f0.clone();
t_145 = k_std_set_empty_3e935d9a();
t_146 = k_std_set_empty_a40026b3();
t_147 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_148 = k_std_set_empty_d71be67b();
t_149 = k_std_set_insert_a9d5ad60_u(t_147, t_148, v_144);
t_150 = k_std_set_empty_3e935d9a();
r_151 = Tstrata_kernel_dependencies_Footprint { f_0: t_145, f_1: t_146, f_2: t_149, f_3: t_150 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_151;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_152 = __f0.clone();
t_153 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_154 = k_std_set_empty_3e935d9a();
t_155 = k_std_set_empty_a40026b3();
t_156 = k_std_set_empty_d71be67b();
t_157 = k_std_set_empty_3e935d9a();
r_165 = Tstrata_kernel_dependencies_Footprint { f_0: t_154, f_1: t_155, f_2: t_156, f_3: t_157 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_158 = __f0.clone();
t_159 = k_std_set_empty_3e935d9a();
t_160 = k_std_set_empty_a40026b3();
t_161 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_162 = k_std_set_empty_d71be67b();
t_163 = k_std_set_insert_a9d5ad60_u(t_161, t_162, v_158);
t_164 = k_std_set_empty_3e935d9a();
r_165 = Tstrata_kernel_dependencies_Footprint { f_0: t_159, f_1: t_160, f_2: t_163, f_3: t_164 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_165;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_166 = __f0.clone();
t_167 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_168 = k_std_set_empty_3e935d9a();
t_169 = k_std_set_empty_a40026b3();
t_170 = k_std_set_empty_d71be67b();
t_171 = k_std_set_empty_3e935d9a();
r_179 = Tstrata_kernel_dependencies_Footprint { f_0: t_168, f_1: t_169, f_2: t_170, f_3: t_171 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_172 = __f0.clone();
t_173 = k_std_set_empty_3e935d9a();
t_174 = k_std_set_empty_a40026b3();
t_175 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_176 = k_std_set_empty_d71be67b();
t_177 = k_std_set_insert_a9d5ad60_u(t_175, t_176, v_172);
t_178 = k_std_set_empty_3e935d9a();
r_179 = Tstrata_kernel_dependencies_Footprint { f_0: t_173, f_1: t_174, f_2: t_177, f_3: t_178 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_179;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_180 = __f0.clone();
t_181 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_181;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_182 = k_std_set_empty_3e935d9a();
t_183 = k_std_set_empty_a40026b3();
t_184 = k_std_set_empty_d71be67b();
t_185 = k_std_set_empty_3e935d9a();
r_193 = Tstrata_kernel_dependencies_Footprint { f_0: t_182, f_1: t_183, f_2: t_184, f_3: t_185 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_186 = __f0.clone();
t_187 = k_std_set_empty_3e935d9a();
t_188 = k_std_set_empty_a40026b3();
t_189 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_190 = k_std_set_empty_d71be67b();
t_191 = k_std_set_insert_a9d5ad60_u(t_189, t_190, v_186);
t_192 = k_std_set_empty_3e935d9a();
r_193 = Tstrata_kernel_dependencies_Footprint { f_0: t_187, f_1: t_188, f_2: t_191, f_3: t_192 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_193;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_194 = __f0.clone();
t_195 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_196 = k_std_set_empty_3e935d9a();
t_197 = k_std_set_empty_a40026b3();
t_198 = k_std_set_empty_d71be67b();
t_199 = k_std_set_empty_3e935d9a();
r_207 = Tstrata_kernel_dependencies_Footprint { f_0: t_196, f_1: t_197, f_2: t_198, f_3: t_199 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_200 = __f0.clone();
t_201 = k_std_set_empty_3e935d9a();
t_202 = k_std_set_empty_a40026b3();
t_203 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_204 = k_std_set_empty_d71be67b();
t_205 = k_std_set_insert_a9d5ad60_u(t_203, t_204, v_200);
t_206 = k_std_set_empty_3e935d9a();
r_207 = Tstrata_kernel_dependencies_Footprint { f_0: t_201, f_1: t_202, f_2: t_205, f_3: t_206 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_207;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_208 = __f0.clone();
t_209 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_209;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_210 = k_std_set_empty_3e935d9a();
t_211 = k_std_set_empty_a40026b3();
t_212 = k_std_set_empty_d71be67b();
t_213 = k_std_set_empty_3e935d9a();
r_221 = Tstrata_kernel_dependencies_Footprint { f_0: t_210, f_1: t_211, f_2: t_212, f_3: t_213 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_214 = __f0.clone();
t_215 = k_std_set_empty_3e935d9a();
t_216 = k_std_set_empty_a40026b3();
t_217 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_218 = k_std_set_empty_d71be67b();
t_219 = k_std_set_insert_a9d5ad60_u(t_217, t_218, v_214);
t_220 = k_std_set_empty_3e935d9a();
r_221 = Tstrata_kernel_dependencies_Footprint { f_0: t_215, f_1: t_216, f_2: t_219, f_3: t_220 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_221;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_222 = __f0.clone();
t_223 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_224 = k_std_set_empty_3e935d9a();
t_225 = k_std_set_empty_a40026b3();
t_226 = k_std_set_empty_d71be67b();
t_227 = k_std_set_empty_3e935d9a();
r_235 = Tstrata_kernel_dependencies_Footprint { f_0: t_224, f_1: t_225, f_2: t_226, f_3: t_227 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_228 = __f0.clone();
t_229 = k_std_set_empty_3e935d9a();
t_230 = k_std_set_empty_a40026b3();
t_231 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_232 = k_std_set_empty_d71be67b();
t_233 = k_std_set_insert_a9d5ad60_u(t_231, t_232, v_228);
t_234 = k_std_set_empty_3e935d9a();
r_235 = Tstrata_kernel_dependencies_Footprint { f_0: t_229, f_1: t_230, f_2: t_233, f_3: t_234 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_235;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_236 = __f0.clone();
t_237 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_237;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_238 = k_std_set_empty_3e935d9a();
t_239 = k_std_set_empty_a40026b3();
t_240 = k_std_set_empty_d71be67b();
t_241 = k_std_set_empty_3e935d9a();
r_249 = Tstrata_kernel_dependencies_Footprint { f_0: t_238, f_1: t_239, f_2: t_240, f_3: t_241 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_242 = __f0.clone();
t_243 = k_std_set_empty_3e935d9a();
t_244 = k_std_set_empty_a40026b3();
t_245 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_246 = k_std_set_empty_d71be67b();
t_247 = k_std_set_insert_a9d5ad60_u(t_245, t_246, v_242);
t_248 = k_std_set_empty_3e935d9a();
r_249 = Tstrata_kernel_dependencies_Footprint { f_0: t_243, f_1: t_244, f_2: t_247, f_3: t_248 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_249;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_250 = __f0.clone();
t_251 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_251;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_252 = k_std_set_empty_3e935d9a();
t_253 = k_std_set_empty_a40026b3();
t_254 = k_std_set_empty_d71be67b();
t_255 = k_std_set_empty_3e935d9a();
r_263 = Tstrata_kernel_dependencies_Footprint { f_0: t_252, f_1: t_253, f_2: t_254, f_3: t_255 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_256 = __f0.clone();
t_257 = k_std_set_empty_3e935d9a();
t_258 = k_std_set_empty_a40026b3();
t_259 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_260 = k_std_set_empty_d71be67b();
t_261 = k_std_set_insert_a9d5ad60_u(t_259, t_260, v_256);
t_262 = k_std_set_empty_3e935d9a();
r_263 = Tstrata_kernel_dependencies_Footprint { f_0: t_257, f_1: t_258, f_2: t_261, f_3: t_262 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_263;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_264 = __f0.clone();
t_265 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_265;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_266 = k_std_set_empty_3e935d9a();
t_267 = k_std_set_empty_a40026b3();
t_268 = k_std_set_empty_d71be67b();
t_269 = k_std_set_empty_3e935d9a();
r_277 = Tstrata_kernel_dependencies_Footprint { f_0: t_266, f_1: t_267, f_2: t_268, f_3: t_269 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_270 = __f0.clone();
t_271 = k_std_set_empty_3e935d9a();
t_272 = k_std_set_empty_a40026b3();
t_273 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_274 = k_std_set_empty_d71be67b();
t_275 = k_std_set_insert_a9d5ad60_u(t_273, t_274, v_270);
t_276 = k_std_set_empty_3e935d9a();
r_277 = Tstrata_kernel_dependencies_Footprint { f_0: t_271, f_1: t_272, f_2: t_275, f_3: t_276 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_277;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_278 = __f0.clone();
t_279 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_279;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_280 = k_std_set_empty_3e935d9a();
t_281 = k_std_set_empty_a40026b3();
t_282 = k_std_set_empty_d71be67b();
t_283 = k_std_set_empty_3e935d9a();
r_291 = Tstrata_kernel_dependencies_Footprint { f_0: t_280, f_1: t_281, f_2: t_282, f_3: t_283 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_284 = __f0.clone();
t_285 = k_std_set_empty_3e935d9a();
t_286 = k_std_set_empty_a40026b3();
t_287 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_288 = k_std_set_empty_d71be67b();
t_289 = k_std_set_insert_a9d5ad60_u(t_287, t_288, v_284);
t_290 = k_std_set_empty_3e935d9a();
r_291 = Tstrata_kernel_dependencies_Footprint { f_0: t_285, f_1: t_286, f_2: t_289, f_3: t_290 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_291;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_292 = __f0.clone();
t_293 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_293;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_294 = k_std_set_empty_3e935d9a();
t_295 = k_std_set_empty_a40026b3();
t_296 = k_std_set_empty_d71be67b();
t_297 = k_std_set_empty_3e935d9a();
r_305 = Tstrata_kernel_dependencies_Footprint { f_0: t_294, f_1: t_295, f_2: t_296, f_3: t_297 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_298 = __f0.clone();
t_299 = k_std_set_empty_3e935d9a();
t_300 = k_std_set_empty_a40026b3();
t_301 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_302 = k_std_set_empty_d71be67b();
t_303 = k_std_set_insert_a9d5ad60_u(t_301, t_302, v_298);
t_304 = k_std_set_empty_3e935d9a();
r_305 = Tstrata_kernel_dependencies_Footprint { f_0: t_299, f_1: t_300, f_2: t_303, f_3: t_304 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_305;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_306 = __f0.clone();
t_307 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_307;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_308 = k_std_set_empty_3e935d9a();
t_309 = k_std_set_empty_a40026b3();
t_310 = k_std_set_empty_d71be67b();
t_311 = k_std_set_empty_3e935d9a();
r_319 = Tstrata_kernel_dependencies_Footprint { f_0: t_308, f_1: t_309, f_2: t_310, f_3: t_311 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_312 = __f0.clone();
t_313 = k_std_set_empty_3e935d9a();
t_314 = k_std_set_empty_a40026b3();
t_315 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_316 = k_std_set_empty_d71be67b();
t_317 = k_std_set_insert_a9d5ad60_u(t_315, t_316, v_312);
t_318 = k_std_set_empty_3e935d9a();
r_319 = Tstrata_kernel_dependencies_Footprint { f_0: t_313, f_1: t_314, f_2: t_317, f_3: t_318 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_319;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_320 = __f0.clone();
t_321 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_321;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_322 = k_std_set_empty_3e935d9a();
t_323 = k_std_set_empty_a40026b3();
t_324 = k_std_set_empty_d71be67b();
t_325 = k_std_set_empty_3e935d9a();
r_333 = Tstrata_kernel_dependencies_Footprint { f_0: t_322, f_1: t_323, f_2: t_324, f_3: t_325 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_326 = __f0.clone();
t_327 = k_std_set_empty_3e935d9a();
t_328 = k_std_set_empty_a40026b3();
t_329 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_330 = k_std_set_empty_d71be67b();
t_331 = k_std_set_insert_a9d5ad60_u(t_329, t_330, v_326);
t_332 = k_std_set_empty_3e935d9a();
r_333 = Tstrata_kernel_dependencies_Footprint { f_0: t_327, f_1: t_328, f_2: t_331, f_3: t_332 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_333;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_334 = __f0.clone();
v_335 = __f1.clone();
t_336 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_336;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_337 = k_std_set_empty_3e935d9a();
t_338 = k_std_set_empty_a40026b3();
t_339 = k_std_set_empty_d71be67b();
t_340 = k_std_set_empty_3e935d9a();
r_348 = Tstrata_kernel_dependencies_Footprint { f_0: t_337, f_1: t_338, f_2: t_339, f_3: t_340 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_341 = __f0.clone();
t_342 = k_std_set_empty_3e935d9a();
t_343 = k_std_set_empty_a40026b3();
t_344 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_345 = k_std_set_empty_d71be67b();
t_346 = k_std_set_insert_a9d5ad60_u(t_344, t_345, v_341);
t_347 = k_std_set_empty_3e935d9a();
r_348 = Tstrata_kernel_dependencies_Footprint { f_0: t_342, f_1: t_343, f_2: t_346, f_3: t_347 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_348;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_349 = __f0.clone();
v_350 = __f1.clone();
t_351 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_351;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_352 = k_std_set_empty_3e935d9a();
t_353 = k_std_set_empty_a40026b3();
t_354 = k_std_set_empty_d71be67b();
t_355 = k_std_set_empty_3e935d9a();
r_363 = Tstrata_kernel_dependencies_Footprint { f_0: t_352, f_1: t_353, f_2: t_354, f_3: t_355 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_356 = __f0.clone();
t_357 = k_std_set_empty_3e935d9a();
t_358 = k_std_set_empty_a40026b3();
t_359 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_360 = k_std_set_empty_d71be67b();
t_361 = k_std_set_insert_a9d5ad60_u(t_359, t_360, v_356);
t_362 = k_std_set_empty_3e935d9a();
r_363 = Tstrata_kernel_dependencies_Footprint { f_0: t_357, f_1: t_358, f_2: t_361, f_3: t_362 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_363;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_364 = __f0.clone();
t_365 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_365;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_366 = k_std_set_empty_3e935d9a();
t_367 = k_std_set_empty_a40026b3();
t_368 = k_std_set_empty_d71be67b();
t_369 = k_std_set_empty_3e935d9a();
r_377 = Tstrata_kernel_dependencies_Footprint { f_0: t_366, f_1: t_367, f_2: t_368, f_3: t_369 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_370 = __f0.clone();
t_371 = k_std_set_empty_3e935d9a();
t_372 = k_std_set_empty_a40026b3();
t_373 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_374 = k_std_set_empty_d71be67b();
t_375 = k_std_set_insert_a9d5ad60_u(t_373, t_374, v_370);
t_376 = k_std_set_empty_3e935d9a();
r_377 = Tstrata_kernel_dependencies_Footprint { f_0: t_371, f_1: t_372, f_2: t_375, f_3: t_376 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_377;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_378 = __f0.clone();
t_379 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_379;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_380 = k_std_set_empty_3e935d9a();
t_381 = k_std_set_empty_a40026b3();
t_382 = k_std_set_empty_d71be67b();
t_383 = k_std_set_empty_3e935d9a();
r_391 = Tstrata_kernel_dependencies_Footprint { f_0: t_380, f_1: t_381, f_2: t_382, f_3: t_383 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_384 = __f0.clone();
t_385 = k_std_set_empty_3e935d9a();
t_386 = k_std_set_empty_a40026b3();
t_387 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_388 = k_std_set_empty_d71be67b();
t_389 = k_std_set_insert_a9d5ad60_u(t_387, t_388, v_384);
t_390 = k_std_set_empty_3e935d9a();
r_391 = Tstrata_kernel_dependencies_Footprint { f_0: t_385, f_1: t_386, f_2: t_389, f_3: t_390 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_391;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_392 = __f0.clone();
t_393 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_393;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_394 = k_std_set_empty_3e935d9a();
t_395 = k_std_set_empty_a40026b3();
t_396 = k_std_set_empty_d71be67b();
t_397 = k_std_set_empty_3e935d9a();
r_405 = Tstrata_kernel_dependencies_Footprint { f_0: t_394, f_1: t_395, f_2: t_396, f_3: t_397 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_398 = __f0.clone();
t_399 = k_std_set_empty_3e935d9a();
t_400 = k_std_set_empty_a40026b3();
t_401 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_402 = k_std_set_empty_d71be67b();
t_403 = k_std_set_insert_a9d5ad60_u(t_401, t_402, v_398);
t_404 = k_std_set_empty_3e935d9a();
r_405 = Tstrata_kernel_dependencies_Footprint { f_0: t_399, f_1: t_400, f_2: t_403, f_3: t_404 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_405;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_406 = __f0.clone();
t_407 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_407;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_408 = k_std_set_empty_3e935d9a();
t_409 = k_std_set_empty_a40026b3();
t_410 = k_std_set_empty_d71be67b();
t_411 = k_std_set_empty_3e935d9a();
r_419 = Tstrata_kernel_dependencies_Footprint { f_0: t_408, f_1: t_409, f_2: t_410, f_3: t_411 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_412 = __f0.clone();
t_413 = k_std_set_empty_3e935d9a();
t_414 = k_std_set_empty_a40026b3();
t_415 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_416 = k_std_set_empty_d71be67b();
t_417 = k_std_set_insert_a9d5ad60_u(t_415, t_416, v_412);
t_418 = k_std_set_empty_3e935d9a();
r_419 = Tstrata_kernel_dependencies_Footprint { f_0: t_413, f_1: t_414, f_2: t_417, f_3: t_418 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_419;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_420 = __f0.clone();
t_421 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_421;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_422 = k_std_set_empty_3e935d9a();
t_423 = k_std_set_empty_a40026b3();
t_424 = k_std_set_empty_d71be67b();
t_425 = k_std_set_empty_3e935d9a();
r_433 = Tstrata_kernel_dependencies_Footprint { f_0: t_422, f_1: t_423, f_2: t_424, f_3: t_425 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_426 = __f0.clone();
t_427 = k_std_set_empty_3e935d9a();
t_428 = k_std_set_empty_a40026b3();
t_429 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_430 = k_std_set_empty_d71be67b();
t_431 = k_std_set_insert_a9d5ad60_u(t_429, t_430, v_426);
t_432 = k_std_set_empty_3e935d9a();
r_433 = Tstrata_kernel_dependencies_Footprint { f_0: t_427, f_1: t_428, f_2: t_431, f_3: t_432 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_433;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_434 = __f0.clone();
t_435 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_435;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_436 = k_std_set_empty_3e935d9a();
t_437 = k_std_set_empty_a40026b3();
t_438 = k_std_set_empty_d71be67b();
t_439 = k_std_set_empty_3e935d9a();
r_447 = Tstrata_kernel_dependencies_Footprint { f_0: t_436, f_1: t_437, f_2: t_438, f_3: t_439 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_440 = __f0.clone();
t_441 = k_std_set_empty_3e935d9a();
t_442 = k_std_set_empty_a40026b3();
t_443 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_444 = k_std_set_empty_d71be67b();
t_445 = k_std_set_insert_a9d5ad60_u(t_443, t_444, v_440);
t_446 = k_std_set_empty_3e935d9a();
r_447 = Tstrata_kernel_dependencies_Footprint { f_0: t_441, f_1: t_442, f_2: t_445, f_3: t_446 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_447;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_448 = __f0.clone();
t_449 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_449;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_450 = k_std_set_empty_3e935d9a();
t_451 = k_std_set_empty_a40026b3();
t_452 = k_std_set_empty_d71be67b();
t_453 = k_std_set_empty_3e935d9a();
r_461 = Tstrata_kernel_dependencies_Footprint { f_0: t_450, f_1: t_451, f_2: t_452, f_3: t_453 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_454 = __f0.clone();
t_455 = k_std_set_empty_3e935d9a();
t_456 = k_std_set_empty_a40026b3();
t_457 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_458 = k_std_set_empty_d71be67b();
t_459 = k_std_set_insert_a9d5ad60_u(t_457, t_458, v_454);
t_460 = k_std_set_empty_3e935d9a();
r_461 = Tstrata_kernel_dependencies_Footprint { f_0: t_455, f_1: t_456, f_2: t_459, f_3: t_460 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_461;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_462 = __f0.clone();
t_463 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_463;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_464 = k_std_set_empty_3e935d9a();
t_465 = k_std_set_empty_a40026b3();
t_466 = k_std_set_empty_d71be67b();
t_467 = k_std_set_empty_3e935d9a();
r_475 = Tstrata_kernel_dependencies_Footprint { f_0: t_464, f_1: t_465, f_2: t_466, f_3: t_467 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_468 = __f0.clone();
t_469 = k_std_set_empty_3e935d9a();
t_470 = k_std_set_empty_a40026b3();
t_471 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_472 = k_std_set_empty_d71be67b();
t_473 = k_std_set_insert_a9d5ad60_u(t_471, t_472, v_468);
t_474 = k_std_set_empty_3e935d9a();
r_475 = Tstrata_kernel_dependencies_Footprint { f_0: t_469, f_1: t_470, f_2: t_473, f_3: t_474 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_475;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_476 = __f0.clone();
v_477 = __f1.clone();
t_478 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_478;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_479 = k_std_set_empty_3e935d9a();
t_480 = k_std_set_empty_a40026b3();
t_481 = k_std_set_empty_d71be67b();
t_482 = k_std_set_empty_3e935d9a();
r_490 = Tstrata_kernel_dependencies_Footprint { f_0: t_479, f_1: t_480, f_2: t_481, f_3: t_482 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_483 = __f0.clone();
t_484 = k_std_set_empty_3e935d9a();
t_485 = k_std_set_empty_a40026b3();
t_486 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_487 = k_std_set_empty_d71be67b();
t_488 = k_std_set_insert_a9d5ad60_u(t_486, t_487, v_483);
t_489 = k_std_set_empty_3e935d9a();
r_490 = Tstrata_kernel_dependencies_Footprint { f_0: t_484, f_1: t_485, f_2: t_488, f_3: t_489 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_490;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_491 = __f0.clone();
t_492 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_492;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_493 = k_std_set_empty_3e935d9a();
t_494 = k_std_set_empty_a40026b3();
t_495 = k_std_set_empty_d71be67b();
t_496 = k_std_set_empty_3e935d9a();
r_504 = Tstrata_kernel_dependencies_Footprint { f_0: t_493, f_1: t_494, f_2: t_495, f_3: t_496 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_497 = __f0.clone();
t_498 = k_std_set_empty_3e935d9a();
t_499 = k_std_set_empty_a40026b3();
t_500 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_501 = k_std_set_empty_d71be67b();
t_502 = k_std_set_insert_a9d5ad60_u(t_500, t_501, v_497);
t_503 = k_std_set_empty_3e935d9a();
r_504 = Tstrata_kernel_dependencies_Footprint { f_0: t_498, f_1: t_499, f_2: t_502, f_3: t_503 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_504;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_505 = __f0.clone();
v_506 = __f1.clone();
t_507 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_507;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_508 = k_std_set_empty_3e935d9a();
t_509 = k_std_set_empty_a40026b3();
t_510 = k_std_set_empty_d71be67b();
t_511 = k_std_set_empty_3e935d9a();
r_519 = Tstrata_kernel_dependencies_Footprint { f_0: t_508, f_1: t_509, f_2: t_510, f_3: t_511 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_512 = __f0.clone();
t_513 = k_std_set_empty_3e935d9a();
t_514 = k_std_set_empty_a40026b3();
t_515 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_516 = k_std_set_empty_d71be67b();
t_517 = k_std_set_insert_a9d5ad60_u(t_515, t_516, v_512);
t_518 = k_std_set_empty_3e935d9a();
r_519 = Tstrata_kernel_dependencies_Footprint { f_0: t_513, f_1: t_514, f_2: t_517, f_3: t_518 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_519;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_520 = __f0.clone();
t_521 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_521;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_522 = k_std_set_empty_3e935d9a();
t_523 = k_std_set_empty_a40026b3();
t_524 = k_std_set_empty_d71be67b();
t_525 = k_std_set_empty_3e935d9a();
r_533 = Tstrata_kernel_dependencies_Footprint { f_0: t_522, f_1: t_523, f_2: t_524, f_3: t_525 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_526 = __f0.clone();
t_527 = k_std_set_empty_3e935d9a();
t_528 = k_std_set_empty_a40026b3();
t_529 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_530 = k_std_set_empty_d71be67b();
t_531 = k_std_set_insert_a9d5ad60_u(t_529, t_530, v_526);
t_532 = k_std_set_empty_3e935d9a();
r_533 = Tstrata_kernel_dependencies_Footprint { f_0: t_527, f_1: t_528, f_2: t_531, f_3: t_532 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_533;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_534 = __f0.clone();
v_535 = __f1.clone();
t_536 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_536;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_537 = k_std_set_empty_3e935d9a();
t_538 = k_std_set_empty_a40026b3();
t_539 = k_std_set_empty_d71be67b();
t_540 = k_std_set_empty_3e935d9a();
r_548 = Tstrata_kernel_dependencies_Footprint { f_0: t_537, f_1: t_538, f_2: t_539, f_3: t_540 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_541 = __f0.clone();
t_542 = k_std_set_empty_3e935d9a();
t_543 = k_std_set_empty_a40026b3();
t_544 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_545 = k_std_set_empty_d71be67b();
t_546 = k_std_set_insert_a9d5ad60_u(t_544, t_545, v_541);
t_547 = k_std_set_empty_3e935d9a();
r_548 = Tstrata_kernel_dependencies_Footprint { f_0: t_542, f_1: t_543, f_2: t_546, f_3: t_547 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_548;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_549 = __f0.clone();
t_550 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_550;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_551 = k_std_set_empty_3e935d9a();
t_552 = k_std_set_empty_a40026b3();
t_553 = k_std_set_empty_d71be67b();
t_554 = k_std_set_empty_3e935d9a();
r_562 = Tstrata_kernel_dependencies_Footprint { f_0: t_551, f_1: t_552, f_2: t_553, f_3: t_554 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_555 = __f0.clone();
t_556 = k_std_set_empty_3e935d9a();
t_557 = k_std_set_empty_a40026b3();
t_558 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_559 = k_std_set_empty_d71be67b();
t_560 = k_std_set_insert_a9d5ad60_u(t_558, t_559, v_555);
t_561 = k_std_set_empty_3e935d9a();
r_562 = Tstrata_kernel_dependencies_Footprint { f_0: t_556, f_1: t_557, f_2: t_560, f_3: t_561 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_562;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_563 = __f0.clone();
v_564 = __f1.clone();
t_565 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_565;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_566 = k_std_set_empty_3e935d9a();
t_567 = k_std_set_empty_a40026b3();
t_568 = k_std_set_empty_d71be67b();
t_569 = k_std_set_empty_3e935d9a();
r_577 = Tstrata_kernel_dependencies_Footprint { f_0: t_566, f_1: t_567, f_2: t_568, f_3: t_569 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_570 = __f0.clone();
t_571 = k_std_set_empty_3e935d9a();
t_572 = k_std_set_empty_a40026b3();
t_573 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_574 = k_std_set_empty_d71be67b();
t_575 = k_std_set_insert_a9d5ad60_u(t_573, t_574, v_570);
t_576 = k_std_set_empty_3e935d9a();
r_577 = Tstrata_kernel_dependencies_Footprint { f_0: t_571, f_1: t_572, f_2: t_575, f_3: t_576 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_577;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_578 = __f0.clone();
t_579 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_579;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_580 = k_std_set_empty_3e935d9a();
t_581 = k_std_set_empty_a40026b3();
t_582 = k_std_set_empty_d71be67b();
t_583 = k_std_set_empty_3e935d9a();
r_591 = Tstrata_kernel_dependencies_Footprint { f_0: t_580, f_1: t_581, f_2: t_582, f_3: t_583 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_584 = __f0.clone();
t_585 = k_std_set_empty_3e935d9a();
t_586 = k_std_set_empty_a40026b3();
t_587 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_588 = k_std_set_empty_d71be67b();
t_589 = k_std_set_insert_a9d5ad60_u(t_587, t_588, v_584);
t_590 = k_std_set_empty_3e935d9a();
r_591 = Tstrata_kernel_dependencies_Footprint { f_0: t_585, f_1: t_586, f_2: t_589, f_3: t_590 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_591;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_592 = __f0.clone();
v_593 = __f1.clone();
t_594 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_595 = a1.f_1.clone();
t_596 = k_std_map_get_72d7be2b_u(t_594, t_595, v_592.clone());
{ let __nm_s = t_596;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_611 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_597 = __f0.clone();
t_598 = v_597.f_2.clone();
t_599 = k_std_map_keys_76c50f89(t_598);
t_600 = k_std_set_empty_3e935d9a();
t_601 = t_600;
t_603 = 0u64;
t_604 = (t_599.len() as u64);
'l_L_605: loop {
__nm_tick("strata.kernel.dependencies.footprint");
if ((((t_603) >= (t_604)) as u8)) != 0 {
break 'l_L_605;
} else {
}
t_602 = t_599[__nm_ix(t_603)].clone();
t_606 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_607 = k_std_Tuple2_cmp_04ec56b6(t_606);
t_608 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_609 = (&*(t_607))(t_608);
t_610 = Tstd_Tuple2_8f02d251 { f_0: v_592.clone(), f_1: t_602 };
t_601 = k_std_set_insert_cf303724_u(t_609, t_601, t_610);
t_603 = (t_603).wrapping_add(1u64);
}
r_611 = t_601;
}
_ => {
__nm_trap();
}
}
}
t_612 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_613 = k_std_set_empty_a40026b3();
t_614 = k_std_set_insert_05310601_u(t_612, t_613, v_592);
t_615 = k_std_set_empty_d71be67b();
t_616 = k_std_set_empty_3e935d9a();
r_941 = Tstrata_kernel_dependencies_Footprint { f_0: r_611, f_1: t_614, f_2: t_615, f_3: t_616 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_617 = __f0.clone();
t_618 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_618;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_619 = k_std_set_empty_3e935d9a();
t_620 = k_std_set_empty_a40026b3();
t_621 = k_std_set_empty_d71be67b();
t_622 = k_std_set_empty_3e935d9a();
r_630 = Tstrata_kernel_dependencies_Footprint { f_0: t_619, f_1: t_620, f_2: t_621, f_3: t_622 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_623 = __f0.clone();
t_624 = k_std_set_empty_3e935d9a();
t_625 = k_std_set_empty_a40026b3();
t_626 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_627 = k_std_set_empty_d71be67b();
t_628 = k_std_set_insert_a9d5ad60_u(t_626, t_627, v_623);
t_629 = k_std_set_empty_3e935d9a();
r_630 = Tstrata_kernel_dependencies_Footprint { f_0: t_624, f_1: t_625, f_2: t_628, f_3: t_629 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_630;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_631 = __f0.clone();
t_632 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_632;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_633 = k_std_set_empty_3e935d9a();
t_634 = k_std_set_empty_a40026b3();
t_635 = k_std_set_empty_d71be67b();
t_636 = k_std_set_empty_3e935d9a();
r_644 = Tstrata_kernel_dependencies_Footprint { f_0: t_633, f_1: t_634, f_2: t_635, f_3: t_636 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_637 = __f0.clone();
t_638 = k_std_set_empty_3e935d9a();
t_639 = k_std_set_empty_a40026b3();
t_640 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_641 = k_std_set_empty_d71be67b();
t_642 = k_std_set_insert_a9d5ad60_u(t_640, t_641, v_637);
t_643 = k_std_set_empty_3e935d9a();
r_644 = Tstrata_kernel_dependencies_Footprint { f_0: t_638, f_1: t_639, f_2: t_642, f_3: t_643 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_644;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_645 = __f0.clone();
t_646 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_646;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_647 = k_std_set_empty_3e935d9a();
t_648 = k_std_set_empty_a40026b3();
t_649 = k_std_set_empty_d71be67b();
t_650 = k_std_set_empty_3e935d9a();
r_658 = Tstrata_kernel_dependencies_Footprint { f_0: t_647, f_1: t_648, f_2: t_649, f_3: t_650 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_651 = __f0.clone();
t_652 = k_std_set_empty_3e935d9a();
t_653 = k_std_set_empty_a40026b3();
t_654 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_655 = k_std_set_empty_d71be67b();
t_656 = k_std_set_insert_a9d5ad60_u(t_654, t_655, v_651);
t_657 = k_std_set_empty_3e935d9a();
r_658 = Tstrata_kernel_dependencies_Footprint { f_0: t_652, f_1: t_653, f_2: t_656, f_3: t_657 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_658;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_659 = __f0.clone();
t_660 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_660;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_661 = k_std_set_empty_3e935d9a();
t_662 = k_std_set_empty_a40026b3();
t_663 = k_std_set_empty_d71be67b();
t_664 = k_std_set_empty_3e935d9a();
r_672 = Tstrata_kernel_dependencies_Footprint { f_0: t_661, f_1: t_662, f_2: t_663, f_3: t_664 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_665 = __f0.clone();
t_666 = k_std_set_empty_3e935d9a();
t_667 = k_std_set_empty_a40026b3();
t_668 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_669 = k_std_set_empty_d71be67b();
t_670 = k_std_set_insert_a9d5ad60_u(t_668, t_669, v_665);
t_671 = k_std_set_empty_3e935d9a();
r_672 = Tstrata_kernel_dependencies_Footprint { f_0: t_666, f_1: t_667, f_2: t_670, f_3: t_671 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_672;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_673 = __f0.clone();
t_674 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_674;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_675 = k_std_set_empty_3e935d9a();
t_676 = k_std_set_empty_a40026b3();
t_677 = k_std_set_empty_d71be67b();
t_678 = k_std_set_empty_3e935d9a();
r_686 = Tstrata_kernel_dependencies_Footprint { f_0: t_675, f_1: t_676, f_2: t_677, f_3: t_678 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_679 = __f0.clone();
t_680 = k_std_set_empty_3e935d9a();
t_681 = k_std_set_empty_a40026b3();
t_682 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_683 = k_std_set_empty_d71be67b();
t_684 = k_std_set_insert_a9d5ad60_u(t_682, t_683, v_679);
t_685 = k_std_set_empty_3e935d9a();
r_686 = Tstrata_kernel_dependencies_Footprint { f_0: t_680, f_1: t_681, f_2: t_684, f_3: t_685 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_686;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_687 = __f0.clone();
t_688 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_688;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_689 = k_std_set_empty_3e935d9a();
t_690 = k_std_set_empty_a40026b3();
t_691 = k_std_set_empty_d71be67b();
t_692 = k_std_set_empty_3e935d9a();
r_700 = Tstrata_kernel_dependencies_Footprint { f_0: t_689, f_1: t_690, f_2: t_691, f_3: t_692 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_693 = __f0.clone();
t_694 = k_std_set_empty_3e935d9a();
t_695 = k_std_set_empty_a40026b3();
t_696 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_697 = k_std_set_empty_d71be67b();
t_698 = k_std_set_insert_a9d5ad60_u(t_696, t_697, v_693);
t_699 = k_std_set_empty_3e935d9a();
r_700 = Tstrata_kernel_dependencies_Footprint { f_0: t_694, f_1: t_695, f_2: t_698, f_3: t_699 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_700;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_701 = __f0.clone();
t_702 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_702;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_703 = k_std_set_empty_3e935d9a();
t_704 = k_std_set_empty_a40026b3();
t_705 = k_std_set_empty_d71be67b();
t_706 = k_std_set_empty_3e935d9a();
r_714 = Tstrata_kernel_dependencies_Footprint { f_0: t_703, f_1: t_704, f_2: t_705, f_3: t_706 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_707 = __f0.clone();
t_708 = k_std_set_empty_3e935d9a();
t_709 = k_std_set_empty_a40026b3();
t_710 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_711 = k_std_set_empty_d71be67b();
t_712 = k_std_set_insert_a9d5ad60_u(t_710, t_711, v_707);
t_713 = k_std_set_empty_3e935d9a();
r_714 = Tstrata_kernel_dependencies_Footprint { f_0: t_708, f_1: t_709, f_2: t_712, f_3: t_713 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_714;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_715 = __f0.clone();
t_716 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_716;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_717 = k_std_set_empty_3e935d9a();
t_718 = k_std_set_empty_a40026b3();
t_719 = k_std_set_empty_d71be67b();
t_720 = k_std_set_empty_3e935d9a();
r_728 = Tstrata_kernel_dependencies_Footprint { f_0: t_717, f_1: t_718, f_2: t_719, f_3: t_720 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_721 = __f0.clone();
t_722 = k_std_set_empty_3e935d9a();
t_723 = k_std_set_empty_a40026b3();
t_724 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_725 = k_std_set_empty_d71be67b();
t_726 = k_std_set_insert_a9d5ad60_u(t_724, t_725, v_721);
t_727 = k_std_set_empty_3e935d9a();
r_728 = Tstrata_kernel_dependencies_Footprint { f_0: t_722, f_1: t_723, f_2: t_726, f_3: t_727 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_728;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_729 = __f0.clone();
t_730 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_730;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_731 = k_std_set_empty_3e935d9a();
t_732 = k_std_set_empty_a40026b3();
t_733 = k_std_set_empty_d71be67b();
t_734 = k_std_set_empty_3e935d9a();
r_742 = Tstrata_kernel_dependencies_Footprint { f_0: t_731, f_1: t_732, f_2: t_733, f_3: t_734 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_735 = __f0.clone();
t_736 = k_std_set_empty_3e935d9a();
t_737 = k_std_set_empty_a40026b3();
t_738 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_739 = k_std_set_empty_d71be67b();
t_740 = k_std_set_insert_a9d5ad60_u(t_738, t_739, v_735);
t_741 = k_std_set_empty_3e935d9a();
r_742 = Tstrata_kernel_dependencies_Footprint { f_0: t_736, f_1: t_737, f_2: t_740, f_3: t_741 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_742;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_743 = __f0.clone();
v_744 = __f1.clone();
t_745 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_745;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_746 = k_std_set_empty_3e935d9a();
t_747 = k_std_set_empty_a40026b3();
t_748 = k_std_set_empty_d71be67b();
t_749 = k_std_set_empty_3e935d9a();
r_757 = Tstrata_kernel_dependencies_Footprint { f_0: t_746, f_1: t_747, f_2: t_748, f_3: t_749 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_750 = __f0.clone();
t_751 = k_std_set_empty_3e935d9a();
t_752 = k_std_set_empty_a40026b3();
t_753 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_754 = k_std_set_empty_d71be67b();
t_755 = k_std_set_insert_a9d5ad60_u(t_753, t_754, v_750);
t_756 = k_std_set_empty_3e935d9a();
r_757 = Tstrata_kernel_dependencies_Footprint { f_0: t_751, f_1: t_752, f_2: t_755, f_3: t_756 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_757;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_758 = __f0.clone();
t_759 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_759;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_760 = k_std_set_empty_3e935d9a();
t_761 = k_std_set_empty_a40026b3();
t_762 = k_std_set_empty_d71be67b();
t_763 = k_std_set_empty_3e935d9a();
r_771 = Tstrata_kernel_dependencies_Footprint { f_0: t_760, f_1: t_761, f_2: t_762, f_3: t_763 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_764 = __f0.clone();
t_765 = k_std_set_empty_3e935d9a();
t_766 = k_std_set_empty_a40026b3();
t_767 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_768 = k_std_set_empty_d71be67b();
t_769 = k_std_set_insert_a9d5ad60_u(t_767, t_768, v_764);
t_770 = k_std_set_empty_3e935d9a();
r_771 = Tstrata_kernel_dependencies_Footprint { f_0: t_765, f_1: t_766, f_2: t_769, f_3: t_770 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_771;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_772 = __f0.clone();
t_773 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_773;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_774 = k_std_set_empty_3e935d9a();
t_775 = k_std_set_empty_a40026b3();
t_776 = k_std_set_empty_d71be67b();
t_777 = k_std_set_empty_3e935d9a();
r_785 = Tstrata_kernel_dependencies_Footprint { f_0: t_774, f_1: t_775, f_2: t_776, f_3: t_777 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_778 = __f0.clone();
t_779 = k_std_set_empty_3e935d9a();
t_780 = k_std_set_empty_a40026b3();
t_781 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_782 = k_std_set_empty_d71be67b();
t_783 = k_std_set_insert_a9d5ad60_u(t_781, t_782, v_778);
t_784 = k_std_set_empty_3e935d9a();
r_785 = Tstrata_kernel_dependencies_Footprint { f_0: t_779, f_1: t_780, f_2: t_783, f_3: t_784 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_785;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_786 = __f0.clone();
v_787 = __f1.clone();
v_788 = __f2.clone();
t_789 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_790 = k_std_Tuple2_cmp_04ec56b6(t_789);
t_791 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_792 = (&*(t_790))(t_791);
t_793 = k_std_set_empty_3e935d9a();
t_794 = Tstd_Tuple2_8f02d251 { f_0: v_786.clone(), f_1: v_787 };
t_795 = k_std_set_insert_cf303724_u(t_792, t_793, t_794);
t_796 = k_std_set_empty_a40026b3();
t_797 = k_std_set_empty_d71be67b();
t_798 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_799 = k_std_Tuple2_cmp_04ec56b6(t_798);
t_800 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_801 = (&*(t_799))(t_800);
t_802 = k_std_set_empty_3e935d9a();
t_803 = Tstd_Tuple2_8f02d251 { f_0: v_786, f_1: v_788 };
t_804 = k_std_set_insert_cf303724_u(t_801, t_802, t_803);
r_941 = Tstrata_kernel_dependencies_Footprint { f_0: t_795, f_1: t_796, f_2: t_797, f_3: t_804 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_805 = __f0.clone();
v_806 = __f1.clone();
v_807 = __f2.clone();
v_808 = __f3.clone();
t_809 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_810 = k_std_Tuple2_cmp_04ec56b6(t_809);
t_811 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_812 = (&*(t_810))(t_811);
t_813 = k_std_set_empty_3e935d9a();
t_814 = Tstd_Tuple2_8f02d251 { f_0: v_805.clone(), f_1: v_806 };
t_815 = k_std_set_insert_cf303724_u(t_812, t_813, t_814);
t_816 = k_std_set_empty_a40026b3();
t_817 = k_std_set_empty_d71be67b();
t_818 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_805, v_807);
{ let __nm_s = t_818;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_831 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_819 = __f0.clone();
t_820 = v_819.f_2.clone();
t_821 = k_strata_kernel_types_FieldType_ref_target_01044950(t_820);
{ let __nm_s = t_821;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_830 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_822 = __f0.clone();
t_823 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_824 = k_std_Tuple2_cmp_04ec56b6(t_823);
t_825 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_826 = (&*(t_824))(t_825);
t_827 = k_std_set_empty_3e935d9a();
t_828 = v_822.f_0.clone();
t_829 = Tstd_Tuple2_8f02d251 { f_0: t_828, f_1: v_808 };
r_830 = k_std_set_insert_cf303724_u(t_826, t_827, t_829);
}
_ => {
__nm_trap();
}
}
}
r_831 = r_830;
}
_ => {
__nm_trap();
}
}
}
r_941 = Tstrata_kernel_dependencies_Footprint { f_0: t_815, f_1: t_816, f_2: t_817, f_3: r_831 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_832 = __f0.clone();
v_833 = __f1.clone();
v_834 = __f2.clone();
v_835 = __f3.clone();
v_836 = __f4.clone();
v_837 = __f5.clone();
t_838 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_832.clone(), v_833.clone());
{ let __nm_s = t_838;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_840 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_839 = __f0.clone();
r_840 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_840) != 0 {
t_841 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_842 = k_std_Tuple2_cmp_04ec56b6(t_841);
t_843 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_844 = (&*(t_842))(t_843);
t_845 = k_std_set_empty_3e935d9a();
t_846 = Tstd_Tuple2_8f02d251 { f_0: v_832, f_1: v_833 };
t_847 = k_std_set_insert_cf303724_u(t_844, t_845, t_846);
t_848 = k_std_set_empty_a40026b3();
t_849 = k_std_set_empty_d71be67b();
t_850 = k_std_set_empty_3e935d9a();
r_855 = Tstrata_kernel_dependencies_Footprint { f_0: t_847, f_1: t_848, f_2: t_849, f_3: t_850 };
} else {
t_851 = k_std_set_empty_3e935d9a();
t_852 = k_std_set_empty_a40026b3();
t_853 = k_std_set_empty_d71be67b();
t_854 = k_std_set_empty_3e935d9a();
r_855 = Tstrata_kernel_dependencies_Footprint { f_0: t_851, f_1: t_852, f_2: t_853, f_3: t_854 };
}
r_941 = r_855;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_856 = __f0.clone();
v_857 = __f1.clone();
t_858 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_858;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_859 = k_std_set_empty_3e935d9a();
t_860 = k_std_set_empty_a40026b3();
t_861 = k_std_set_empty_d71be67b();
t_862 = k_std_set_empty_3e935d9a();
r_870 = Tstrata_kernel_dependencies_Footprint { f_0: t_859, f_1: t_860, f_2: t_861, f_3: t_862 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_863 = __f0.clone();
t_864 = k_std_set_empty_3e935d9a();
t_865 = k_std_set_empty_a40026b3();
t_866 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_867 = k_std_set_empty_d71be67b();
t_868 = k_std_set_insert_a9d5ad60_u(t_866, t_867, v_863);
t_869 = k_std_set_empty_3e935d9a();
r_870 = Tstrata_kernel_dependencies_Footprint { f_0: t_864, f_1: t_865, f_2: t_868, f_3: t_869 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_870;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_871 = __f0.clone();
t_872 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_872;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_873 = k_std_set_empty_3e935d9a();
t_874 = k_std_set_empty_a40026b3();
t_875 = k_std_set_empty_d71be67b();
t_876 = k_std_set_empty_3e935d9a();
r_884 = Tstrata_kernel_dependencies_Footprint { f_0: t_873, f_1: t_874, f_2: t_875, f_3: t_876 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_877 = __f0.clone();
t_878 = k_std_set_empty_3e935d9a();
t_879 = k_std_set_empty_a40026b3();
t_880 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_881 = k_std_set_empty_d71be67b();
t_882 = k_std_set_insert_a9d5ad60_u(t_880, t_881, v_877);
t_883 = k_std_set_empty_3e935d9a();
r_884 = Tstrata_kernel_dependencies_Footprint { f_0: t_878, f_1: t_879, f_2: t_882, f_3: t_883 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_884;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_885 = __f0.clone();
t_886 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_886;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_887 = k_std_set_empty_3e935d9a();
t_888 = k_std_set_empty_a40026b3();
t_889 = k_std_set_empty_d71be67b();
t_890 = k_std_set_empty_3e935d9a();
r_898 = Tstrata_kernel_dependencies_Footprint { f_0: t_887, f_1: t_888, f_2: t_889, f_3: t_890 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_891 = __f0.clone();
t_892 = k_std_set_empty_3e935d9a();
t_893 = k_std_set_empty_a40026b3();
t_894 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_895 = k_std_set_empty_d71be67b();
t_896 = k_std_set_insert_a9d5ad60_u(t_894, t_895, v_891);
t_897 = k_std_set_empty_3e935d9a();
r_898 = Tstrata_kernel_dependencies_Footprint { f_0: t_892, f_1: t_893, f_2: t_896, f_3: t_897 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_898;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_899 = __f0.clone();
t_900 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_900;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_901 = k_std_set_empty_3e935d9a();
t_902 = k_std_set_empty_a40026b3();
t_903 = k_std_set_empty_d71be67b();
t_904 = k_std_set_empty_3e935d9a();
r_912 = Tstrata_kernel_dependencies_Footprint { f_0: t_901, f_1: t_902, f_2: t_903, f_3: t_904 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_905 = __f0.clone();
t_906 = k_std_set_empty_3e935d9a();
t_907 = k_std_set_empty_a40026b3();
t_908 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_909 = k_std_set_empty_d71be67b();
t_910 = k_std_set_insert_a9d5ad60_u(t_908, t_909, v_905);
t_911 = k_std_set_empty_3e935d9a();
r_912 = Tstrata_kernel_dependencies_Footprint { f_0: t_906, f_1: t_907, f_2: t_910, f_3: t_911 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_912;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_913 = __f0.clone();
t_914 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_914;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_915 = k_std_set_empty_3e935d9a();
t_916 = k_std_set_empty_a40026b3();
t_917 = k_std_set_empty_d71be67b();
t_918 = k_std_set_empty_3e935d9a();
r_926 = Tstrata_kernel_dependencies_Footprint { f_0: t_915, f_1: t_916, f_2: t_917, f_3: t_918 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_919 = __f0.clone();
t_920 = k_std_set_empty_3e935d9a();
t_921 = k_std_set_empty_a40026b3();
t_922 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_923 = k_std_set_empty_d71be67b();
t_924 = k_std_set_insert_a9d5ad60_u(t_922, t_923, v_919);
t_925 = k_std_set_empty_3e935d9a();
r_926 = Tstrata_kernel_dependencies_Footprint { f_0: t_920, f_1: t_921, f_2: t_924, f_3: t_925 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_926;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_927 = __f0.clone();
t_928 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_928;
match &*__nm_s.v {
__nm_Tstd_Option_2c93d708::C0 => {
t_929 = k_std_set_empty_3e935d9a();
t_930 = k_std_set_empty_a40026b3();
t_931 = k_std_set_empty_d71be67b();
t_932 = k_std_set_empty_3e935d9a();
r_940 = Tstrata_kernel_dependencies_Footprint { f_0: t_929, f_1: t_930, f_2: t_931, f_3: t_932 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_933 = __f0.clone();
t_934 = k_std_set_empty_3e935d9a();
t_935 = k_std_set_empty_a40026b3();
t_936 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_937 = k_std_set_empty_d71be67b();
t_938 = k_std_set_insert_a9d5ad60_u(t_936, t_937, v_933);
t_939 = k_std_set_empty_3e935d9a();
r_940 = Tstrata_kernel_dependencies_Footprint { f_0: t_934, f_1: t_935, f_2: t_938, f_3: t_939 };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_940;
}
_ => {
__nm_trap();
}
}
}
return r_941;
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
let mut t_10: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_11: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_15: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_16: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_17: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_18: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_19: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_20: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut r_21: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut r_22: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut t_24: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_25: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_26: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_31: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_39: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_43: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_44: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_45: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_46: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_47: u8 = 0u8;
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_54: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_55: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_60: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_61: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_62: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_68: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_74: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_79: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_81: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_82: u8 = 0u8;
let mut t_90: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_91: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_92: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_93: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_94: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_96: u8 = 0u8;
let mut t_97: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_98: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_99: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_100: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
x_0 = a1.f_0.clone();
x_1 = a2.f_0.clone();
t_2 = k_std_map_entries_1e9d8282(x_0);
t_3 = Arc::new(Vec::<Tstd_Tuple3_62490a0d>::new());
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
t_10 = a0.f_2.clone();
t_11 = t_5.f_0.clone();
t_12 = k_std_set_has_e18df56a_u(t_9, t_10, t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_15 = t_5.f_0.clone();
t_16 = k_std_map_get_38f59e90_u(t_14, x_1.clone(), t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_21 = t_4;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_5.f_0.clone();
t_19 = t_5.f_1.clone();
t_20 = Tstd_Tuple3_62490a0d { f_0: t_18, f_1: t_19, f_2: v_17 };
r_21 = { let mut __t = t_4; let __v = t_20; __nm_push("strata.kernel.dependencies.impact_between", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
} else {
r_22 = t_4;
}
t_4 = r_22;
t_6 = (t_6).wrapping_add(1u64);
}
x_23 = t_4;
t_24 = k_std_set_empty_d71be67b();
t_25 = t_24;
t_27 = 0u64;
t_28 = (x_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = x_23[__nm_ix(t_27)].clone();
t_30 = t_26.f_1.clone();
t_31 = t_26.f_2.clone();
t_38 = { let __c0 = a0.f_0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_32(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_39 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_40 = k_std_Tuple2_cmp_04ec56b6(t_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = (&*(t_40))(t_41);
t_43 = t_30.f_1.clone();
t_44 = t_31.f_1.clone();
t_45 = k_std_set_inter_84826825_u(t_42, t_43, t_44);
t_46 = k_std_set_elements_e635f88a(t_45);
t_47 = k_std_array_any_d95f9cce_u(t_38, t_46);
t_51 = { let __c0 = a0.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_48(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = t_30.f_0.clone();
t_54 = t_31.f_0.clone();
t_55 = k_std_set_inter_dbadedf4_u(t_52, t_53, t_54);
t_56 = k_std_set_elements_f0e6db89(t_55);
t_57 = k_std_array_any_77ece951_u(t_51, t_56);
t_58 = ((t_47) | (t_57));
if (t_58) != 0 {
t_59 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_60 = t_26.f_0.clone();
r_61 = k_std_set_insert_a9d5ad60_u(t_59, t_25, t_60);
} else {
r_61 = t_25;
}
t_25 = r_61;
t_27 = (t_27).wrapping_add(1u64);
}
x_62 = t_25;
t_63 = Big::S(0i64);
t_64 = __nm_bofu((((x_23.len() as u64)) as u128));
t_65 = Big::S(1i64);
t_66 = __nm_badd(t_64, t_65);
t_67 = k_std_array_range_b5e8a0dd_u(t_63, t_66);
t_68 = x_62;
t_70 = 0u64;
t_71 = (t_67.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_67[__nm_ix(t_70)].clone();
t_73 = t_68;
t_75 = 0u64;
t_76 = (x_23.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_23[__nm_ix(t_75)].clone();
t_78 = t_74.f_1.clone();
t_79 = t_74.f_2.clone();
t_80 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_81 = t_74.f_0.clone();
t_82 = k_std_set_has_e18df56a_u(t_80, t_73.clone(), t_81);
if (t_82) != 0 {
r_100 = t_73;
} else {
t_90 = { let __c0 = t_73.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_83(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_91 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_92 = t_78.f_2.clone();
t_93 = t_79.f_2.clone();
t_94 = k_std_set_inter_0cc153b5_u(t_91, t_92, t_93);
t_95 = k_std_set_elements_1e0e2f82(t_94);
t_96 = k_std_array_any_5533c468_u(t_90, t_95);
if (t_96) != 0 {
t_97 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_98 = t_74.f_0.clone();
r_99 = k_std_set_insert_a9d5ad60_u(t_97, t_73, t_98);
} else {
r_99 = t_73;
}
r_100 = r_99;
}
t_73 = r_100;
t_75 = (t_75).wrapping_add(1u64);
}
t_68 = t_73;
t_70 = (t_70).wrapping_add(1u64);
}
return t_68;
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_32(mut cp_37: Tstd_Set_bdc8c710, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = k_std_Tuple2_cmp_04ec56b6(t_33);
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = (&*(t_34))(t_35);
return k_std_set_has_fc4c0a4e_u(t_36, cp_37, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_48(mut cp_50: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_49: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_49 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_49, cp_50, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_83(mut cp_85: Tstd_Set_af8caed9, mut cp_88: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_84: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_86: u8 = 0u8;
let mut t_87: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_89: u8 = 0u8;
t_84 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_86 = k_std_set_has_e18df56a_u(t_84, cp_85, a0.clone());
t_87 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_89 = k_std_set_has_e18df56a_u(t_87, cp_88, a0);
return ((t_86) | (t_89));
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
let mut v_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: u64 = 0u64;
let mut v_11: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_12: u8 = 0u8;
let mut v_13: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_22: u64 = 0u64;
let mut v_23: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_27: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: u64 = 0u64;
let mut v_30: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut tcp_a0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut tcp_a1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.same_or_wider");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
t_0 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_0, a1);
}
__nm_Tstrata_types_FieldType::C1 => {
t_1 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_1, a1);
}
__nm_Tstrata_types_FieldType::C2 => {
t_2 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C2) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_2, a1);
}
__nm_Tstrata_types_FieldType::C3 => {
t_3 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_3, a1);
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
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
v_6 = __f0.clone();
v_7 = __f1.clone();
r_12 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_4, v_6);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_8 = __f0.clone();
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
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
v_13 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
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
v_14 = __f0.clone();
v_15 = __f1.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0.clone();
tcp_a0 = v_13;
tcp_a1 = v_16;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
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
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
t_24 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C6(v_21, v_22, v_23)) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_24, a1);
}
__nm_Tstrata_types_FieldType::C7 => {
{ let __nm_s = a1;
match &*__nm_s.v {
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
v_25 = __f0.clone();
v_26 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_27 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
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

pub fn k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
return k_std_map_has_0415908f_u(t_0, t_1, a1);
}

pub fn k_strata_kernel_expr_Row_as_record_9b9f3838(mut a0: Tstrata_kernel_expr_Row) -> Tstrata_kernel_model_core_tenant_rule_language_Record {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>);
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>);
t_0 = k_strata_kernel_expr_Row_system_attribute_fa5c2375(a0.clone());
t_1 = k_strata_kernel_expr_Row_field_0a6d7961(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_expr_Row_field_0a6d7961_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>) };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<str>) -> Tstrata_types_Result_fb6d630f {
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0.clone();
t_4 = cp_1.f_0.clone();
t_5 = k_strata_kernel_state_Record_get_4ef205d7_u(t_4, v_3);
r_8 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_5)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_6);
r_8 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Value { k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>) };
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<str>) -> Tstrata_types_Value {
let mut t_2: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = k_strata_kernel_expr_system_attribute_0b598687_u(t_2, a0);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_4 = __f0.clone();
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(mut cp_25: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> {
return { let __c0 = cp_25; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(mut cp_23: Tstrata_kernel_expr_Scopes, mut cp_24: Arc<str>, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> {
return { let __c0 = cp_23; let __c1 = a0; let __c2 = cp_24; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(mut cp_20: Tstrata_kernel_expr_Scopes, mut cp_21: Arc<str>, mut cp_22: Arc<str>, mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> {
return { let __c0 = cp_20; let __c1 = cp_21; let __c2 = cp_22; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_f9bc265d { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(mut cp_4: Tstrata_kernel_expr_Scopes, mut cp_7: Arc<str>, mut cp_11: Arc<str>, mut cp_12: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
let mut t_5: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_18: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_19: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
t_5 = cp_4.f_0.clone();
t_6 = t_5.f_7.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_8 = __nm_cat(&*(cp_7), &*(Arc::<str>::from(" cannot be walked here")));
t_9 = Tstrata_types_EvalError { f_0: t_8 };
r_19 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_9)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_10 = __f0.clone();
t_13 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(v_10, cp_11, cp_7, cp_12, a0);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_14 = __f0.clone();
r_18 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(v_14)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_15 = __f0.clone();
t_16 = v_15.f_1.clone();
t_17 = Tstrata_types_EvalError { f_0: t_16 };
r_18 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_17)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305(mut a0: Tstrata_kernel_expr_Scopes) -> Tstrata_kernel_model_core_tenant_rule_language_Env {
let mut t_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> = (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>);
let mut t_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> = (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5> = (Arc::new(|_p0: Arc<str>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>);
let mut t_6: Arc<dyn Fn(u8) -> i64> = (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>);
let mut t_9: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a> = (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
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

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(mut cp_65: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> {
return { let __c0 = cp_65; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(mut cp_63: Tstrata_kernel_expr_Scopes, mut cp_64: Tstrata_types_Scope, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> {
return { let __c0 = cp_63; let __c1 = a0; let __c2 = cp_64; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_7ece02a5 { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(mut cp_3: Tstrata_kernel_expr_Scopes, mut cp_6: Arc<str>, mut cp_10: Tstrata_types_Scope, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
let mut t_4: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_5: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_11: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_12: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut v_13: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_14: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_20: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_33: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_36: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_43: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut v_44: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_45: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_46: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_47: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut r_48: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_52: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_53: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_54: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_55: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_56: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_57: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_60: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_61: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_62: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
t_4 = cp_3.f_0.clone();
t_5 = t_4.f_7.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_7 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" cannot be followed here")));
t_8 = Tstrata_types_EvalError { f_0: t_7 };
r_62 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_8)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_9 = __f0.clone();
t_11 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_3, cp_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_be7687be::C0 => {
t_12 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
r_61 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_12)) };
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_kernel_model_FieldId_new_e8fb91f0(cp_6.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_15 = __f0.clone();
t_16 = v_13.f_0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = v_9.f_0.clone();
t_19 = t_18.f_5.clone();
t_20 = t_19.f_1.clone();
t_21 = t_16.f_1.clone();
t_22 = k_std_map_get_72d7be2b_u(t_17, t_20, t_21);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_23 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_24 = Tstrata_types_EvalError { f_0: t_23 };
r_56 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_24)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = v_25.f_2.clone();
t_28 = k_std_map_get_57f6cd71_u(t_26, t_27, v_15);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_29 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_30 = Tstrata_types_EvalError { f_0: t_29 };
r_55 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_30)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_2.clone();
t_33 = k_strata_kernel_types_FieldType_ref_target_01044950(t_32);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_34 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_35 = Tstrata_types_EvalError { f_0: t_34 };
r_54 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_35)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_36 = __f0.clone();
t_37 = v_36.f_2.clone();
if (t_37) != 0 {
t_38 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_39 = Tstrata_types_EvalError { f_0: t_38 };
r_53 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_39)) };
} else {
t_40 = v_36.f_0.clone();
t_41 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(v_9, t_40, a0);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_42 = __f0.clone();
{ let __nm_s = v_42;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_43 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
r_48 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_43)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_kernel_expr_Row { f_0: v_44 };
t_46 = k_strata_kernel_expr_Row_as_record_9b9f3838(t_45);
t_47 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_46)) };
r_48 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_47)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_48;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_1.clone();
t_51 = Tstrata_types_EvalError { f_0: t_50 };
r_52 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
r_54 = r_53;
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
r_60 = r_56;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_57 = __f0.clone();
t_58 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_57);
t_59 = Tstrata_types_EvalError { f_0: t_58 };
r_60 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
return r_62;
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> u8 {
let mut t_2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_2 = cp_1.f_0.clone();
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_7 = t_2.f_6.clone();
t_8 = k_std_set_elements_7ed4fff1(t_7);
return k_std_array_any_223d1bcd_u(t_6, t_8);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_3(mut cp_5: Arc<str>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_4: Arc<str> = Arc::<str>::from("");
t_4 = a0.f_0.clone();
return __nm_seq(&*(t_4), &*(cp_5));
}

pub fn k_strata_kernel_expr_Scopes_new_c5fc776a(mut a0: Tstrata_kernel_expr_Env) -> Tstrata_kernel_expr_Scopes {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_3: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_6: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_7: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_11: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_3 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_kernel_expr_Row { f_0: v_1 };
r_3 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = a0.f_1.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_7 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_kernel_expr_Row { f_0: v_5 };
r_7 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
t_8 = a0.f_2.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_11 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_kernel_expr_Row { f_0: v_9 };
r_11 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_expr_Scopes { f_0: a0, f_1: r_3, f_2: r_7, f_3: r_11 };
}

pub fn k_strata_kernel_expr_Scopes_now_642f2c56(mut a0: Tstrata_kernel_expr_Scopes) -> i64 {
let mut t_0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_4.clone();
return t_1.f_0.clone();
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstd_Option_c822ccc5 { k_strata_kernel_expr_Scopes_param_16061c00_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>) };
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> Tstd_Option_c822ccc5 {
let mut t_2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = t_2.f_3.clone();
return k_std_map_get_ede6dc89_u(t_3, t_4, a0);
}

pub fn k_strata_kernel_expr_Scopes_principal_cc21cfb7(mut a0: Tstrata_kernel_expr_Scopes) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { k_strata_kernel_expr_Scopes_record_df66cd70_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>) };
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
let mut t_2: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut v_3: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_4: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut r_5: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
t_2 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_1, a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_be7687be::C0 => {
r_5 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_3 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = a0.f_1.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = a0.f_2.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = a0.f_3.clone();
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
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_8: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: i64 = 0i64;
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_16: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: i64 = 0i64;
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: u8 = 0u8;
let mut v_24: i64 = 0i64;
let mut v_25: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0.clone();
x_7 = v_6;
t_8 = k_strata_kernel_expr_eval_1a19cd7b_u(a1, a4.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_11 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0.clone();
x_15 = v_14;
t_16 = k_strata_kernel_expr_eval_1a19cd7b_u(a2, a4.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_17 = __f0.clone();
{ let __nm_s = v_17;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_18 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_19 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_expr_eval_1a19cd7b_u(a3, a4);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_22 = __f0.clone();
{ let __nm_s = v_22;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_24 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(a5, v_20, v_25, x_7, x_15);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_27 = __f0.clone();
r_29 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_28 = __f0.clone();
r_29 = v_28.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_33 = r_29;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_30 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_31 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_32 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_34 = __f0.clone();
r_35 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_35;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_36 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_37 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_38 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_42 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_46 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>> = (Arc::new(|_p0: Tstd_Set_bfa29576| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>>);
let mut t_104: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>);
let mut t_106: Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7> = (Arc::new(|_p0: u32| -> Tstrata_types_Result_c4a3b3f7 { __nm_trap() }) as Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>);
let mut v_107: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_108: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_111: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_112: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_113: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_116: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0.clone();
t_103 = { let __c0 = a3; let __c1 = v_3; let __c2 = a0; let __c3 = v_1; (Arc::new(move |_a0: Tstd_Set_bfa29576| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>> { k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>>) };
t_104 = k_std_set_empty_dda9c184();
t_105 = (&*(t_103))(t_104);
t_106 = (&*(t_105))(a4);
r_111 = (&*(t_106))(0u32);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_107 = __f0.clone();
t_108 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_109 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_107);
t_110 = k_strata_kernel_intent_DomainError_new_996df661_u(t_108, t_109);
r_111 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_110)) };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_112 = __f0.clone();
t_113 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_114 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_112);
t_115 = k_strata_kernel_intent_DomainError_new_996df661_u(t_113, t_114);
r_116 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_115)) };
}
_ => {
__nm_trap();
}
}
}
return r_116;
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_l_4(mut cp_99: Tstrata_types_RecordId, mut cp_100: Tstrata_types_FieldId, mut cp_101: Tstrata_kernel_rules_Lookup, mut cp_102: Tstrata_types_ObjectTypeId, mut a0: Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>> {
let mut slf: Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>> = (Arc::new(|_p0: Tstd_Set_bfa29576| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>>);
slf = { let __c0 = cp_99.clone(); let __c1 = cp_100.clone(); let __c2 = cp_101.clone(); let __c3 = cp_102.clone(); (Arc::new(move |_a0: Tstd_Set_bfa29576| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>> { k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>>) };
return { let __c0 = cp_99; let __c1 = a0; let __c2 = cp_100; let __c3 = cp_101; let __c4 = cp_102; let __c5 = slf; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7> { k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>) };
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_l_5(mut cp_93: Tstrata_types_RecordId, mut cp_94: Tstd_Set_bfa29576, mut cp_95: Tstrata_types_FieldId, mut cp_96: Tstrata_kernel_rules_Lookup, mut cp_97: Tstrata_types_ObjectTypeId, mut cp_98: Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>>, mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7> {
return { let __c0 = a0; let __c1 = cp_93; let __c2 = cp_94; let __c3 = cp_95; let __c4 = cp_96; let __c5 = cp_97; let __c6 = cp_98; (Arc::new(move |_a0: u32| -> Tstrata_types_Result_c4a3b3f7 { k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_l_6(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>) };
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_l_6(mut cp_7: Tstrata_types_RecordId, mut cp_8: Tstrata_types_RecordId, mut cp_20: Tstd_Set_bfa29576, mut cp_23: Tstrata_types_FieldId, mut cp_30: Tstrata_kernel_rules_Lookup, mut cp_31: Tstrata_types_ObjectTypeId, mut cp_73: Arc<dyn Fn(Tstd_Set_bfa29576) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>>, mut a0: u32) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_9: u8 = 0u8;
let mut t_10: u32 = 0u32;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: u32 = 0u32;
let mut t_14: Big = Big::default();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_29: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_32: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_33: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_34: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_36: u8 = 0u8;
let mut t_37: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_45: i64 = 0i64;
let mut t_46: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_63: i64 = 0i64;
let mut t_64: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_72: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_74: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>>);
let mut t_75: Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7> = (Arc::new(|_p0: u32| -> Tstrata_types_Result_c4a3b3f7 { __nm_trap() }) as Arc<dyn Fn(u32) -> Tstrata_types_Result_c4a3b3f7>);
let mut t_76: u32 = 0u32;
let mut v_77: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_86: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_87: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_89: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_90: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_91: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_92: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_9 = k_strata_types_RecordId_eq_5262f089_u(cp_7.clone(), cp_8);
if (t_9) != 0 {
r_92 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
} else {
t_10 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_11 = (((a0) == (t_10)) as u8);
if (t_11) != 0 {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_14 = __nm_bofu(((t_13) as u128));
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the walk is longer than ")), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" hops")));
t_18 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_17);
r_91 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_18)) };
} else {
t_19 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_21 = k_std_set_has_4921f2be_u(t_19, cp_20.clone(), cp_7.clone());
if (t_21) != 0 {
t_22 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_24 = cp_23.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the references through ")), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" form a cycle")));
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_22, t_26);
r_90 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_27)) };
} else {
t_28 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_29 = k_std_set_insert_52a42234_u(t_28, cp_20, cp_7.clone());
t_32 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(cp_30, cp_31, cp_7);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_33 = __f0.clone();
{ let __nm_s = v_33;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_87 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_34 = __f0.clone();
x_35 = k_strata_kernel_state_Record_get_4ef205d7_u(v_34, cp_23.clone());
{ let __nm_s = x_35.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_38 = cp_23.f_0.clone();
t_39 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" holds ")));
t_41 = k_strata_kernel_debug_types_Value_e585e563(x_35);
t_42 = __nm_cat(&*(t_40), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(", not a reference")));
t_44 = k_strata_kernel_intent_DomainError_new_996df661_u(t_37, t_43);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_44)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_45 = __f0.clone();
t_46 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_47 = cp_23.f_0.clone();
t_48 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_47));
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" holds ")));
t_50 = k_strata_kernel_debug_types_Value_e585e563(x_35);
t_51 = __nm_cat(&*(t_49), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(", not a reference")));
t_53 = k_strata_kernel_intent_DomainError_new_996df661_u(t_46, t_52);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_53)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_54 = __f0.clone();
t_55 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_56 = cp_23.f_0.clone();
t_57 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_56));
t_58 = __nm_cat(&*(t_57), &*(Arc::<str>::from(" holds ")));
t_59 = k_strata_kernel_debug_types_Value_e585e563(x_35);
t_60 = __nm_cat(&*(t_58), &*(t_59));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(", not a reference")));
t_62 = k_strata_kernel_intent_DomainError_new_996df661_u(t_55, t_61);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_62)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_63 = __f0.clone();
t_64 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_65 = cp_23.f_0.clone();
t_66 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(" holds ")));
t_68 = k_strata_kernel_debug_types_Value_e585e563(x_35);
t_69 = __nm_cat(&*(t_67), &*(t_68));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from(", not a reference")));
t_71 = k_strata_kernel_intent_DomainError_new_996df661_u(t_64, t_70);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_71)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_72 = __f0.clone();
t_74 = (&*(cp_73))(x_29);
t_75 = (&*(t_74))(v_72);
t_76 = (a0).wrapping_add(1u32);
if ((((t_76) < (a0)) as u8)) != 0 {
__nm_fail("strata.kernel.expr.ancestor_walk", &*(Arc::<str>::from("u32 overflow")));
} else {
}
r_86 = (&*(t_75))(t_76);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_77 = __f0.clone();
t_78 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_79 = cp_23.f_0.clone();
t_80 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_79));
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(" holds ")));
t_82 = k_strata_kernel_debug_types_Value_e585e563(x_35);
t_83 = __nm_cat(&*(t_81), &*(t_82));
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(", not a reference")));
t_85 = k_strata_kernel_intent_DomainError_new_996df661_u(t_78, t_84);
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_85)) };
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
r_89 = r_87;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_88 = __f0.clone();
r_89 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
return r_92;
}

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
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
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
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: i64 = 0i64;
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_39: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_40: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_42: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_45: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_46: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_47: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_48: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_49: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_50: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_53: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_57: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_58: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_60: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_61: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_62: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut v_64: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_68: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut v_73: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_74: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_77: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut v_82: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_83: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_84: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_87: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_88: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_89: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_92: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_93: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_94: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_101: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_102: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_106: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_107: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_115: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_116: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_117: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_118: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_119: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_120: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_124: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_125: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_126: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_127: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_128: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_129: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_130: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_133: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_134: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_135: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_139: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_140: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_141: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_145: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_146: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_147: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_149: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.expr.first_missing");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
{ let __nm_s = v_3;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_6 = a1.f_0.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_6 = a1.f_1.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_6 = a1.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_6;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_62 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_7 = __f0.clone();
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
r_61 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
} else {
x_30 = k_strata_kernel_state_Record_get_4ef205d7_u(v_7.clone(), x_8.clone());
{ let __nm_s = x_30;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_31 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_33 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_34 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_35 = __f0.clone();
x_36 = v_35;
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_38 = a2.f_0.clone();
t_39 = t_38.f_5.clone();
t_40 = t_39.f_1.clone();
t_41 = v_7.f_1.clone();
t_42 = k_std_map_get_72d7be2b_u(t_37, t_40, t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_46 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_43 = __f0.clone();
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_45 = v_43.f_2.clone();
r_46 = k_std_map_get_57f6cd71_u(t_44, t_45, x_8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_46;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_49 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_2.clone();
r_49 = k_strata_kernel_types_FieldType_ref_target_01044950(t_48);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_49;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_58 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_50 = __f0.clone();
t_51 = v_50.f_2.clone();
if (t_51) != 0 {
r_57 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
} else {
t_52 = v_50.f_0.clone();
t_53 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a2, t_52, x_36);
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_54 = __f0.clone();
r_56 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_55 = __f0.clone();
r_56 = v_55.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_59 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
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
_ => {
__nm_trap();
}
}
}
r_149 = r_62;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_63 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C4 => {
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_64 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_65 = __f0.clone();
tcp_a0 = v_65;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_66 = __f0.clone();
t_67 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_68 = t_67;
t_70 = 0u64;
t_71 = (v_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = v_66[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_74 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_69, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_73 = __f0.clone();
r_74 = t_68;
}
_ => {
__nm_trap();
}
}
}
t_68 = r_74;
t_70 = (t_70).wrapping_add(1u64);
}
r_149 = t_68;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_75 = __f0.clone();
t_76 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_77 = t_76;
t_79 = 0u64;
t_80 = (v_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = v_75[__nm_ix(t_79)].clone();
{ let __nm_s = t_77.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_83 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_78, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_82 = __f0.clone();
r_83 = t_77;
}
_ => {
__nm_trap();
}
}
}
t_77 = r_83;
t_79 = (t_79).wrapping_add(1u64);
}
r_149 = t_77;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_87 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_85, a1.clone(), a2.clone());
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_86;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_88 = __f0.clone();
r_89 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_89;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
t_92 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_90, a1.clone(), a2.clone());
{ let __nm_s = t_92;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_91;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_93 = __f0.clone();
r_94 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_94;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_95 = __f0.clone();
tcp_a0 = v_95;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_96 = __f0.clone();
tcp_a0 = v_96;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_97 = __f0.clone();
tcp_a0 = v_97;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
t_100 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_98, a1.clone(), a2.clone());
{ let __nm_s = t_100;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_99;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_101 = __f0.clone();
r_102 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_102;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
t_105 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_103, a1.clone(), a2.clone());
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_104;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_107;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_108 = __f0.clone();
tcp_a0 = v_108;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_109 = __f0.clone();
tcp_a0 = v_109;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_110 = __f0.clone();
tcp_a0 = v_110;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
v_113 = __f2.clone();
v_114 = __f3.clone();
t_115 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_111.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_115;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_116 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_112.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_118 = k_strata_kernel_expr_ancestor_missing_da576869_u(v_111, v_112, v_113, v_114, a1, a2);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_117 = __f0.clone();
r_118 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_120;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
t_124 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_121, a1.clone(), a2.clone());
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_125 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_122, a1.clone(), a2.clone());
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_123;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_126 = __f0.clone();
r_127 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_126)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_127;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_128 = __f0.clone();
r_129 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_128)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_129;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
v_132 = __f2.clone();
t_133 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_131, a1.clone(), a2.clone());
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_132;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_134 = __f0.clone();
r_135 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_135;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_136 = __f0.clone();
v_137 = __f1.clone();
t_138 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_136, a1.clone(), a2.clone());
{ let __nm_s = t_138;
match &*__nm_s.v {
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
v_139 = __f0.clone();
r_140 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_140;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
tcp_a0 = v_142;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
t_145 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_143, a1.clone(), a2.clone());
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_144;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_146 = __f0.clone();
r_147 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_147;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_148 = __f0.clone();
tcp_a0 = v_148;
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
return r_149;
}
}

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
let mut t_0: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut v_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_2: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = a1.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
r_2 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_kernel_expr_first_missing_b7eaeee1_u(a0, a1, v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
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

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_str_trim_f3b21b62(a1.clone());
t_1 = __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("a hold names the capability its approver needs"))) };
} else {
t_4 = k_strata_kernel_capabilities_is_product_fo_509ee255(a1.clone());
t_5 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a1.clone());
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_4) & (t_6));
if (t_7) != 0 {
t_8 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(a1));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(" is neither a platform capability nor declared in the tenant")));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
} else {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_11 = r_10;
}
return r_11;
}

pub fn k_strata_kernel_holds_change_of_433a459d(mut a0: Tstrata_types_Intent) -> Tstd_Option_78041ebc {
let mut v_0: Arc<str> = Arc::<str>::from("");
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
let mut v_16: Arc<str> = Arc::<str>::from("");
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
let mut v_30: Arc<str> = Arc::<str>::from("");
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
let mut v_57: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C1(v_5, v_6)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_7)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
v_11 = __f3.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C2(v_12, v_13)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_14)) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C3(v_17, v_18)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_19)) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
t_22 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C4(v_20, v_21)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_22)) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
t_25 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C5(v_23, v_24)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_25)) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
t_28 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C6(v_26, v_27)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_28)) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
t_32 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C7(v_29, v_30, v_31)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_32)) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_33 = __f0.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_34 = __f0.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
v_48 = __f4.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
v_52 = __f3.clone();
v_53 = __f4.clone();
t_54 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C8(v_49, v_50, v_51, v_52, v_53)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_54)) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
v_57 = __f2.clone();
t_58 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C0(v_55, v_56, v_57)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_58)) };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_59 = __f0.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_60 = __f0.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
v_72 = __f2.clone();
v_73 = __f3.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_l_27(mut a0: Tstrata_types_HeldOperation) -> u8 {
let mut t_28: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_29: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
t_28 = a0.f_10.clone();
t_29 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
return k_strata_types_HoldState_eq_953db6cf_u(t_28, t_29);
}

pub fn k_strata_kernel_holds_file_a8909d19_u_l_64(mut cp_67: u64, mut cp_76: Tstrata_types_Context, mut a0: Tstd_Tuple2_e6fda874) -> u8 {
let mut t_65: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_66: u64 = 0u64;
let mut t_68: u8 = 0u8;
let mut t_69: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_70: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_71: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_74: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_75: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_77: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_78: i64 = 0i64;
let mut t_79: Big = Big::default();
let mut t_80: i64 = 0i64;
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: i64 = 0i64;
let mut t_84: Big = Big::default();
let mut r_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
t_65 = a0.f_0.clone();
t_66 = k_strata_kernel_holds_number_of_8700ed1c(t_65);
t_68 = (((t_66) == (cp_67)) as u8);
t_69 = a0.f_1.clone();
t_70 = t_69.f_10.clone();
t_71 = Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
t_72 = k_strata_types_HoldState_eq_953db6cf_u(t_70, t_71);
t_73 = a0.f_1.clone();
t_74 = t_73.f_12.clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_85 = 1u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_75 = __f0.clone();
t_77 = cp_76.f_3.clone();
t_78 = t_77.f_0.clone();
t_79 = __nm_bofs(((t_78) as i128));
t_80 = v_75.f_0.clone();
t_81 = __nm_bofs(((t_80) as i128));
t_82 = __nm_bsub(t_79, t_81);
t_83 = k_strata_kernel_holds_DECIDED_RETENTION_MS_51b496bd(0u8);
t_84 = __nm_bofs(((t_83) as i128));
r_85 = __nm_blt(t_82, t_84);
}
_ => {
__nm_trap();
}
}
}
t_86 = ((t_72) | (r_85));
return ((t_68) | (t_86));
}

pub fn k_strata_kernel_holds_input_hash_829adf54_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_HeldChange) -> Tstrata_types_Result_e830d00b {
let mut t_0: Tstrata_types_Result_97c8c0c9 = Tstrata_types_Result_97c8c0c9::__nm_zero();
let mut v_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_11: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
t_0 = k_strata_kernel_holds_witness_52016e7b_u(a0, a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_97c8c0c9::C0(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = k_strata_kernel_json_types_HeldChange_dcea72e7(a1);
t_6 = k_std_map_insert_a965dc39_u(t_3, t_4, Arc::<str>::from("change"), t_5);
t_7 = k_std_map_insert_a965dc39_u(t_2, t_6, Arc::<str>::from("read"), v_1);
t_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_7)) };
t_9 = k_strata_kernel_canon_hash_of_d98d0076(t_8);
r_11 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_9)) };
}
__nm_Tstrata_types_Result_97c8c0c9::C1(__f0) => {
v_10 = __f0.clone();
r_11 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8(mut a0: Tstrata_types_HeldChange) -> Arc<str> {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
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
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_18: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_19: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_20: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_21: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_22: u64 = 0u64;
let mut r_23: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
r_23 = Arc::<str>::from("invoke-operation");
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_23 = Arc::<str>::from("assign-role");
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_23 = Arc::<str>::from("revoke-role");
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_23 = Arc::<str>::from("assign-team-role");
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_23 = Arc::<str>::from("revoke-team-role");
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_23 = Arc::<str>::from("add-team-member");
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_23 = Arc::<str>::from("remove-team-member");
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
r_23 = Arc::<str>::from("create-invitation");
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
v_21 = __f3.clone();
v_22 = __f4.clone();
r_23 = Arc::<str>::from("write-setting");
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
let mut v_3: Arc<str> = Arc::<str>::from("");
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
let mut v_17: Arc<str> = Arc::<str>::from("");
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
let mut v_31: Arc<str> = Arc::<str>::from("");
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
let mut v_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_49: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_50: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_51: u64 = 0u64;
let mut r_52: u8 = 0u8;
let mut r_53: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
r_24 = k_strata_types_TenantOperationId_eq_14ff8681_u(v_0, v_1);
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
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
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_holds_roles_touched_2f2b29be_u(a1, a2);
r_53 = k_std_set_has_4580e789_u(t_26, t_27, v_25);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_28 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
v_50 = __f3.clone();
v_51 = __f4.clone();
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
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut r_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut r_17: Arc<str> = Arc::<str>::from("");
let mut x_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_23: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_24: u8 = 0u8;
let mut x_25: u8 = 0u8;
let mut t_26: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u32 = 0u32;
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut x_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut r_42: u64 = 0u64;
let mut t_43: Big = Big::default();
let mut r_44: u64 = 0u64;
x_0 = a0.f_0.clone();
t_1 = k_std_str_starts_with_27c40306_u(x_0.clone(), Arc::<str>::from("h-"));
if (t_1) != 0 {
t_2 = Big::S(2i64);
t_3 = __nm_bofu(((__nm_sblen(&*(x_0.clone()))) as u128));
t_4 = Big::S(2i64);
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*(x_0.clone()))) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*(x_0.clone()), ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_0.clone()), t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_8 = __nm_sslice(&*(x_0), ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
} else {
r_8 = Arc::<str>::from("");
}
x_9 = r_8;
t_10 = k_std_str_starts_with_27c40306_u(x_9.clone(), Arc::<str>::from("+"));
if (t_10) != 0 {
t_11 = Big::S(1i64);
t_12 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
t_13 = Big::S(1i64);
t_14 = __nm_bsub(t_12, t_13);
t_15 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_11.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_11.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_16 = (((__nm_btos(t_11.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_11.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_17 = __nm_sslice(&*(x_9), ((__nm_btos(t_11)) as u64), ((__nm_btos(t_14)) as u64));
} else {
r_17 = x_9;
}
x_18 = r_17;
t_19 = Big::S(0i64);
t_20 = k_std_str_char_len_96e96389(x_18.clone());
t_21 = __nm_blt(t_19, t_20);
if (t_21) != 0 {
t_23 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_holds_number_of_8700ed1c_l_22(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_24 = k_std_str_all_chars_2cab6ee1_u(x_18.clone(), t_23);
} else {
r_24 = 0u8;
}
x_25 = r_24;
t_26 = k_std_str_chars_34ebed42(x_18);
t_27 = Big::S(0i64);
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.holds.number_of");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
t_33 = Big::S(10i64);
t_34 = __nm_bmul(t_28, t_33);
t_35 = k_std_char_code_b1b749bb(t_29);
t_36 = Big::S(48i64);
t_37 = __nm_bsub(t_35, t_36);
t_28 = __nm_badd(t_34, t_37);
t_30 = (t_30).wrapping_add(1u64);
}
x_38 = t_28;
if (x_25) != 0 {
t_39 = __nm_blit("18446744073709551615");
t_40 = __nm_ble(x_38.clone(), t_39);
if (t_40) != 0 {
if (((__nm_blt(x_38.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_38.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_42 = ((__nm_btos(x_38)) as u64);
} else {
t_41 = Big::S(0i64);
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_41.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_42 = ((__nm_btos(t_41)) as u64);
}
r_44 = r_42;
} else {
t_43 = Big::S(0i64);
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_43.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_44 = ((__nm_btos(t_43)) as u64);
}
return r_44;
}

pub fn k_strata_kernel_holds_number_of_8700ed1c_l_22(mut a0: u32) -> u8 {
return k_std_char_is_ascii_digit_17c11b4a(a0);
}

pub fn k_strata_kernel_holds_params_of_785dfc91(mut a0: Tstrata_types_HeldChange) -> Tstd_Map_7ba94ddd {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_21: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_27: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_29: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_37: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_40: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_42: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_43: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_44: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_50: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_54: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_55: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_56: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_57: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_58: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_60: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_63: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_66: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_67: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_68: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_69: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_70: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_71: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_72: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_73: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_76: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_79: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_80: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_81: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_84: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_86: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_90: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_91: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_92: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_93: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_94: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_95: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_96: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_97: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_98: u64 = 0u64;
let mut t_99: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_100: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_101: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_102: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_103: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_106: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut r_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_109: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_110: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_113: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_114: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_115: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_116: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
r_116 = v_1;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_a5915e25();
t_9 = v_3.f_0.clone();
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_9)) };
t_11 = k_std_map_insert_6f72ce72_u(t_7, t_8, Arc::<str>::from("principal"), t_10);
t_12 = v_4.f_0.clone();
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_12)) };
t_14 = k_std_map_insert_6f72ce72_u(t_6, t_11, Arc::<str>::from("role"), t_13);
t_15 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("assign"))) };
r_116 = k_std_map_insert_6f72ce72_u(t_5, t_14, Arc::<str>::from("action"), t_15);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_21 = k_std_map_empty_a5915e25();
t_22 = v_16.f_0.clone();
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_22)) };
t_24 = k_std_map_insert_6f72ce72_u(t_20, t_21, Arc::<str>::from("principal"), t_23);
t_25 = v_17.f_0.clone();
t_26 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_25)) };
t_27 = k_std_map_insert_6f72ce72_u(t_19, t_24, Arc::<str>::from("role"), t_26);
t_28 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("revoke"))) };
r_116 = k_std_map_insert_6f72ce72_u(t_18, t_27, Arc::<str>::from("action"), t_28);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_std_map_empty_a5915e25();
t_35 = v_29.f_0.clone();
t_36 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_35)) };
t_37 = k_std_map_insert_6f72ce72_u(t_33, t_34, Arc::<str>::from("team"), t_36);
t_38 = v_30.f_0.clone();
t_39 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_38)) };
t_40 = k_std_map_insert_6f72ce72_u(t_32, t_37, Arc::<str>::from("role"), t_39);
t_41 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("assign"))) };
r_116 = k_std_map_insert_6f72ce72_u(t_31, t_40, Arc::<str>::from("action"), t_41);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
t_44 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_47 = k_std_map_empty_a5915e25();
t_48 = v_42.f_0.clone();
t_49 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_48)) };
t_50 = k_std_map_insert_6f72ce72_u(t_46, t_47, Arc::<str>::from("team"), t_49);
t_51 = v_43.f_0.clone();
t_52 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_51)) };
t_53 = k_std_map_insert_6f72ce72_u(t_45, t_50, Arc::<str>::from("role"), t_52);
t_54 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("revoke"))) };
r_116 = k_std_map_insert_6f72ce72_u(t_44, t_53, Arc::<str>::from("action"), t_54);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_58 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_59 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_60 = k_std_map_empty_a5915e25();
t_61 = v_55.f_0.clone();
t_62 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_61)) };
t_63 = k_std_map_insert_6f72ce72_u(t_59, t_60, Arc::<str>::from("team"), t_62);
t_64 = v_56.f_0.clone();
t_65 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_64)) };
t_66 = k_std_map_insert_6f72ce72_u(t_58, t_63, Arc::<str>::from("principal"), t_65);
t_67 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("add"))) };
r_116 = k_std_map_insert_6f72ce72_u(t_57, t_66, Arc::<str>::from("action"), t_67);
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_71 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_72 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_73 = k_std_map_empty_a5915e25();
t_74 = v_68.f_0.clone();
t_75 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_74)) };
t_76 = k_std_map_insert_6f72ce72_u(t_72, t_73, Arc::<str>::from("team"), t_75);
t_77 = v_69.f_0.clone();
t_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_77)) };
t_79 = k_std_map_insert_6f72ce72_u(t_71, t_76, Arc::<str>::from("principal"), t_78);
t_80 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("remove"))) };
r_116 = k_std_map_insert_6f72ce72_u(t_70, t_79, Arc::<str>::from("action"), t_80);
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
v_83 = __f2.clone();
t_84 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_86 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_87 = k_std_map_empty_a5915e25();
t_88 = v_81.f_0.clone();
t_89 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_88)) };
t_90 = k_std_map_insert_6f72ce72_u(t_86, t_87, Arc::<str>::from("invitation"), t_89);
t_91 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_82)) };
t_92 = k_std_map_insert_6f72ce72_u(t_85, t_90, Arc::<str>::from("address"), t_91);
t_93 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("invite"))) };
r_116 = k_std_map_insert_6f72ce72_u(t_84, t_92, Arc::<str>::from("action"), t_93);
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
v_97 = __f3.clone();
v_98 = __f4.clone();
t_99 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_100 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_101 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_102 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_103 = k_std_map_empty_a5915e25();
t_104 = v_94.f_0.clone();
t_105 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_104)) };
t_106 = k_std_map_insert_6f72ce72_u(t_102, t_103, Arc::<str>::from("setting"), t_105);
{ let __nm_s = v_95;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_107 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_107 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_107 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_107 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_108 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_107)) };
t_109 = k_std_map_insert_6f72ce72_u(t_101, t_106, Arc::<str>::from("level"), t_108);
{ let __nm_s = v_96;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_112 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_110 = __f0.clone();
t_111 = v_110.f_0.clone();
r_112 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_111)) };
}
_ => {
__nm_trap();
}
}
}
t_113 = k_std_map_insert_6f72ce72_u(t_100, t_109, Arc::<str>::from("team"), r_112);
{ let __nm_s = v_97;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_115 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_114 = __f0.clone();
r_115 = v_114;
}
_ => {
__nm_trap();
}
}
}
r_116 = k_std_map_insert_6f72ce72_u(t_99, t_113, Arc::<str>::from("value"), r_115);
}
_ => {
__nm_trap();
}
}
}
return r_116;
}

pub fn k_strata_kernel_holds_refuse_fb6a6ea4_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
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
let mut v_2: Arc<str> = Arc::<str>::from("");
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
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_34: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_35: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_36: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_37: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_38: u64 = 0u64;
let mut r_39: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
r_39 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_39 = k_std_set_singleton_da42c43d(v_4);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_39 = k_std_set_singleton_da42c43d(v_6);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_39 = k_std_set_singleton_da42c43d(v_8);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_39 = k_std_set_singleton_da42c43d(v_10);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
x_13 = a0.f_5.clone();
x_14 = x_13.f_4.clone();
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_17 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_15 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
r_20 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_19 = __f0.clone();
r_20 = v_19.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_39 = r_20;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
x_23 = a0.f_5.clone();
x_24 = x_23.f_4.clone();
{ let __nm_s = x_24;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_27 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_25 = __f0.clone();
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
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
r_30 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_29 = __f0.clone();
r_30 = v_29.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_39 = r_30;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
r_39 = v_33;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
v_38 = __f4.clone();
r_39 = k_std_set_empty_1c7e9b02();
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

pub fn k_strata_kernel_holds_rule_holding_1b376d7c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_HeldChange) -> Tstd_Option_e1c79640 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_2: u8 = 0u8;
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_5: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_HoldRule>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut t_8: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut t_9: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_17: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_20: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_21: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_22: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_23: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_24: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_25: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_26: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_27: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_29: u8 = 0u8;
let mut v_30: i64 = 0i64;
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: i64 = 0i64;
let mut v_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_34: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_35: u8 = 0u8;
let mut v_36: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut r_40: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_41: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_42: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut r_43: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut r_44: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_2 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_2 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
r_2 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_2) != 0 {
r_44 = Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C0) };
} else {
t_3 = a0.f_5.clone();
t_4 = t_3.f_22.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_43 = Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C0) };
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_5 = __f0.clone();
t_6 = k_std_map_values_94d30da9(v_5);
t_7 = Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.holds.rule_holding");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e1c79640::C0 => {
t_13 = t_9.f_2.clone();
t_14 = k_strata_kernel_holds_names_7e981c9f_u(t_13, a0.clone(), a2.clone());
t_15 = t_9.f_3.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_38 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_16 = __f0.clone();
t_17 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_18 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_19 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_20 = k_strata_kernel_holds_params_of_785dfc91(a2.clone());
t_21 = a1.f_3.clone();
t_22 = a1.f_1.clone();
t_23 = a1.f_1.clone();
t_24 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), t_23);
t_25 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
t_26 = Tstrata_kernel_expr_Env { f_0: t_17, f_1: t_18, f_2: t_19, f_3: t_20, f_4: t_21, f_5: t_22, f_6: t_24, f_7: t_25 };
t_27 = k_strata_kernel_expr_eval_1a19cd7b_u(v_16, t_26);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_28 = __f0.clone();
{ let __nm_s = v_28;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_35 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_29 = __f0.clone();
r_35 = ((v_29) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_30 = __f0.clone();
r_35 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_31 = __f0.clone();
r_35 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_32 = __f0.clone();
r_35 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_33 = __f0.clone();
r_35 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_34 = __f0.clone();
r_35 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_36 = __f0.clone();
r_37 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_38 = ((r_37) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
t_39 = ((t_14) & (r_38));
if (t_39) != 0 {
r_40 = Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C1(t_9)) };
} else {
r_40 = Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C0) };
}
r_42 = r_40;
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_41 = __f0.clone();
r_42 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_42;
t_10 = (t_10).wrapping_add(1u64);
}
r_43 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
return r_44;
}

pub fn k_strata_kernel_holds_schema_transition_47fcf75e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_Check>>, mut a3: Tstrata_types_Output) -> Tstrata_types_TransitionResult {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_2: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_3: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_6: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_9: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
t_0 = a0.f_0.clone();
t_1 = a0.f_2.clone();
t_2 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_1)) };
t_3 = a0.f_2.clone();
t_4 = t_3.f_0.clone();
t_5 = (t_4).wrapping_add(1u64);
if ((((t_5) < (t_4)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.schema_transition", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_6 = Tstrata_types_StateRevision { f_0: t_5 };
t_7 = a0.f_3.clone();
t_8 = a0.f_4.clone();
t_9 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_10 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(a1)) };
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.holds.schema_transition", &mut __t, __v); __t };
t_12 = Tstrata_types_StateDelta { f_0: t_0, f_1: t_2, f_2: t_6, f_3: t_7, f_4: t_8, f_5: t_11 };
t_13 = Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
t_14 = Arc::new(Vec::<Tstrata_types_Effect>::new());
return Tstrata_types_TransitionResult { f_0: t_12, f_1: t_13, f_2: t_14, f_3: a2, f_4: a3 };
}

pub fn k_strata_kernel_holds_witness_52016e7b_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_HeldChange) -> Tstrata_types_Result_97c8c0c9 {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_6: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_8: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_9: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_10: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_11: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_12: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_13: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_17: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_20: u8 = 0u8;
let mut t_21: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_22: i64 = 0i64;
let mut t_23: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_26: i64 = 0i64;
let mut t_27: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_31: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_33: u64 = 0u64;
let mut r_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_36: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_38: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_39: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut r_40: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut r_41: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut r_42: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut v_43: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_44: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>);
let mut t_48: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_49: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_50: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_51: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_53: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_54: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_55: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_56: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_59: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_97c8c0c9 = Tstrata_types_Result_97c8c0c9::__nm_zero();
let mut v_62: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_63: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_64: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_67: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>);
let mut t_68: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_69: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_70: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_71: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut t_72: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_73: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_74: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_75: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_76: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_77: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_78: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_80: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>);
let mut t_81: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_82: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_83: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_84: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_86: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_87: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_88: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_89: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_90: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_93: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_94: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_95: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_96: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_97: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_98: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_102: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_103: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_104: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_105: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_107: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_108: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_109: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_110: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_112: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_115: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_116: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_117: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_118: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_119: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_120: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_121: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_122: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_123: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_124: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_126: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_129: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_130: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_131: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_132: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_133: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_134: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_135: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_136: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_137: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_138: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_139: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_140: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_141: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_142: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_143: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_144: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_145: Arc<str> = Arc::<str>::from("");
let mut v_146: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_147: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_148: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_149: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_150: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_151: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut v_152: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_153: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut r_154: u8 = 0u8;
let mut t_155: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_156: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_157: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_158: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_159: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_160: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_161: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_162: u64 = 0u64;
let mut t_163: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_164: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_165: Tstrata_types_Result_97c8c0c9 = Tstrata_types_Result_97c8c0c9::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
t_3 = a0.f_0.clone();
t_4 = t_3.f_5.clone();
t_5 = t_4.f_12.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_8 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_8 = k_std_map_get_086d788b_u(t_7, v_6, v_0.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_8;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
t_9 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_42 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_9)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_4.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
t_12 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_41 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_12)) };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_13 = __f0.clone();
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = v_13.f_1.clone();
t_16 = k_std_map_get_ede6dc89_u(t_14, v_1, t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_17 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_40 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_17)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = v_18;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_19 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_39 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_19)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_20 = __f0.clone();
t_21 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_39 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_21)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_22 = __f0.clone();
t_23 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_39 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_23)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_24 = __f0.clone();
t_25 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_39 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_25)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_26 = __f0.clone();
t_27 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_39 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_27)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_28 = __f0.clone();
t_29 = v_13.f_0.clone();
t_30 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), t_29, v_28);
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_31 = __f0.clone();
{ let __nm_s = v_31;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_34 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_2.clone();
r_34 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_33)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(r_34)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_35 = __f0.clone();
r_36 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_36;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_37 = __f0.clone();
t_38 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
r_39 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_38)) };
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
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_42;
match &*__nm_s.v {
__nm_Tstrata_types_Result_10f6ef81::C0(__f0) => {
v_43 = __f0.clone();
t_44 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = k_std_map_empty_0cbb3f3c();
t_47 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_98c2ba6f(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>) };
t_48 = a0.f_0.clone();
t_49 = t_48.f_5.clone();
t_50 = t_49.f_12.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_53 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_53 = k_std_map_get_086d788b_u(t_52, v_51, v_0);
}
_ => {
__nm_trap();
}
}
}
t_54 = k_strata_kernel_json_option_6232c0f8_u(t_47, r_53);
t_55 = k_std_map_insert_a965dc39_u(t_45, t_46, Arc::<str>::from("operation"), t_54);
t_56 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_57 = k_strata_kernel_json_option_9f9e26de_u(t_56, v_43);
t_58 = k_std_map_insert_a965dc39_u(t_44, t_55, Arc::<str>::from("subject"), t_57);
t_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_58)) };
r_61 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_59)) };
}
__nm_Tstrata_types_Result_10f6ef81::C1(__f0) => {
v_60 = __f0.clone();
r_61 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_61;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
t_64 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_65 = k_std_map_empty_0cbb3f3c();
t_66 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_67 = k_strata_kernel_json_set_31bb4736(t_66);
t_68 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_69 = a0.f_0.clone();
t_70 = t_69.f_6.clone();
t_71 = k_std_map_get_30473c54_u(t_68, t_70, v_62);
t_72 = k_strata_kernel_json_option_0da92973_u(t_67, t_71);
t_73 = k_std_map_insert_a965dc39_u(t_64, t_65, Arc::<str>::from("roles"), t_72);
t_74 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_73)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_74)) };
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
t_77 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_78 = k_std_map_empty_0cbb3f3c();
t_79 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_80 = k_strata_kernel_json_set_31bb4736(t_79);
t_81 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_82 = a0.f_0.clone();
t_83 = t_82.f_6.clone();
t_84 = k_std_map_get_30473c54_u(t_81, t_83, v_75);
t_85 = k_strata_kernel_json_option_0da92973_u(t_80, t_84);
t_86 = k_std_map_insert_a965dc39_u(t_77, t_78, Arc::<str>::from("roles"), t_85);
t_87 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_86)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_87)) };
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
t_90 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_91 = k_std_map_empty_0cbb3f3c();
t_92 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_93 = a0.f_0.clone();
t_94 = t_93.f_5.clone();
t_95 = t_94.f_4.clone();
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_98 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_96 = __f0.clone();
t_97 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_98 = k_std_map_get_16f7a146_u(t_97, v_96, v_88);
}
_ => {
__nm_trap();
}
}
}
t_99 = k_strata_kernel_json_option_b6d06282_u(t_92, r_98);
t_100 = k_std_map_insert_a965dc39_u(t_90, t_91, Arc::<str>::from("team"), t_99);
t_101 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_100)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_101)) };
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_102 = __f0.clone();
v_103 = __f1.clone();
t_104 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_105 = k_std_map_empty_0cbb3f3c();
t_106 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_107 = a0.f_0.clone();
t_108 = t_107.f_5.clone();
t_109 = t_108.f_4.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_112 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_110 = __f0.clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_112 = k_std_map_get_16f7a146_u(t_111, v_110, v_102);
}
_ => {
__nm_trap();
}
}
}
t_113 = k_strata_kernel_json_option_b6d06282_u(t_106, r_112);
t_114 = k_std_map_insert_a965dc39_u(t_104, t_105, Arc::<str>::from("team"), t_113);
t_115 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_115)) };
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
t_118 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_119 = k_std_map_empty_0cbb3f3c();
t_120 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_121 = a0.f_0.clone();
t_122 = t_121.f_5.clone();
t_123 = t_122.f_4.clone();
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_126 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_124 = __f0.clone();
t_125 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_126 = k_std_map_get_16f7a146_u(t_125, v_124, v_116);
}
_ => {
__nm_trap();
}
}
}
t_127 = k_strata_kernel_json_option_b6d06282_u(t_120, r_126);
t_128 = k_std_map_insert_a965dc39_u(t_118, t_119, Arc::<str>::from("team"), t_127);
t_129 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_128)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_129)) };
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
t_132 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_133 = k_std_map_empty_0cbb3f3c();
t_134 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_135 = a0.f_0.clone();
t_136 = t_135.f_5.clone();
t_137 = t_136.f_4.clone();
{ let __nm_s = t_137;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_140 = Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_138 = __f0.clone();
t_139 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_140 = k_std_map_get_16f7a146_u(t_139, v_138, v_130);
}
_ => {
__nm_trap();
}
}
}
t_141 = k_strata_kernel_json_option_b6d06282_u(t_134, r_140);
t_142 = k_std_map_insert_a965dc39_u(t_132, t_133, Arc::<str>::from("team"), t_141);
t_143 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_142)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_143)) };
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
v_146 = __f2.clone();
t_147 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_148 = k_std_map_empty_0cbb3f3c();
t_149 = a0.f_0.clone();
t_150 = t_149.f_5.clone();
t_151 = t_150.f_5.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_154 = 0u8;
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_152 = __f0.clone();
t_153 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
r_154 = k_std_map_has_bcf68d4e_u(t_153, v_152, v_144);
}
_ => {
__nm_trap();
}
}
}
t_155 = k_strata_kernel_json_bool_34b91b0e(r_154);
t_156 = k_std_map_insert_a965dc39_u(t_147, t_148, Arc::<str>::from("taken"), t_155);
t_157 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_156)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_157)) };
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_158 = __f0.clone();
v_159 = __f1.clone();
v_160 = __f2.clone();
v_161 = __f3.clone();
v_162 = __f4.clone();
t_163 = k_std_map_empty_0cbb3f3c();
t_164 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_163)) };
r_165 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_164)) };
}
_ => {
__nm_trap();
}
}
}
return r_165;
}

pub fn k_strata_kernel_json_key_6b191010(mut a0: Tstrata_types_Json) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
let mut v_1: u8 = 0u8;
let mut r_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut r_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_8: Arc<str> = Arc::<str>::from("");
let mut r_9: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_0;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_1 = __f0.clone();
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_2;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_3 = __f0.clone();
r_9 = v_3;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_4 = __f0.clone();
r_9 = v_4;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_5 = __f0.clone();
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_6;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_7 = __f0.clone();
__nm_fail("strata.kernel.json.key", &*(Arc::<str>::from("key must be a string")));
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_json_map_089c358e_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a2: Tstd_Map_7ba94ddd) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_a322c2ae(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_4ec21cea_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a2: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_entries_72a575c4(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = t_3.f_0.clone();
t_9 = (&*(a0.clone()))(t_8);
t_10 = k_strata_kernel_json_key_6b191010(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(a1.clone()))(t_11);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_10, t_12);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28(mut a0: Tstrata_types_AgentPolicy) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AgentPolicy::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("direct"))) };
}
__nm_Tstrata_types_AgentPolicy::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("preview"))) };
}
__nm_Tstrata_types_AgentPolicy::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("approval"))) };
}
__nm_Tstrata_types_AgentPolicy::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("deny"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b(mut a0: Tstrata_types_BranchTest) -> Tstrata_types_Json {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("binding"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Found"), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_Expr_91450e05(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("expr"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("Condition"), t_16);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_11: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_32: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_45: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_50: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_51: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_52: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_53: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_54: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_55: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_58: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_71: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_75: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_76: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_77: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_78: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_79: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_82: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_83: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_84: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_85: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_86: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_88: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_89: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_90: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_92: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_93: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_95: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_96: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_97: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_100: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_101: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_102: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_103: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_104: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_105: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_106: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_107: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_108: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_109: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_110: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_112: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_115: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_116: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_117: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_118: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_119: u64 = 0u64;
let mut t_120: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_122: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_123: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_124: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_125: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_126: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_129: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_130: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>);
let mut t_131: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_132: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_133: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_134: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_135: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_137: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_138: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_139: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_140: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_141: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_142: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
x_5 = k_std_map_empty_0cbb3f3c();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_6, x_5, Arc::<str>::from("operation"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_map_089c358e_u(t_10, t_11, v_1);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("inputs"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_str_a5e0b490(v_2);
x_16 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("idempotency_key"), t_15);
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_3, t_4, Arc::<str>::from("InvokeOperation"), t_17);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_18)) };
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
x_23 = k_std_map_empty_0cbb3f3c();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_19);
x_26 = k_std_map_insert_a965dc39_u(t_24, x_23, Arc::<str>::from("principal"), t_25);
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_RoleId_1a2b3752(v_20);
x_29 = k_std_map_insert_a965dc39_u(t_27, x_26, Arc::<str>::from("role"), t_28);
t_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
t_31 = k_std_map_insert_a965dc39_u(t_21, t_22, Arc::<str>::from("AssignRole"), t_30);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_31)) };
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = k_std_map_empty_0cbb3f3c();
x_36 = k_std_map_empty_0cbb3f3c();
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_32);
x_39 = k_std_map_insert_a965dc39_u(t_37, x_36, Arc::<str>::from("principal"), t_38);
t_40 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_41 = k_strata_kernel_json_types_RoleId_1a2b3752(v_33);
x_42 = k_std_map_insert_a965dc39_u(t_40, x_39, Arc::<str>::from("role"), t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_42)) };
t_44 = k_std_map_insert_a965dc39_u(t_34, t_35, Arc::<str>::from("RevokeRole"), t_43);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_48 = k_std_map_empty_0cbb3f3c();
x_49 = k_std_map_empty_0cbb3f3c();
t_50 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_51 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_45);
x_52 = k_std_map_insert_a965dc39_u(t_50, x_49, Arc::<str>::from("team"), t_51);
t_53 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_54 = k_strata_kernel_json_types_RoleId_1a2b3752(v_46);
x_55 = k_std_map_insert_a965dc39_u(t_53, x_52, Arc::<str>::from("role"), t_54);
t_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_55)) };
t_57 = k_std_map_insert_a965dc39_u(t_47, t_48, Arc::<str>::from("AssignTeamRole"), t_56);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_57)) };
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = k_std_map_empty_0cbb3f3c();
x_62 = k_std_map_empty_0cbb3f3c();
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_58);
x_65 = k_std_map_insert_a965dc39_u(t_63, x_62, Arc::<str>::from("team"), t_64);
t_66 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_json_types_RoleId_1a2b3752(v_59);
x_68 = k_std_map_insert_a965dc39_u(t_66, x_65, Arc::<str>::from("role"), t_67);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_68)) };
t_70 = k_std_map_insert_a965dc39_u(t_60, t_61, Arc::<str>::from("RevokeTeamRole"), t_69);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
t_73 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
x_75 = k_std_map_empty_0cbb3f3c();
t_76 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_77 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_71);
x_78 = k_std_map_insert_a965dc39_u(t_76, x_75, Arc::<str>::from("team"), t_77);
t_79 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_72);
x_81 = k_std_map_insert_a965dc39_u(t_79, x_78, Arc::<str>::from("principal"), t_80);
t_82 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_81)) };
t_83 = k_std_map_insert_a965dc39_u(t_73, t_74, Arc::<str>::from("AddTeamMember"), t_82);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_83)) };
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
t_86 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_87 = k_std_map_empty_0cbb3f3c();
x_88 = k_std_map_empty_0cbb3f3c();
t_89 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_90 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_84);
x_91 = k_std_map_insert_a965dc39_u(t_89, x_88, Arc::<str>::from("team"), t_90);
t_92 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_93 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_85);
x_94 = k_std_map_insert_a965dc39_u(t_92, x_91, Arc::<str>::from("principal"), t_93);
t_95 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_94)) };
t_96 = k_std_map_insert_a965dc39_u(t_86, t_87, Arc::<str>::from("RemoveTeamMember"), t_95);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_96)) };
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
t_100 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_101 = k_std_map_empty_0cbb3f3c();
x_102 = k_std_map_empty_0cbb3f3c();
t_103 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_104 = k_strata_kernel_json_types_InvitationId_50323595(v_97);
x_105 = k_std_map_insert_a965dc39_u(t_103, x_102, Arc::<str>::from("invitation"), t_104);
t_106 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_107 = k_strata_kernel_json_str_a5e0b490(v_98);
x_108 = k_std_map_insert_a965dc39_u(t_106, x_105, Arc::<str>::from("address"), t_107);
t_109 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_110 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_111 = k_strata_kernel_json_set_31bb4736_u(t_110, v_99);
x_112 = k_std_map_insert_a965dc39_u(t_109, x_108, Arc::<str>::from("roles"), t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_100, t_101, Arc::<str>::from("CreateInvitation"), t_113);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
v_118 = __f3.clone();
v_119 = __f4.clone();
t_120 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_121 = k_std_map_empty_0cbb3f3c();
x_122 = k_std_map_empty_0cbb3f3c();
t_123 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_124 = k_strata_kernel_json_types_SettingId_1233f38a(v_115);
x_125 = k_std_map_insert_a965dc39_u(t_123, x_122, Arc::<str>::from("setting"), t_124);
t_126 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_types_SettingLevel_3fd15606(v_116);
x_128 = k_std_map_insert_a965dc39_u(t_126, x_125, Arc::<str>::from("level"), t_127);
t_129 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_130 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamId_a4d4d83e(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>) };
t_131 = k_strata_kernel_json_option_1b2c3a45_u(t_130, v_117);
x_132 = k_std_map_insert_a965dc39_u(t_129, x_128, Arc::<str>::from("team"), t_131);
t_133 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_134 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_135 = k_strata_kernel_json_option_8fb20fcc_u(t_134, v_118);
x_136 = k_std_map_insert_a965dc39_u(t_133, x_132, Arc::<str>::from("value"), t_135);
t_137 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_138 = k_strata_kernel_json_u64_08c95e84(v_119);
x_139 = k_std_map_insert_a965dc39_u(t_137, x_136, Arc::<str>::from("expected_revision"), t_138);
t_140 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_139)) };
t_141 = k_std_map_insert_a965dc39_u(t_120, t_121, Arc::<str>::from("WriteSetting"), t_140);
r_142 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_141)) };
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_json_types_InvitationId_50323595(mut a0: Tstrata_types_InvitationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6(mut a0: Tstrata_types_OperationSettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("person"))) };
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("tenant"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_SettingId_1233f38a(mut a0: Tstrata_types_SettingId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606(mut a0: Tstrata_types_SettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("platform"))) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("tenant"))) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("team"))) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("person"))) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8(mut a0: Tstrata_types_TeamDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>);
let mut t_11: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TeamId_a4d4d83e(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_set_ee4419bf_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("members"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_set_31bb4736_u(t_15, t_16);
x_18 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("roles"), t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_TeamId_a4d4d83e(mut a0: Tstrata_types_TeamId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc(mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("name"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_FieldType_82f7fbc6(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("ty"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_bool_34b91b0e(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("required"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_str_a5e0b490(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("label"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6(mut a0: Tstrata_types_TenantOperationStep) -> Tstrata_types_Json {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_14: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_37: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_42: Arc<str> = Arc::<str>::from("");
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut v_60: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_62: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_69: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_72: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_73: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_74: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_75: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_77: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_78: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_79: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_82: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_86: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_88: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_89: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_90: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_92: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_99: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_102: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_103: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_104: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_105: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_107: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_108: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_109: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_110: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_112: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_114: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_115: Arc<str> = Arc::<str>::from("");
let mut v_116: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut v_118: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_119: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_121: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_122: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_124: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_125: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_126: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>);
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_129: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_130: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_131: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_132: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_133: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_134: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_135: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_136: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_137: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Arc<str> = Arc::<str>::from("");
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_143: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_144: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_145: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_146: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_147: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_148: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_149: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_150: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_151: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_152: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_153: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_154: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_155: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_156: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_157: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_158: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut v_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_164: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_165: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_166: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_167: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_168: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_169: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_170: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_171: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_172: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_173: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_176: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_177: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_178: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_179: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut v_181: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_182: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_183: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_184: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_185: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_186: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_187: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_188: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_189: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_190: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_191: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_192: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_193: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_194: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_195: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_196: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_197: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_198: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_199: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_200: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_201: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_202: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_203: Arc<str> = Arc::<str>::from("");
let mut v_204: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_205: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_206: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_207: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_208: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_209: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_210: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_211: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_212: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_213: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_214: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_215: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_216: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_217: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_218: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_219: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_220: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_221: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_222: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_223: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_224: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
x_5 = k_std_map_empty_0cbb3f3c();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_json_str_a5e0b490(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_6, x_5, Arc::<str>::from("id"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_1);
x_11 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("object"), t_10);
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_map_4ec21cea_u(t_13, t_14, v_2);
x_16 = k_std_map_insert_a965dc39_u(t_12, x_11, Arc::<str>::from("fields"), t_15);
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_3, t_4, Arc::<str>::from("CreateRecord"), t_17);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_18)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = k_std_map_empty_0cbb3f3c();
x_25 = k_std_map_empty_0cbb3f3c();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_str_a5e0b490(v_19);
x_28 = k_std_map_insert_a965dc39_u(t_26, x_25, Arc::<str>::from("id"), t_27);
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_20);
x_31 = k_std_map_insert_a965dc39_u(t_29, x_28, Arc::<str>::from("object"), t_30);
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_json_types_Expr_91450e05(v_21);
x_34 = k_std_map_insert_a965dc39_u(t_32, x_31, Arc::<str>::from("record"), t_33);
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_38 = k_strata_kernel_json_map_4ec21cea_u(t_36, t_37, v_22);
x_39 = k_std_map_insert_a965dc39_u(t_35, x_34, Arc::<str>::from("fields"), t_38);
t_40 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_39)) };
t_41 = k_std_map_insert_a965dc39_u(t_23, t_24, Arc::<str>::from("UpdateRecord"), t_40);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_41)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = k_std_map_empty_0cbb3f3c();
x_47 = k_std_map_empty_0cbb3f3c();
t_48 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_49 = k_strata_kernel_json_str_a5e0b490(v_42);
x_50 = k_std_map_insert_a965dc39_u(t_48, x_47, Arc::<str>::from("id"), t_49);
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_43);
x_53 = k_std_map_insert_a965dc39_u(t_51, x_50, Arc::<str>::from("object"), t_52);
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_json_types_Expr_91450e05(v_44);
x_56 = k_std_map_insert_a965dc39_u(t_54, x_53, Arc::<str>::from("record"), t_55);
t_57 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_56)) };
t_58 = k_std_map_insert_a965dc39_u(t_45, t_46, Arc::<str>::from("DeleteRecord"), t_57);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_58)) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
v_62 = __f3.clone();
v_63 = __f4.clone();
v_64 = __f5.clone();
v_65 = __f6.clone();
t_66 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_67 = k_std_map_empty_0cbb3f3c();
x_68 = k_std_map_empty_0cbb3f3c();
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_str_a5e0b490(v_59);
x_71 = k_std_map_insert_a965dc39_u(t_69, x_68, Arc::<str>::from("id"), t_70);
t_72 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_types_TenantOperation_d815211b(v_60);
x_74 = k_std_map_insert_a965dc39_u(t_72, x_71, Arc::<str>::from("owner"), t_73);
t_75 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_76 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_61);
x_77 = k_std_map_insert_a965dc39_u(t_75, x_74, Arc::<str>::from("unit"), t_76);
t_78 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_79 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_80 = k_strata_kernel_json_option_267e642b_u(t_79, v_62);
x_81 = k_std_map_insert_a965dc39_u(t_78, x_77, Arc::<str>::from("scope"), t_80);
t_82 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_types_Expr_91450e05(v_63);
x_84 = k_std_map_insert_a965dc39_u(t_82, x_81, Arc::<str>::from("amount"), t_83);
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_86 = k_strata_kernel_json_str_a5e0b490(v_64);
x_87 = k_std_map_insert_a965dc39_u(t_85, x_84, Arc::<str>::from("reason"), t_86);
t_88 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_89 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_90 = k_strata_kernel_json_option_267e642b_u(t_89, v_65);
x_91 = k_std_map_insert_a965dc39_u(t_88, x_87, Arc::<str>::from("reference"), t_90);
t_92 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_91)) };
t_93 = k_std_map_insert_a965dc39_u(t_66, t_67, Arc::<str>::from("PostLedger"), t_92);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_93)) };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
v_97 = __f3.clone();
t_98 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_99 = k_std_map_empty_0cbb3f3c();
x_100 = k_std_map_empty_0cbb3f3c();
t_101 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_102 = k_strata_kernel_json_str_a5e0b490(v_94);
x_103 = k_std_map_insert_a965dc39_u(t_101, x_100, Arc::<str>::from("id"), t_102);
t_104 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_105 = k_strata_kernel_json_str_a5e0b490(v_95);
x_106 = k_std_map_insert_a965dc39_u(t_104, x_103, Arc::<str>::from("posting"), t_105);
t_107 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_108 = k_strata_kernel_json_types_Expr_91450e05(v_96);
x_109 = k_std_map_insert_a965dc39_u(t_107, x_106, Arc::<str>::from("reference"), t_108);
t_110 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_111 = k_strata_kernel_json_str_a5e0b490(v_97);
x_112 = k_std_map_insert_a965dc39_u(t_110, x_109, Arc::<str>::from("reason"), t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_98, t_99, Arc::<str>::from("ReverseLedger"), t_113);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
v_118 = __f3.clone();
t_119 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_120 = k_std_map_empty_0cbb3f3c();
x_121 = k_std_map_empty_0cbb3f3c();
t_122 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_123 = k_strata_kernel_json_str_a5e0b490(v_115);
x_124 = k_std_map_insert_a965dc39_u(t_122, x_121, Arc::<str>::from("id"), t_123);
t_125 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_126 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_7b0a599d(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>) };
t_127 = k_strata_kernel_json_array_4687d4fb_u(t_126, v_116);
x_128 = k_std_map_insert_a965dc39_u(t_125, x_124, Arc::<str>::from("legs"), t_127);
t_129 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_130 = k_strata_kernel_json_str_a5e0b490(v_117);
x_131 = k_std_map_insert_a965dc39_u(t_129, x_128, Arc::<str>::from("reason"), t_130);
t_132 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_133 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_134 = k_strata_kernel_json_option_267e642b_u(t_133, v_118);
x_135 = k_std_map_insert_a965dc39_u(t_132, x_131, Arc::<str>::from("reference"), t_134);
t_136 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_135)) };
t_137 = k_std_map_insert_a965dc39_u(t_119, t_120, Arc::<str>::from("PostLedgerTransaction"), t_136);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_137)) };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
v_140 = __f2.clone();
v_141 = __f3.clone();
t_142 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_143 = k_std_map_empty_0cbb3f3c();
x_144 = k_std_map_empty_0cbb3f3c();
t_145 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_146 = k_strata_kernel_json_str_a5e0b490(v_138);
x_147 = k_std_map_insert_a965dc39_u(t_145, x_144, Arc::<str>::from("id"), t_146);
t_148 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_149 = k_strata_kernel_json_str_a5e0b490(v_139);
x_150 = k_std_map_insert_a965dc39_u(t_148, x_147, Arc::<str>::from("transaction"), t_149);
t_151 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_152 = k_strata_kernel_json_types_Expr_91450e05(v_140);
x_153 = k_std_map_insert_a965dc39_u(t_151, x_150, Arc::<str>::from("reference"), t_152);
t_154 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_155 = k_strata_kernel_json_str_a5e0b490(v_141);
x_156 = k_std_map_insert_a965dc39_u(t_154, x_153, Arc::<str>::from("reason"), t_155);
t_157 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_156)) };
t_158 = k_std_map_insert_a965dc39_u(t_142, t_143, Arc::<str>::from("ReverseLedgerTransaction"), t_157);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_158)) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
v_161 = __f2.clone();
v_162 = __f3.clone();
t_163 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_164 = k_std_map_empty_0cbb3f3c();
x_165 = k_std_map_empty_0cbb3f3c();
t_166 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_167 = k_strata_kernel_json_str_a5e0b490(v_159);
x_168 = k_std_map_insert_a965dc39_u(t_166, x_165, Arc::<str>::from("id"), t_167);
t_169 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_170 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_160);
x_171 = k_std_map_insert_a965dc39_u(t_169, x_168, Arc::<str>::from("object"), t_170);
t_172 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_173 = k_strata_kernel_json_types_Expr_91450e05(v_161);
x_174 = k_std_map_insert_a965dc39_u(t_172, x_171, Arc::<str>::from("predicate"), t_173);
t_175 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_json_str_a5e0b490(v_162);
x_177 = k_std_map_insert_a965dc39_u(t_175, x_174, Arc::<str>::from("error"), t_176);
t_178 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_177)) };
t_179 = k_std_map_insert_a965dc39_u(t_163, t_164, Arc::<str>::from("FindRecord"), t_178);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_179)) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_180 = __f0.clone();
v_181 = __f1.clone();
v_182 = __f2.clone();
v_183 = __f3.clone();
t_184 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_185 = k_std_map_empty_0cbb3f3c();
x_186 = k_std_map_empty_0cbb3f3c();
t_187 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_188 = k_strata_kernel_json_str_a5e0b490(v_180);
x_189 = k_std_map_insert_a965dc39_u(t_187, x_186, Arc::<str>::from("id"), t_188);
t_190 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_191 = k_strata_kernel_json_types_BranchTest_f5c6328b(v_181);
x_192 = k_std_map_insert_a965dc39_u(t_190, x_189, Arc::<str>::from("test"), t_191);
t_193 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_194 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_195 = k_strata_kernel_json_array_1590090c_u(t_194, v_182);
x_196 = k_std_map_insert_a965dc39_u(t_193, x_192, Arc::<str>::from("matched"), t_195);
t_197 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_198 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_199 = k_strata_kernel_json_array_1590090c_u(t_198, v_183);
x_200 = k_std_map_insert_a965dc39_u(t_197, x_196, Arc::<str>::from("unmatched"), t_199);
t_201 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_200)) };
t_202 = k_std_map_insert_a965dc39_u(t_184, t_185, Arc::<str>::from("Branch"), t_201);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_202)) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_203 = __f0.clone();
v_204 = __f1.clone();
v_205 = __f2.clone();
v_206 = __f3.clone();
t_207 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_208 = k_std_map_empty_0cbb3f3c();
x_209 = k_std_map_empty_0cbb3f3c();
t_210 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_211 = k_strata_kernel_json_str_a5e0b490(v_203);
x_212 = k_std_map_insert_a965dc39_u(t_210, x_209, Arc::<str>::from("id"), t_211);
t_213 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_214 = k_strata_kernel_json_types_SettingId_1233f38a(v_204);
x_215 = k_std_map_insert_a965dc39_u(t_213, x_212, Arc::<str>::from("setting"), t_214);
t_216 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_217 = k_strata_kernel_json_types_OperationSettin_d76f5ae6(v_205);
x_218 = k_std_map_insert_a965dc39_u(t_216, x_215, Arc::<str>::from("level"), t_217);
t_219 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_220 = k_strata_kernel_json_types_Expr_91450e05(v_206);
x_221 = k_std_map_insert_a965dc39_u(t_219, x_218, Arc::<str>::from("value"), t_220);
t_222 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_221)) };
t_223 = k_std_map_insert_a965dc39_u(t_207, t_208, Arc::<str>::from("WriteSetting"), t_222);
r_224 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_223)) };
}
_ => {
__nm_trap();
}
}
}
return r_224;
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9(mut a0: Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("object"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("input"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("self_action"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d(mut a0: Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TenantOperation_d815211b(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("owner"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_LedgerUnit_249374ef(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("unit"), t_7);
t_9 = a0.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_Expr_91450e05(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_8, Arc::<str>::from("scope"), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = a0.f_3.clone();
t_17 = k_strata_kernel_json_types_Expr_91450e05(t_16);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, Arc::<str>::from("amount"), t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
return k_strata_kernel_json_str_a5e0b490(t_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f(mut a0: Tstrata_types_TenantOperationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>);
let mut t_11: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_13: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>);
let mut t_20: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>);
let mut t_25: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>);
let mut t_30: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut v_34: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("label"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_200957cc(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_11 = a0.f_2.clone();
t_12 = k_strata_kernel_json_array_cae96dfd_u(t_10, t_11);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("inputs"), t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_types_TenantOperation_bc33b4e1(t_15);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, Arc::<str>::from("invokers"), t_16);
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_4aa1e3d9(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>) };
t_20 = a0.f_4.clone();
t_21 = k_strata_kernel_json_option_2f10ff15_u(t_19, t_20);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, Arc::<str>::from("subject"), t_21);
t_23 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_e1958ce0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>) };
t_25 = a0.f_5.clone();
t_26 = k_strata_kernel_json_array_dc70fd3b_u(t_24, t_25);
x_27 = k_std_map_insert_a965dc39_u(t_23, x_22, Arc::<str>::from("conditions"), t_26);
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_30 = a0.f_6.clone();
t_31 = k_strata_kernel_json_array_1590090c_u(t_29, t_30);
x_32 = k_std_map_insert_a965dc39_u(t_28, x_27, Arc::<str>::from("steps"), t_31);
t_33 = a0.f_7.clone();
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_f2a84d40::C0 => {
r_37 = x_32;
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_34 = __f0.clone();
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_json_types_AgentPolicy_768f4c28(v_34);
r_37 = k_std_map_insert_a965dc39_u(t_35, x_32, Arc::<str>::from("agent_policy"), t_36);
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_38)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1(mut a0: Tstrata_types_TenantOperationInvokers) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_bool_34b91b0e(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("signed_in"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_set_31bb4736_u(t_6, t_7);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("roles"), t_8);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_9)) };
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b(mut a0: Tstrata_types_TenantOperationPostingOwner) -> Tstrata_types_Json {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("Invoker"))) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
x_3 = k_std_map_empty_0cbb3f3c();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_0);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, Arc::<str>::from("pool"), t_5);
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_6)) };
t_8 = k_std_map_insert_a965dc39_u(t_1, t_2, Arc::<str>::from("Pool"), t_7);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_8)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_std_map_empty_0cbb3f3c();
x_12 = k_std_map_empty_0cbb3f3c();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_Expr_91450e05(v_9);
x_15 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("principal"), t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_10, t_11, Arc::<str>::from("Principal"), t_16);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0(mut a0: Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("id"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_types_Expr_91450e05(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("expr"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("error"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_str_a5e0b490(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("message"), t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

pub fn k_strata_kernel_ledger_limit_ops_1111b436(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_DeltaOp>> {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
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
let mut t_50: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_51: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_52: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_53: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_54: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_57: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_58: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_59: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_60: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_61: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_64: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_65: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_66: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_67: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: u8 = 0u8;
let mut v_82: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_83: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_84: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_85: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_86: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_87: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut v_89: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_90: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut v_109: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_112: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_113: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_114: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_115: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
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
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_1.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_54 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C2(v_49)) };
t_53 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_52)) };
r_54 = { let mut __t = t_1; let __v = t_53; __nm_push("strata.kernel.ledger.limit_ops", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_54;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_55 = __f0.clone();
{ let __nm_s = v_55;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_56 = __f0.clone();
r_67 = t_1;
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_57 = __f0.clone();
r_67 = t_1;
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
{ let __nm_s = v_59;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_66 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_61 = __f0.clone();
t_62 = k_strata_kernel_ledger_scope_text_dc8db58d(v_60);
t_63 = k_strata_kernel_ledger_scope_value_6b18bec3(t_62);
t_64 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C3(v_61, v_58, t_63)) };
t_65 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_64)) };
r_66 = { let mut __t = t_1; let __v = t_65; __nm_push("strata.kernel.ledger.limit_ops", &mut __t, __v); __t };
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
r_115 = r_67;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_70 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_73 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_76 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_79 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_82 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_83 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_84 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_85 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_86 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_87 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_88 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_89 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_90 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_93 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_94 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
v_100 = __f2.clone();
v_101 = __f3.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_102 = __f0.clone();
v_103 = __f1.clone();
v_104 = __f2.clone();
v_105 = __f3.clone();
v_106 = __f4.clone();
v_107 = __f5.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_110 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_111 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_112 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_113 = __f0.clone();
r_115 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_114 = __f0.clone();
r_115 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_115;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_rules_Lookup_record_8d5eac75_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstrata_types_Result_0fb4ac60 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_6: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(a1.clone(), a2.clone())) };
t_1 = a0.f_1.clone();
t_2 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_state_TenantState_record_0f3416b9_u(t_3, a1, a2);
r_6 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_4)) };
} else {
t_5 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_6 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_5)) };
}
return r_6;
}

pub fn k_strata_kernel_rules_Subject_record_2546f624(mut a0: Tstrata_kernel_rules_Subject) -> Tstd_Option_f8e46209 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_2 = a0.f_1.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_1 = __f0.clone();
r_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_1)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple3_77dd2460 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_7: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_9: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_23: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_25: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_26: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_27: u8 = 0u8;
let mut v_28: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_29: u8 = 0u8;
let mut t_30: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_38: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_41: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_42: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_43: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_44: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_45: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut v_49: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_50: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_55: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_63: u8 = 0u8;
let mut v_64: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut t_69: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_81: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_84: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_85: u8 = 0u8;
let mut v_86: i64 = 0i64;
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: i64 = 0i64;
let mut v_89: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_91: u8 = 0u8;
let mut t_92: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_93: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_104: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_105: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_106: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_108: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: u8 = 0u8;
let mut r_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_118: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_119: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_120: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_121: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_122: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_132: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_133: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_134: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_135: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_136: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_137: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_138: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_139: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_140: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_141: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_142: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut x_143: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_144: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_150: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut v_151: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_152: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_154: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_155: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_156: u64 = 0u64;
let mut t_157: u64 = 0u64;
let mut v_159: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_160: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_162: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_163: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_164: u8 = 0u8;
let mut v_165: i64 = 0i64;
let mut v_166: Arc<str> = Arc::<str>::from("");
let mut v_167: i64 = 0i64;
let mut v_168: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_169: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_170: u8 = 0u8;
let mut t_171: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut t_172: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_173: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_174: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_175: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_176: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_177: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_178: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_179: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_180: u64 = 0u64;
let mut t_181: u64 = 0u64;
let mut v_183: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_184: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_185: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_186: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_187: u8 = 0u8;
let mut t_188: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_189: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_190: u8 = 0u8;
let mut t_191: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_192: u8 = 0u8;
let mut t_193: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_197: u8 = 0u8;
let mut v_198: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_199: u8 = 0u8;
let mut t_200: u8 = 0u8;
let mut t_201: u8 = 0u8;
let mut t_202: u8 = 0u8;
let mut t_203: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_204: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_205: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_222: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_223: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_224: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_225: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_226: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_227: u8 = 0u8;
let mut v_228: i64 = 0i64;
let mut v_229: Arc<str> = Arc::<str>::from("");
let mut v_230: i64 = 0i64;
let mut v_231: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_232: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_233: u8 = 0u8;
let mut t_234: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_235: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_254: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_255: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_256: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_257: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_258: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: u8 = 0u8;
let mut r_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_271: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_272: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_273: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_274: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_275: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_276: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_277: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_289: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_290: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_291: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_292: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_293: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_294: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_295: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_296: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_297: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_298: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_299: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_300: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_301: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_302: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_303: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_304: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_305: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_306: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_307: u8 = 0u8;
let mut t_308: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_309: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut t_320: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_321: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_322: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_323: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_324: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_325: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_326: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_327: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_328: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_329: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_330: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_331: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_332: u64 = 0u64;
let mut t_333: u64 = 0u64;
let mut v_335: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_336: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_337: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_338: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_339: u8 = 0u8;
let mut t_340: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_341: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_342: u8 = 0u8;
let mut t_343: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_344: u8 = 0u8;
let mut t_345: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_346: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_347: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_348: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_349: u8 = 0u8;
let mut v_350: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_351: u8 = 0u8;
let mut t_352: u8 = 0u8;
let mut t_353: u8 = 0u8;
let mut t_354: u8 = 0u8;
let mut t_355: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_356: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_357: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_373: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_374: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_375: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_376: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_377: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_378: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_379: u8 = 0u8;
let mut v_380: i64 = 0i64;
let mut v_381: Arc<str> = Arc::<str>::from("");
let mut v_382: i64 = 0i64;
let mut v_383: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_384: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_385: u8 = 0u8;
let mut t_386: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_387: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut t_391: Arc<str> = Arc::<str>::from("");
let mut t_392: Arc<str> = Arc::<str>::from("");
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Arc<str> = Arc::<str>::from("");
let mut t_395: Arc<str> = Arc::<str>::from("");
let mut t_396: Arc<str> = Arc::<str>::from("");
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Arc<str> = Arc::<str>::from("");
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_406: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_407: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_408: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_409: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_410: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_413: Arc<str> = Arc::<str>::from("");
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: u8 = 0u8;
let mut r_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_423: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_424: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_425: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_426: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_427: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_428: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_429: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_441: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_442: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_443: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_444: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_445: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_446: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_447: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_448: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_449: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_450: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_451: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_452: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_453: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_454: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_455: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_456: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_460: Arc<str> = Arc::<str>::from("");
let mut t_461: u8 = 0u8;
let mut r_462: Arc<str> = Arc::<str>::from("");
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_466: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_467: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_468: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_469: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_470: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_471: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_472: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_473: Arc<str> = Arc::<str>::from("");
let mut t_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Arc<str> = Arc::<str>::from("");
let mut t_478: Arc<str> = Arc::<str>::from("");
let mut t_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_481: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_482: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_483: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_484: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_485: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_486: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_487: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_488: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut x_489: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_490: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_491: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_492: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_493: Big = Big::default();
let mut t_494: Big = Big::default();
let mut t_495: u8 = 0u8;
let mut t_496: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_497: Arc<str> = Arc::<str>::from("");
let mut t_498: Arc<str> = Arc::<str>::from("");
let mut t_499: Arc<str> = Arc::<str>::from("");
let mut t_500: Arc<str> = Arc::<str>::from("");
let mut t_501: Arc<str> = Arc::<str>::from("");
let mut t_502: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_503: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_504: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_505: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_506: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_507: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_508: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_509: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_510: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a2.clone());
t_1 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_2 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_3 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_2));
x_4 = __nm_cat(&*(t_1), &*(t_3));
t_5 = k_strata_kernel_rules_Subject_record_2546f624(a6.clone());
t_6 = a6.f_0.clone();
t_7 = a6.f_1.clone();
t_8 = k_std_map_empty_a5915e25();
x_9 = Tstrata_kernel_expr_Env { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: a3, f_5: a2.clone(), f_6: x_0.clone(), f_7: a7 };
t_10 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_12 = k_std_set_has_4580e789_u(t_10, x_0.clone(), t_11);
if (t_12) != 0 {
t_13 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_14 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_15 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_16 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_15));
t_17 = __nm_cat(&*(t_14), &*(t_16));
t_18 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("policy:builtin_owner"), t_17);
t_19 = { let mut __t = t_13; let __v = t_18; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_20 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
r_510 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_19, f_2: t_20 };
} else {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a2.clone());
t_26 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_21, v_23)) };
r_27 = k_std_set_has_81408bc7_u(t_24, t_25, t_26);
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Resource::C1 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_28 = __f0.clone();
r_29 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
t_30 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_31 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_32 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_33 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_32));
t_34 = __nm_cat(&*(t_31), &*(t_33));
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("permission:role"), t_34);
t_36 = { let mut __t = t_30; let __v = t_35; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_37 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
r_509 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_36, f_2: t_37 };
} else {
t_38 = a1.f_6.clone();
t_39 = k_std_map_values_8f64977d(t_38);
t_40 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_41 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_42 = Tstd_Tuple2_921eda06 { f_0: t_40, f_1: t_41 };
t_43 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_42)) };
t_44 = t_43;
t_46 = 0u64;
t_47 = (t_39.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = t_39[__nm_ix(t_46)].clone();
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_49 = __f0.clone();
r_142 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_49)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_52 = t_45.f_1.clone();
t_53 = k_std_set_has_4580e789_u(t_51, x_0.clone(), t_52);
t_54 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_55 = t_45.f_3.clone();
t_56 = k_std_set_has_996aac9e_u(t_54, t_55, a4.clone());
t_57 = t_45.f_2.clone();
t_58 = k_strata_types_Resource_eq_ea274497_u(t_57, a5.clone());
t_59 = t_45.f_2.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_60 = __f0.clone();
r_65 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_61 = __f0.clone();
r_63 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_63 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_63 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_63 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_62 = __f0.clone();
r_63 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Resource::C2 => {
r_65 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_65 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_64 = __f0.clone();
r_65 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_66 = ((t_58) | (r_65));
t_67 = ((t_56) & (t_66));
t_68 = ((t_53) & (t_67));
if (t_68) != 0 {
t_69 = t_45.f_4.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_70 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_71 = t_45.f_0.clone();
t_72 = t_71.f_0.clone();
t_73 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_72));
t_74 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_75 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_76 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_75));
t_77 = __nm_cat(&*(t_74), &*(t_76));
t_78 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_73, t_77);
t_79 = { let mut __t = t_70; let __v = t_78; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_80 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_81 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_79, f_2: t_80 };
r_137 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_81)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_82 = __f0.clone();
t_83 = k_strata_kernel_expr_eval_1a19cd7b_u(v_82.clone(), x_9.clone());
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_84 = __f0.clone();
{ let __nm_s = v_84.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_85 = __f0.clone();
r_91 = v_85;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_86 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_87 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_88 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_89 = __f0.clone();
r_91 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_90 = __f0.clone();
r_91 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_91) != 0 {
t_92 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_93 = t_45.f_0.clone();
t_94 = t_93.f_0.clone();
t_95 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_94));
t_96 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_97 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_98 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_97));
t_99 = __nm_cat(&*(t_96), &*(t_98));
t_100 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_82);
t_101 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_100));
t_102 = __nm_cat(&*(t_99), &*(t_101));
t_103 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_95, t_102);
t_104 = { let mut __t = t_92; let __v = t_103; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_105 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_106 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_104, f_2: t_105 };
r_120 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_106)) };
} else {
t_107 = v_50.f_0.clone();
t_108 = t_45.f_0.clone();
t_109 = t_108.f_0.clone();
t_110 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_109));
t_111 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_82);
t_112 = k_strata_kernel_types_Value_is_null_1f043704(v_84);
if (t_112) != 0 {
r_113 = Arc::<str>::from("null");
} else {
r_113 = Arc::<str>::from("false");
}
t_114 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_113));
t_115 = __nm_cat(&*(t_111), &*(t_114));
t_116 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_110, t_115);
t_117 = { let mut __t = t_107; let __v = t_116; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_118 = v_50.f_1.clone();
t_119 = Tstd_Tuple2_921eda06 { f_0: t_117, f_1: t_118 };
r_120 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_119)) };
}
r_136 = r_120;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_121 = __f0.clone();
t_122 = v_50.f_0.clone();
t_123 = t_45.f_0.clone();
t_124 = t_123.f_0.clone();
t_125 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_124));
t_126 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_82.clone());
t_127 = v_121.f_0.clone();
t_128 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_127));
t_129 = __nm_cat(&*(t_126), &*(t_128));
t_130 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_125, t_129);
t_131 = { let mut __t = t_122; let __v = t_130; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_132 = v_50.f_1.clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_134 = k_strata_kernel_expr_missing_d44c9965_u(v_82, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_133 = __f0.clone();
r_134 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
t_135 = Tstd_Tuple2_921eda06 { f_0: t_131, f_1: r_134 };
r_136 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_135)) };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_137;
} else {
t_138 = v_50.f_0.clone();
t_139 = v_50.f_1.clone();
t_140 = Tstd_Tuple2_921eda06 { f_0: t_138, f_1: t_139 };
r_141 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_140)) };
}
r_142 = r_141;
}
_ => {
__nm_trap();
}
}
}
t_44 = r_142;
t_46 = (t_46).wrapping_add(1u64);
}
x_143 = t_44;
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_153 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Principal::C1 => {
r_153 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_144 = __f0.clone();
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_145 = __f0.clone();
t_149 = { let __c0 = v_145; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_authorize_needing_68404312_u_l_146(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_150 = k_strata_kernel_scoped_of_8d431571_u(a1.clone(), v_144);
r_152 = k_std_array_filter_718768e5_u(t_149, t_150);
}
__nm_Tstrata_types_Resource::C1 => {
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Resource::C2 => {
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Resource::C3 => {
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_151 = __f0.clone();
r_152 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
t_154 = x_143;
t_156 = 0u64;
t_157 = (r_153.len() as u64);
'l_L_158: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_156) >= (t_157)) as u8)) != 0 {
break 'l_L_158;
} else {
}
t_155 = r_153[__nm_ix(t_156)].clone();
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_159 = __f0.clone();
r_488 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_159)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_160 = __f0.clone();
t_161 = t_155.f_3.clone();
t_162 = k_strata_kernel_expr_eval_1a19cd7b_u(t_161, x_9.clone());
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_163 = __f0.clone();
{ let __nm_s = v_163.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_164 = __f0.clone();
r_170 = v_164;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_165 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_166 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_167 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_168 = __f0.clone();
r_170 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_169 = __f0.clone();
r_170 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_170) != 0 {
t_171 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
t_172 = a1.f_6.clone();
t_173 = k_std_map_values_8f64977d(t_172);
t_174 = v_160.f_0.clone();
t_175 = v_160.f_1.clone();
t_176 = Tstd_Tuple2_921eda06 { f_0: t_174, f_1: t_175 };
t_177 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_176)) };
t_178 = t_177;
t_180 = 0u64;
t_181 = (t_173.len() as u64);
'l_L_182: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_180) >= (t_181)) as u8)) != 0 {
break 'l_L_182;
} else {
}
t_179 = t_173[__nm_ix(t_180)].clone();
{ let __nm_s = t_178;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_183 = __f0.clone();
r_300 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_183)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_184 = __f0.clone();
t_185 = t_179.f_1.clone();
t_186 = t_155.f_1.clone();
t_187 = k_strata_types_RoleId_eq_72a603d0_u(t_185, t_186);
t_188 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_189 = t_179.f_3.clone();
t_190 = k_std_set_has_996aac9e_u(t_188, t_189, a4.clone());
t_191 = t_179.f_2.clone();
t_192 = k_strata_types_Resource_eq_ea274497_u(t_191, a5.clone());
t_193 = t_179.f_2.clone();
{ let __nm_s = t_193;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_194 = __f0.clone();
r_199 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_195 = __f0.clone();
r_197 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_197 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_197 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_197 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_196 = __f0.clone();
r_197 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_199 = r_197;
}
__nm_Tstrata_types_Resource::C2 => {
r_199 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_199 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_198 = __f0.clone();
r_199 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_200 = ((t_192) | (r_199));
t_201 = ((t_190) & (t_200));
t_202 = ((t_187) & (t_201));
if (t_202) != 0 {
t_203 = t_179.f_4.clone();
{ let __nm_s = t_203;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_204 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_205 = t_179.f_0.clone();
t_206 = t_205.f_0.clone();
t_207 = t_155.f_1.clone();
t_208 = t_207.f_0.clone();
t_209 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_208));
t_210 = __nm_cat(&*(t_206), &*(t_209));
t_211 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_210));
t_212 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_213 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_214 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_213));
t_215 = __nm_cat(&*(t_212), &*(t_214));
t_216 = t_155.f_3.clone();
t_217 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_216);
t_218 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_217));
t_219 = __nm_cat(&*(t_215), &*(t_218));
t_220 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_211, t_219);
t_221 = { let mut __t = t_204; let __v = t_220; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_222 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_223 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_221, f_2: t_222 };
r_295 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_223)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_224 = __f0.clone();
t_225 = k_strata_kernel_expr_eval_1a19cd7b_u(v_224.clone(), x_9.clone());
{ let __nm_s = t_225;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_226 = __f0.clone();
{ let __nm_s = v_226.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_227 = __f0.clone();
r_233 = v_227;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_228 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_229 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_230 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_231 = __f0.clone();
r_233 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_232 = __f0.clone();
r_233 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_233) != 0 {
t_234 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_235 = t_179.f_0.clone();
t_236 = t_235.f_0.clone();
t_237 = t_155.f_1.clone();
t_238 = t_237.f_0.clone();
t_239 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_238));
t_240 = __nm_cat(&*(t_236), &*(t_239));
t_241 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_240));
t_242 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_243 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_244 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_243));
t_245 = __nm_cat(&*(t_242), &*(t_244));
t_246 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_224);
t_247 = t_155.f_3.clone();
t_248 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_247);
t_249 = __nm_cat(&*(Arc::<str>::from(" and ")), &*(t_248));
t_250 = __nm_cat(&*(t_246), &*(t_249));
t_251 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_250));
t_252 = __nm_cat(&*(t_245), &*(t_251));
t_253 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_241, t_252);
t_254 = { let mut __t = t_234; let __v = t_253; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_255 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_256 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_254, f_2: t_255 };
r_274 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_256)) };
} else {
t_257 = v_184.f_0.clone();
t_258 = t_179.f_0.clone();
t_259 = t_258.f_0.clone();
t_260 = t_155.f_1.clone();
t_261 = t_260.f_0.clone();
t_262 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_261));
t_263 = __nm_cat(&*(t_259), &*(t_262));
t_264 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_263));
t_265 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_224);
t_266 = k_strata_kernel_types_Value_is_null_1f043704(v_226);
if (t_266) != 0 {
r_267 = Arc::<str>::from("null");
} else {
r_267 = Arc::<str>::from("false");
}
t_268 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_267));
t_269 = __nm_cat(&*(t_265), &*(t_268));
t_270 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_264, t_269);
t_271 = { let mut __t = t_257; let __v = t_270; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_272 = v_184.f_1.clone();
t_273 = Tstd_Tuple2_921eda06 { f_0: t_271, f_1: t_272 };
r_274 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_273)) };
}
r_294 = r_274;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_275 = __f0.clone();
t_276 = v_184.f_0.clone();
t_277 = t_179.f_0.clone();
t_278 = t_277.f_0.clone();
t_279 = t_155.f_1.clone();
t_280 = t_279.f_0.clone();
t_281 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_280));
t_282 = __nm_cat(&*(t_278), &*(t_281));
t_283 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_282));
t_284 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_224.clone());
t_285 = v_275.f_0.clone();
t_286 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_285));
t_287 = __nm_cat(&*(t_284), &*(t_286));
t_288 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_283, t_287);
t_289 = { let mut __t = t_276; let __v = t_288; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_290 = v_184.f_1.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_292 = k_strata_kernel_expr_missing_d44c9965_u(v_224, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_291 = __f0.clone();
r_292 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_291)) };
}
_ => {
__nm_trap();
}
}
}
t_293 = Tstd_Tuple2_921eda06 { f_0: t_289, f_1: r_292 };
r_294 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_293)) };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_294;
}
_ => {
__nm_trap();
}
}
}
r_299 = r_295;
} else {
t_296 = v_184.f_0.clone();
t_297 = v_184.f_1.clone();
t_298 = Tstd_Tuple2_921eda06 { f_0: t_296, f_1: t_297 };
r_299 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_298)) };
}
r_300 = r_299;
}
_ => {
__nm_trap();
}
}
}
t_178 = r_300;
t_180 = (t_180).wrapping_add(1u64);
}
r_454 = t_178;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_301 = __f0.clone();
t_302 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_303 = t_155.f_1.clone();
t_304 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a1.clone(), t_303);
t_305 = t_155.f_2.clone();
t_306 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_305, v_301)) };
t_307 = k_std_set_has_81408bc7_u(t_302, t_304, t_306);
if (t_307) != 0 {
t_308 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_309 = t_155.f_1.clone();
t_310 = t_309.f_0.clone();
t_311 = __nm_cat(&*(Arc::<str>::from("permission:scoped:")), &*(t_310));
t_312 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_313 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_314 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_313));
t_315 = __nm_cat(&*(t_312), &*(t_314));
t_316 = t_155.f_3.clone();
t_317 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_316);
t_318 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_317));
t_319 = __nm_cat(&*(t_315), &*(t_318));
t_320 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_311, t_319);
t_321 = { let mut __t = t_308; let __v = t_320; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_322 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_323 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_321, f_2: t_322 };
r_453 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_323)) };
} else {
t_324 = a1.f_6.clone();
t_325 = k_std_map_values_8f64977d(t_324);
t_326 = v_160.f_0.clone();
t_327 = v_160.f_1.clone();
t_328 = Tstd_Tuple2_921eda06 { f_0: t_326, f_1: t_327 };
t_329 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_328)) };
t_330 = t_329;
t_332 = 0u64;
t_333 = (t_325.len() as u64);
'l_L_334: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_332) >= (t_333)) as u8)) != 0 {
break 'l_L_334;
} else {
}
t_331 = t_325[__nm_ix(t_332)].clone();
{ let __nm_s = t_330;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_335 = __f0.clone();
r_452 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_335)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_336 = __f0.clone();
t_337 = t_331.f_1.clone();
t_338 = t_155.f_1.clone();
t_339 = k_strata_types_RoleId_eq_72a603d0_u(t_337, t_338);
t_340 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_341 = t_331.f_3.clone();
t_342 = k_std_set_has_996aac9e_u(t_340, t_341, a4.clone());
t_343 = t_331.f_2.clone();
t_344 = k_strata_types_Resource_eq_ea274497_u(t_343, a5.clone());
t_345 = t_331.f_2.clone();
{ let __nm_s = t_345;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_346 = __f0.clone();
r_351 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_347 = __f0.clone();
r_349 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_349 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_349 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_349 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_348 = __f0.clone();
r_349 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_351 = r_349;
}
__nm_Tstrata_types_Resource::C2 => {
r_351 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_351 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_350 = __f0.clone();
r_351 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_352 = ((t_344) | (r_351));
t_353 = ((t_342) & (t_352));
t_354 = ((t_339) & (t_353));
if (t_354) != 0 {
t_355 = t_331.f_4.clone();
{ let __nm_s = t_355;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_356 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_357 = t_331.f_0.clone();
t_358 = t_357.f_0.clone();
t_359 = t_155.f_1.clone();
t_360 = t_359.f_0.clone();
t_361 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_360));
t_362 = __nm_cat(&*(t_358), &*(t_361));
t_363 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_362));
t_364 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_365 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_366 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_365));
t_367 = __nm_cat(&*(t_364), &*(t_366));
t_368 = t_155.f_3.clone();
t_369 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_368);
t_370 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_369));
t_371 = __nm_cat(&*(t_367), &*(t_370));
t_372 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_363, t_371);
t_373 = { let mut __t = t_356; let __v = t_372; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_374 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_375 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_373, f_2: t_374 };
r_447 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_375)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_376 = __f0.clone();
t_377 = k_strata_kernel_expr_eval_1a19cd7b_u(v_376.clone(), x_9.clone());
{ let __nm_s = t_377;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_378 = __f0.clone();
{ let __nm_s = v_378.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_379 = __f0.clone();
r_385 = v_379;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_380 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_381 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_382 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_383 = __f0.clone();
r_385 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_384 = __f0.clone();
r_385 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_385) != 0 {
t_386 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_387 = t_331.f_0.clone();
t_388 = t_387.f_0.clone();
t_389 = t_155.f_1.clone();
t_390 = t_389.f_0.clone();
t_391 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_390));
t_392 = __nm_cat(&*(t_388), &*(t_391));
t_393 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_392));
t_394 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_395 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_396 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_395));
t_397 = __nm_cat(&*(t_394), &*(t_396));
t_398 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_376);
t_399 = t_155.f_3.clone();
t_400 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_399);
t_401 = __nm_cat(&*(Arc::<str>::from(" and ")), &*(t_400));
t_402 = __nm_cat(&*(t_398), &*(t_401));
t_403 = __nm_cat(&*(Arc::<str>::from(" where ")), &*(t_402));
t_404 = __nm_cat(&*(t_397), &*(t_403));
t_405 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_393, t_404);
t_406 = { let mut __t = t_386; let __v = t_405; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_407 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_408 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_406, f_2: t_407 };
r_426 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_408)) };
} else {
t_409 = v_336.f_0.clone();
t_410 = t_331.f_0.clone();
t_411 = t_410.f_0.clone();
t_412 = t_155.f_1.clone();
t_413 = t_412.f_0.clone();
t_414 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_413));
t_415 = __nm_cat(&*(t_411), &*(t_414));
t_416 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_415));
t_417 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_376);
t_418 = k_strata_kernel_types_Value_is_null_1f043704(v_378);
if (t_418) != 0 {
r_419 = Arc::<str>::from("null");
} else {
r_419 = Arc::<str>::from("false");
}
t_420 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_419));
t_421 = __nm_cat(&*(t_417), &*(t_420));
t_422 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_416, t_421);
t_423 = { let mut __t = t_409; let __v = t_422; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_424 = v_336.f_1.clone();
t_425 = Tstd_Tuple2_921eda06 { f_0: t_423, f_1: t_424 };
r_426 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_425)) };
}
r_446 = r_426;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_427 = __f0.clone();
t_428 = v_336.f_0.clone();
t_429 = t_331.f_0.clone();
t_430 = t_429.f_0.clone();
t_431 = t_155.f_1.clone();
t_432 = t_431.f_0.clone();
t_433 = __nm_cat(&*(Arc::<str>::from(":scoped:")), &*(t_432));
t_434 = __nm_cat(&*(t_430), &*(t_433));
t_435 = __nm_cat(&*(Arc::<str>::from("policy:")), &*(t_434));
t_436 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_376.clone());
t_437 = v_427.f_0.clone();
t_438 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_437));
t_439 = __nm_cat(&*(t_436), &*(t_438));
t_440 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_435, t_439);
t_441 = { let mut __t = t_428; let __v = t_440; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_442 = v_336.f_1.clone();
{ let __nm_s = t_442;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_444 = k_strata_kernel_expr_missing_d44c9965_u(v_376, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_443 = __f0.clone();
r_444 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_443)) };
}
_ => {
__nm_trap();
}
}
}
t_445 = Tstd_Tuple2_921eda06 { f_0: t_441, f_1: r_444 };
r_446 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_445)) };
}
_ => {
__nm_trap();
}
}
}
r_447 = r_446;
}
_ => {
__nm_trap();
}
}
}
r_451 = r_447;
} else {
t_448 = v_336.f_0.clone();
t_449 = v_336.f_1.clone();
t_450 = Tstd_Tuple2_921eda06 { f_0: t_448, f_1: t_449 };
r_451 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_450)) };
}
r_452 = r_451;
}
_ => {
__nm_trap();
}
}
}
t_330 = r_452;
t_332 = (t_332).wrapping_add(1u64);
}
r_453 = t_330;
}
r_454 = r_453;
}
_ => {
__nm_trap();
}
}
}
r_469 = r_454;
} else {
t_455 = v_160.f_0.clone();
t_456 = t_155.f_1.clone();
t_457 = t_456.f_0.clone();
t_458 = __nm_cat(&*(Arc::<str>::from("scope:")), &*(t_457));
t_459 = t_155.f_3.clone();
t_460 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_459);
t_461 = k_strata_kernel_types_Value_is_null_1f043704(v_163);
if (t_461) != 0 {
r_462 = Arc::<str>::from("null");
} else {
r_462 = Arc::<str>::from("false");
}
t_463 = __nm_cat(&*(Arc::<str>::from(" is ")), &*(r_462));
t_464 = __nm_cat(&*(t_460), &*(t_463));
t_465 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_458, t_464);
t_466 = { let mut __t = t_455; let __v = t_465; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_467 = v_160.f_1.clone();
t_468 = Tstd_Tuple2_921eda06 { f_0: t_466, f_1: t_467 };
r_469 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_468)) };
}
r_487 = r_469;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_470 = __f0.clone();
t_471 = v_160.f_0.clone();
t_472 = t_155.f_1.clone();
t_473 = t_472.f_0.clone();
t_474 = __nm_cat(&*(Arc::<str>::from("scope:")), &*(t_473));
t_475 = t_155.f_3.clone();
t_476 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_475);
t_477 = v_470.f_0.clone();
t_478 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_477));
t_479 = __nm_cat(&*(t_476), &*(t_478));
t_480 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_474, t_479);
t_481 = { let mut __t = t_471; let __v = t_480; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_482 = v_160.f_1.clone();
{ let __nm_s = t_482;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_483 = t_155.f_3.clone();
r_485 = k_strata_kernel_expr_missing_d44c9965_u(t_483, x_9.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_484 = __f0.clone();
r_485 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_484)) };
}
_ => {
__nm_trap();
}
}
}
t_486 = Tstd_Tuple2_921eda06 { f_0: t_481, f_1: r_485 };
r_487 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_486)) };
}
_ => {
__nm_trap();
}
}
}
r_488 = r_487;
}
_ => {
__nm_trap();
}
}
}
t_154 = r_488;
t_156 = (t_156).wrapping_add(1u64);
}
x_489 = t_154;
{ let __nm_s = x_489;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_490 = __f0.clone();
r_508 = v_490;
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_491 = __f0.clone();
t_492 = v_491.f_0.clone();
t_493 = __nm_bofu((((t_492.len() as u64)) as u128));
t_494 = Big::S(0i64);
t_495 = __nm_beq(t_493, t_494);
if (t_495) != 0 {
t_496 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_497 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_498 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_499 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_498));
t_500 = __nm_cat(&*(t_497), &*(t_499));
t_501 = __nm_cat(&*(Arc::<str>::from("no policy grants ")), &*(t_500));
t_502 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("policy:none"), t_501);
t_503 = { let mut __t = t_496; let __v = t_502; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_504 = v_491.f_1.clone();
r_507 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: t_503, f_2: t_504 };
} else {
t_505 = v_491.f_0.clone();
t_506 = v_491.f_1.clone();
r_507 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: t_505, f_2: t_506 };
}
r_508 = r_507;
}
_ => {
__nm_trap();
}
}
}
r_509 = r_508;
}
r_510 = r_509;
}
return r_510;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_l_146(mut cp_148: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_147 = a0.f_2.clone();
return k_strata_types_ObjectTypeId_eq_ee014195_u(t_147, cp_148);
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec(mut a0: Tstrata_types_StateNeed) -> Tstrata_types_DomainError {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
x_0 = k_strata_kernel_debug_types_StateNeed_daab0f04(a0.clone());
x_1 = __nm_cat(&*(Arc::<str>::from("the snapshot does not cover ")), &*(x_0.clone()));
x_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("coverage"), x_0);
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_4 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_5 = { let mut __t = t_4; let __v = x_2; __nm_push("strata.kernel.rules.insufficient", &mut __t, __v); __t };
t_6 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(a0)) };
return Tstrata_types_DomainError { f_0: t_3, f_1: x_1, f_2: t_5, f_3: t_6 };
}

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
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_37: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_3 = __f0.clone();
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
t_14 = a0.f_5.clone();
t_36 = { let __c0 = x_0; let __c1 = a2.clone(); let __c2 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_b0c6b353_u_l_15(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_37 = t_14.f_6.clone();
t_38 = k_std_map_values_8f64977d(t_37);
t_39 = k_std_array_any_44989b9c_u(t_36, t_38);
t_40 = k_strata_kernel_rules_may_attempt_through__d75b4633_u(a0, a1, a2, a3);
t_41 = ((t_39) | (t_40));
t_42 = ((x_10) | (t_41));
return ((t_13) | (t_42));
}

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u_l_15(mut cp_17: Tstd_Set_a4e5261e, mut cp_22: Tstrata_types_Action, mut cp_25: Tstrata_types_Resource, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_16: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_21: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_31: u8 = 0u8;
let mut v_32: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
t_16 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_18 = a0.f_1.clone();
t_19 = k_std_set_has_4580e789_u(t_16, cp_17, t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_21 = a0.f_3.clone();
t_23 = k_std_set_has_996aac9e_u(t_20, t_21, cp_22);
t_24 = a0.f_2.clone();
t_26 = k_strata_types_Resource_eq_ea274497_u(t_24, cp_25.clone());
t_27 = a0.f_2.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_28 = __f0.clone();
r_33 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = cp_25;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_29 = __f0.clone();
r_31 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_30 = __f0.clone();
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_31;
}
__nm_Tstrata_types_Resource::C2 => {
r_33 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_33 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_32 = __f0.clone();
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_34 = ((t_26) | (r_33));
t_35 = ((t_23) & (t_34));
return ((t_19) & (t_35));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_39: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_40: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut v_43: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_44: u8 = 0u8;
let mut r_45: u8 = 0u8;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_45 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_45 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_5.clone();
t_35 = { let __c0 = a2; let __c1 = a0.f_5.clone(); let __c2 = v_1.clone(); let __c3 = t_2.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_39 = { let __c0 = v_1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_40 = a0.f_5.clone();
t_41 = k_strata_kernel_scoped_of_8d431571_u(t_40, v_0);
t_42 = k_std_array_filter_718768e5_u(t_39, t_41);
r_44 = k_std_array_any_e06f10a6_u(t_35, t_42);
}
__nm_Tstrata_types_Resource::C1 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_43 = __f0.clone();
r_44 = 0u8;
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
return r_45;
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_14(mut cp_16: Tstrata_types_RoleId, mut cp_20: Tstrata_types_Action, mut cp_26: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_19: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_23: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_27: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
t_15 = a0.f_1.clone();
t_17 = k_strata_types_RoleId_eq_72a603d0_u(t_15, cp_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_19 = a0.f_3.clone();
t_21 = k_std_set_has_996aac9e_u(t_18, t_19, cp_20);
t_22 = a0.f_2.clone();
t_23 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C1) };
t_24 = k_strata_types_Resource_eq_ea274497_u(t_22, t_23);
t_25 = a0.f_2.clone();
t_27 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_26)) };
t_28 = k_strata_types_Resource_eq_ea274497_u(t_25, t_27);
t_29 = ((t_24) | (t_28));
t_30 = ((t_21) & (t_29));
return ((t_17) & (t_30));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_3(mut cp_4: Tstrata_types_Action, mut cp_8: Tstrata_types_TenantSchema, mut cp_11: Tstrata_types_ObjectTypeId, mut cp_32: Tstd_Map_c09b7cca, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_5: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_6: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_12: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_33: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_34: u8 = 0u8;
t_5 = k_strata_kernel_schema_ObjectAction_of_55de556e(cp_4.clone());
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_13 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_9 = a0.f_1.clone();
t_10 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_8, t_9);
t_12 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_11.clone(), v_6)) };
r_13 = k_std_set_has_81408bc7_u(t_7, t_10, t_12);
}
_ => {
__nm_trap();
}
}
}
t_31 = { let __c0 = a0.f_1.clone(); let __c1 = cp_4; let __c2 = cp_11; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_33 = k_std_map_values_8f64977d(cp_32);
t_34 = k_std_array_any_44989b9c_u(t_31, t_33);
return ((r_13) | (t_34));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_36(mut cp_38: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_37 = a0.f_2.clone();
return k_strata_types_ObjectTypeId_eq_ee014195_u(t_37, cp_38);
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e(mut a0: Tstrata_types_Action) -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_1: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_2: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_3: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut r_4: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}
__nm_Tstrata_types_Action::C1 => {
t_1 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C1) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_1)) };
}
__nm_Tstrata_types_Action::C2 => {
t_2 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C2) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_2)) };
}
__nm_Tstrata_types_Action::C3 => {
t_3 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C3) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_3)) };
}
__nm_Tstrata_types_Action::C4 => {
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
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
let mut t_8: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_9: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_10: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_13: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_14: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_15: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_16: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_17: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_18: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_19: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_20: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_21: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_22: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_23: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_24: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_25: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_26: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_27: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_28: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_29: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_30: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_31: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_32: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_33: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_34: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_35: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_36: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_37: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_38: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
t_0 = Big::S(1i64);
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.schema.TenantSchema.genesis", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
t_2 = Tstrata_types_SchemaVersion { f_0: t_1 };
t_3 = k_std_map_empty_e2f99e6f();
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = Arc::new(Vec::<Tstd_Tuple2_243d0800>::new());
t_6 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_7 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_8 = Tstrata_types_RoleDef { f_0: t_7, f_1: Arc::<str>::from("Everyone") };
t_9 = Tstd_Tuple2_243d0800 { f_0: t_6, f_1: t_8 };
t_10 = { let mut __t = t_5; let __v = t_9; __nm_push("strata.kernel.schema.TenantSchema.genesis", &mut __t, __v); __t };
t_11 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_12 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_13 = Tstrata_types_RoleDef { f_0: t_12, f_1: Arc::<str>::from("Owner") };
t_14 = Tstd_Tuple2_243d0800 { f_0: t_11, f_1: t_13 };
t_15 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.kernel.schema.TenantSchema.genesis", &mut __t, __v); __t };
t_16 = k_std_map_of_entries_180b9938_u(t_4, t_15);
t_17 = Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) };
t_18 = Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) };
t_19 = Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) };
t_20 = k_std_map_empty_a1d39b7e();
t_21 = k_std_map_empty_ab6a9b92();
t_22 = k_std_map_empty_635fc13a();
t_23 = k_std_map_empty_440c0bca();
t_24 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
t_25 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
t_26 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) };
t_27 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) };
t_28 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) };
t_29 = Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) };
t_30 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) };
t_31 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) };
t_32 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) };
t_33 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) };
t_34 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) };
t_35 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
t_36 = Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) };
t_37 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) };
t_38 = Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) };
return Tstrata_types_TenantSchema { f_0: t_2, f_1: t_3, f_2: t_16, f_3: t_17, f_4: t_18, f_5: t_19, f_6: t_20, f_7: t_21, f_8: t_22, f_9: t_23, f_10: t_24, f_11: t_25, f_12: t_26, f_13: t_27, f_14: t_28, f_15: t_29, f_16: t_30, f_17: t_31, f_18: t_32, f_19: t_33, f_20: t_34, f_21: t_35, f_22: t_36, f_23: t_37, f_24: t_38 };
}

pub fn k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-write-platform");
}

pub fn k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-write-team");
}

pub fn k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-write-tenant");
}

pub fn k_strata_kernel_settings_is_setting_change_2af0567c(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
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
let mut v_65: Arc<str> = Arc::<str>::from("");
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
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
v_83 = __f4.clone();
v_84 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0.clone();
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_transition_Draft_new_92826f61_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_rules_Lookup) -> Tstrata_kernel_transition_Draft {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_3 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_4 = a0.f_3.clone();
return Tstrata_kernel_transition_Draft { f_0: a0, f_1: a1, f_2: a2, f_3: t_0, f_4: t_1, f_5: t_2, f_6: t_3, f_7: t_4 };
}

pub fn k_strata_kernel_transition_Draft_reject_11a534ca_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_1: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_3: u8 = 0u8;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_transition_Draft_reject_11a534ca_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_2 = a0.f_6.clone();
x_3 = k_std_array_all_18fb828a_u(t_1, t_2);
t_4 = k_strata_kernel_debug_types_ErrorKind_76831db8(a1.clone());
t_5 = k_strata_kernel_transition_snake_case_e1b9ced2(t_4);
x_6 = __nm_cat(&*(Arc::<str>::from("intent:")), &*(t_5));
if (x_3) != 0 {
t_7 = a0.f_6.clone();
t_8 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_6, a2.clone());
r_9 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.transition.Draft.reject", &mut __t, __v); __t };
} else {
r_9 = a0.f_6.clone();
}
x_10 = r_9;
t_11 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a2);
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_11, x_10);
}

pub fn k_strata_kernel_transition_Draft_reject_11a534ca_u_l_0(mut a0: Tstrata_types_Check) -> u8 {
return a0.f_1.clone();
}

pub fn k_strata_kernel_transition_Draft_require_932cbb15_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Action, mut a2: Tstrata_types_Resource, mut a3: Tstrata_kernel_rules_Subject) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_4: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_8: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_9: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_14: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_15: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_19: u64 = 0u64;
let mut x_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_23: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_33: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_34: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_36: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_37: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_38: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = t_0.f_5.clone();
t_2 = a0.f_1.clone();
x_3 = t_2.f_1.clone();
t_4 = a0.f_1.clone();
x_5 = t_4.f_3.clone();
t_6 = a0.f_0.clone();
t_7 = a0.f_2.clone();
t_8 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_7)) };
x_9 = k_strata_kernel_rules_authorize_needing_68404312_u(t_6, x_1, x_3.clone(), x_5, a1.clone(), a2.clone(), a3, t_8);
t_10 = a0.f_6.clone();
t_11 = x_9.f_1.clone();
x_12 = k_std_array_concat_a022c4f7_u(t_10, t_11);
t_13 = a0.f_0.clone();
t_14 = a0.f_1.clone();
t_15 = a0.f_2.clone();
t_16 = a0.f_3.clone();
t_17 = a0.f_4.clone();
t_18 = a0.f_5.clone();
t_19 = a0.f_7.clone();
x_20 = Tstrata_kernel_transition_Draft { f_0: t_13, f_1: t_14, f_2: t_15, f_3: t_16, f_4: t_17, f_5: t_18, f_6: x_12, f_7: t_19 };
t_21 = x_9.f_0.clone();
if (t_21) != 0 {
t_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_38 = Tstd_Tuple2_3701589a { f_0: t_22, f_1: x_20 };
} else {
t_23 = x_9.f_2.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_24 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_25 = k_strata_kernel_debug_types_Principal_e782b42d(x_3);
t_26 = k_strata_kernel_debug_types_Action_c1269c7d(a1);
t_27 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a2);
t_28 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_27));
t_29 = __nm_cat(&*(t_26), &*(t_28));
t_30 = __nm_cat(&*(Arc::<str>::from(" may not ")), &*(t_29));
t_31 = __nm_cat(&*(t_25), &*(t_30));
t_32 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_20.clone(), t_24, t_31);
t_33 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_32)) };
r_37 = Tstd_Tuple2_3701589a { f_0: t_33, f_1: x_20 };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_rules_insufficient_f1fa08ec(v_34);
t_36 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_35)) };
r_37 = Tstd_Tuple2_3701589a { f_0: t_36, f_1: x_20 };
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

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("team:");
}

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> {
let mut x_0: Big = Big::default();
let mut x_1: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut x_2: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>>> = (Arc::new(|_p0: Tstd_Tuple3_a2a81e51| -> Arc<Vec<Tstd_Tuple5_c2e1e322>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>>>);
let mut t_48: Big = Big::default();
let mut t_49: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_50: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut x_51: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_63: Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment> = (Arc::new(|_p0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>);
let mut t_64: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0.clone());
x_2 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2);
t_47 = { let __c0 = x_0; let __c1 = a1; (Arc::new(move |_a0: Tstd_Tuple3_a2a81e51| -> Arc<Vec<Tstd_Tuple5_c2e1e322>> { k_strata_kernel_transition_assess_changes_d7975aed_u_l_3(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>>>) };
t_48 = Big::S(0i64);
t_49 = Arc::new(Vec::<Tstd_Tuple5_c2e1e322>::new());
t_50 = Tstd_Tuple3_a2a81e51 { f_0: t_48, f_1: a0, f_2: t_49 };
x_51 = (&*(t_47))(t_50);
t_63 = { let __c0 = x_1; let __c1 = x_2; (Arc::new(move |_a0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { k_strata_kernel_transition_assess_changes_d7975aed_u_l_52(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>) };
t_64 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
t_65 = 0u64;
t_66 = (x_51.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.transition.assess_changes");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
{ let __v = (&*(t_63.clone()))(x_51[__nm_ix(t_65)].clone()); __nm_push("strata.kernel.transition.assess_changes", &mut t_64, __v); }
t_65 = (t_65).wrapping_add(1u64);
}
return t_64;
}

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u_l_3(mut cp_4: Big, mut cp_7: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>> {
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_12: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_14: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_15: u8 = 0u8;
let mut x_16: u8 = 0u8;
let mut t_17: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_18: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_20: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_21: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_22: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut x_23: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut t_24: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_25: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut t_26: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_30: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_33: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_34: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_40: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_41: Tstd_Tuple5_c2e1e322 = Tstd_Tuple5_c2e1e322::__nm_zero();
let mut t_42: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_43: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut r_45: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut slf: Arc<dyn Fn(Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>>> = (Arc::new(|_p0: Tstd_Tuple3_a2a81e51| -> Arc<Vec<Tstd_Tuple5_c2e1e322>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>>>);
slf = { let __c0 = cp_4.clone(); let __c1 = cp_7.clone(); (Arc::new(move |_a0: Tstd_Tuple3_a2a81e51| -> Arc<Vec<Tstd_Tuple5_c2e1e322>> { k_strata_kernel_transition_assess_changes_d7975aed_u_l_3(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>>>) };
t_5 = a0.f_0.clone();
t_6 = __nm_ble(cp_4, t_5);
if (t_6) != 0 {
r_46 = a0.f_2.clone();
} else {
t_8 = a0.f_0.clone();
t_9 = __nm_bofu((((cp_7.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.transition.assess_changes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_10 = cp_7[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
t_11 = a0.f_1.clone();
x_12 = k_strata_kernel_dependencies_classify_e5e4b57f_u(x_10.clone(), t_11);
t_13 = a0.f_1.clone();
x_14 = k_strata_kernel_dependencies_footprint_f71459f1_u(x_10.clone(), t_13);
{ let __nm_s = x_12.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_15 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_15 = 1u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
if (x_16) != 0 {
t_17 = a0.f_1.clone();
t_18 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(t_17);
t_19 = a0.f_1.clone();
t_20 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(t_19);
t_21 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(x_14.clone(), t_18, t_20);
r_22 = Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C1(t_21)) };
} else {
r_22 = Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) };
}
x_23 = r_22;
if (x_16) != 0 {
t_24 = a0.f_1.clone();
t_25 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(x_10.clone(), t_24);
t_26 = t_25.f_0.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_27 = __f0.clone();
r_29 = v_27;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_28 = __f0.clone();
r_29 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
} else {
r_30 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}
x_31 = r_30;
t_32 = a0.f_1.clone();
x_33 = k_strata_kernel_transition_apply_change_fec3a354_u(t_32, x_10);
t_34 = x_33.f_0.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_35 = __f0.clone();
t_36 = a0.f_0.clone();
t_37 = Big::S(1i64);
t_38 = __nm_badd(t_36, t_37);
t_39 = x_33.f_1.clone();
t_40 = a0.f_2.clone();
t_41 = Tstd_Tuple5_c2e1e322 { f_0: v_35, f_1: x_12, f_2: x_14, f_3: x_23, f_4: x_31 };
t_42 = { let mut __t = t_40; let __v = t_41; __nm_push("strata.kernel.transition.assess_changes", &mut __t, __v); __t };
t_43 = Tstd_Tuple3_a2a81e51 { f_0: t_38, f_1: t_39, f_2: t_42 };
r_45 = (&*(slf))(t_43);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_44 = __f0.clone();
r_45 = a0.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
return r_46;
}

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u_l_52(mut cp_59: Tstrata_kernel_dependencies_DependencyGraph, mut cp_60: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment {
let mut t_53: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_57: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut t_58: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_61: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_62: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_53 = a0.f_2.clone();
t_54 = a0.f_4.clone();
t_55 = a0.f_0.clone();
t_56 = a0.f_1.clone();
t_57 = a0.f_3.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_feeb1bd6::C0 => {
t_58 = a0.f_2.clone();
r_62 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(t_58, cp_59, cp_60);
}
__nm_Tstd_Option_feeb1bd6::C1(__f0) => {
v_61 = __f0.clone();
r_62 = v_61;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_dependencies_Assessment { f_0: t_53, f_1: t_54, f_2: t_55, f_3: t_56, f_4: r_62 };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_187(mut cp_188: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
return k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(cp_188, a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_194(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_209(mut cp_210: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
return k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(cp_210, a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_216(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_286(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_304(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_462(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_629(mut cp_630: Tstrata_types_FieldId, mut a0: Tstrata_types_Record) -> Tstrata_types_Value {
return k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_630);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_682(mut a0: Arc<str>) -> Tstrata_types_Check {
return k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("schema:change"), a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_702(mut a0: Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4 {
let mut t_703: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_704: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_703 = a0.f_0.clone();
t_704 = a0.f_1.clone();
return Tstd_Tuple2_da862ef4 { f_0: t_703, f_1: t_704 };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u(mut a0: Tstrata_types_Context, mut a1: Arc<str>, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_738e0f60 {
let mut x_0: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_8: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_17: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_22: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_26: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_32: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_35: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_41: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_44: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut r_45: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_46: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
x_0 = Tstrata_types_StateRevision { f_0: 1u64 };
t_1 = a0.f_1.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_3 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_3 = 1u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0.clone();
r_3 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_5 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_6 = Tstrata_types_Check { f_0: Arc::<str>::from("policy:builtin_system"), f_1: 0u8, f_2: Arc::<str>::from("CreateTenant") };
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_8 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_9 = Tstrata_types_DomainError { f_0: t_4, f_1: Arc::<str>::from("only the system creates tenants"), f_2: t_7, f_3: t_8 };
r_46 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_9)) };
} else {
t_10 = k_std_str_trim_f3b21b62(a1.clone());
t_11 = __nm_bofu(((__nm_sblen(&*(t_10))) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
t_14 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_15 = k_strata_kernel_transition_refuse_021db25a_u(t_14, Arc::<str>::from("intent:tenant_has_name"), Arc::<str>::from("a tenant needs a name"));
r_45 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_15)) };
} else {
t_16 = a0.f_0.clone();
t_17 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
t_18 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_19 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C0(a1.clone())) };
t_20 = { let mut __t = t_18; let __v = t_19; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_21 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512(0u8);
t_22 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_21)) };
t_23 = { let mut __t = t_20; let __v = t_22; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_24 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_25 = k_std_set_singleton_da42c43d(t_24);
t_26 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a2, t_25)) };
t_27 = { let mut __t = t_23; let __v = t_26; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_28 = Tstrata_types_StateDelta { f_0: t_16, f_1: t_17, f_2: x_0.clone(), f_3: 1u64, f_4: 1u64, f_5: t_27 };
t_29 = Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
t_30 = a0.f_0.clone();
t_31 = a0.f_3.clone();
t_32 = a0.f_1.clone();
t_33 = a0.f_4.clone();
t_34 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C0(a1)) };
t_35 = Tstrata_types_DomainEvent { f_0: t_30, f_1: 1u64, f_2: x_0, f_3: t_31, f_4: t_32, f_5: t_33, f_6: t_34 };
t_36 = { let mut __t = t_29; let __v = t_35; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_37 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_38 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(1u64)) };
t_39 = { let mut __t = t_37; let __v = t_38; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_40 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_41 = Tstrata_types_Check { f_0: Arc::<str>::from("policy:builtin_system"), f_1: 1u8, f_2: Arc::<str>::from("CreateTenant") };
t_42 = { let mut __t = t_40; let __v = t_41; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_43 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) };
t_44 = Tstrata_types_TransitionResult { f_0: t_28, f_1: t_36, f_2: t_39, f_3: t_42, f_4: t_43 };
r_45 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_44)) };
}
r_46 = r_45;
}
return r_46;
}

pub fn k_strata_kernel_transition_needs_dd0853ce_u(mut a0: Tstd_Option_7beab53f, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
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
let mut t_24: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_25: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_26: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_36: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_37: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_40: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_43: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_44: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_46: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_50: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_55: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_56: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_58: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_59: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_60: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_63: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_64: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_65: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_66: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_68: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_69: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_70: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_71: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_73: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_79: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_80: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_83: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_84: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_85: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_86: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_87: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_88: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_90: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_91: Arc<str> = Arc::<str>::from("");
let mut v_92: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_93: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_94: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_97: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_100: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_101: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_102: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_103: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_104: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_105: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_107: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_108: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_109: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_110: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_111: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_112: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_113: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_114: u64 = 0u64;
let mut t_115: u64 = 0u64;
let mut t_117: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_120: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_121: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_124: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_126: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_127: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_128: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_129: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_130: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_131: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut t_135: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_136: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_138: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_140: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_141: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_142: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_143: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_144: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_145: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_146: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_147: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_148: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_150: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_151: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_152: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_153: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_154: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_155: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_156: u64 = 0u64;
let mut v_157: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_158: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_161: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_162: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_163: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_164: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_166: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_167: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_168: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_169: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_170: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_171: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_172: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_173: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_174: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_175: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_176: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_179: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_180: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_181: Big = Big::default();
let mut t_182: u32 = 0u32;
let mut t_183: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_184: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_185: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_186: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_187: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_188: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_189: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_190: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_191: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_193: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_194: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_195: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_196: u64 = 0u64;
let mut v_197: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_198: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_199: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_200: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_201: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_202: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_203: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_204: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_205: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_206: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_207: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_208: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_210: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_211: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
r_211 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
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
t_6 = t_11.f_1.clone();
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
t_24 = v_0.f_1.clone();
t_25 = k_std_map_get_72d7be2b_u(t_23, t_24, t_17.clone());
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_41 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_2.clone();
t_28 = k_std_map_values_e3472a93(t_27);
t_29 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = t_31.f_2.clone();
t_36 = k_strata_kernel_types_FieldType_ref_target_01044950(t_35);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_40 = t_30;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_37 = __f0.clone();
t_38 = v_37.f_0.clone();
t_39 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_38)) };
r_40 = { let mut __t = t_30; let __v = t_39; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_30 = r_40;
t_32 = (t_32).wrapping_add(1u64);
}
r_41 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_43 = x_12.f_1.clone();
t_44 = k_std_map_get_72d7be2b_u(t_42, t_43, t_17.clone());
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_60 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_45 = __f0.clone();
t_46 = v_45.f_2.clone();
t_47 = k_std_map_values_e3472a93(t_46);
t_48 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
t_54 = t_50.f_2.clone();
t_55 = k_strata_kernel_types_FieldType_ref_target_01044950(t_54);
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_59 = t_49;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_56 = __f0.clone();
t_57 = v_56.f_0.clone();
t_58 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_57)) };
r_59 = { let mut __t = t_49; let __v = t_58; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_49 = r_59;
t_51 = (t_51).wrapping_add(1u64);
}
r_60 = t_49;
}
_ => {
__nm_trap();
}
}
}
t_61 = k_std_array_concat_9cd32787_u(r_41, r_60);
t_62 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_17)) };
t_63 = { let mut __t = t_61; let __v = t_62; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
t_64 = k_std_set_of_array_e6506419_u(t_22, t_63);
t_16 = k_std_set_union_14dbc0a2_u(t_21, t_16, t_64);
t_18 = (t_18).wrapping_add(1u64);
}
x_65 = t_16;
t_66 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_67 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_68 = k_strata_kernel_ledger_schema_change_needs_d698a0c7(v_3.clone());
t_69 = k_std_set_of_array_e6506419_u(t_67, t_68);
x_70 = k_std_set_union_14dbc0a2_u(t_66, x_65, t_69);
x_71 = k_strata_kernel_summary_schema_change_need_46481072_u(v_0, x_12, x_70);
r_210 = k_strata_kernel_object_meta_removal_needs_b74e1e80_u(v_3, x_71);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
v_77 = __f3.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_93 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_94 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
t_97 = k_std_set_empty_e303dcfe();
r_210 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_0, t_97, v_95, v_96);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
v_100 = __f2.clone();
v_101 = __f3.clone();
t_102 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_103 = k_std_set_empty_e303dcfe();
t_104 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_98.clone(), v_99.clone())) };
x_105 = k_std_set_insert_cc1161f9_u(t_102, t_103, t_104);
t_106 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_107 = k_std_set_empty_e303dcfe();
t_108 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_98.clone(), v_99.clone())) };
t_109 = k_std_set_insert_cc1161f9_u(t_106, t_107, t_108);
x_110 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_0.clone(), t_109, v_98.clone(), v_100);
t_111 = k_strata_kernel_computed_dependents_75365040_u(v_0, v_98);
t_112 = x_110;
t_114 = 0u64;
t_115 = (t_111.len() as u64);
'l_L_116: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_114) >= (t_115)) as u8)) != 0 {
break 'l_L_116;
} else {
}
t_113 = t_111[__nm_ix(t_114)].clone();
t_117 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_118 = t_113.f_0.clone();
t_119 = t_113.f_1.clone();
t_120 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_99.clone())) };
t_121 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_118, t_119, t_120)) };
t_112 = k_std_set_insert_cc1161f9_u(t_117, t_112, t_121);
t_114 = (t_114).wrapping_add(1u64);
}
r_210 = t_112;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
v_124 = __f2.clone();
t_125 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_126 = k_std_set_empty_e303dcfe();
t_127 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_122.clone(), v_123.clone())) };
x_128 = k_std_set_insert_cc1161f9_u(t_125, t_126, t_127);
t_129 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(v_0, v_122);
t_130 = x_128;
t_132 = 0u64;
t_133 = (t_129.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = t_129[__nm_ix(t_132)].clone();
t_135 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_136 = t_131.f_0.clone();
t_137 = t_136.f_0.clone();
t_138 = t_131.f_1.clone();
t_139 = t_138.f_0.clone();
t_140 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_123.clone())) };
t_141 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_137, t_139, t_140)) };
t_130 = k_std_set_insert_cc1161f9_u(t_135, t_130, t_141);
t_132 = (t_132).wrapping_add(1u64);
}
r_210 = t_130;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_142 = __f0.clone();
v_143 = __f1.clone();
v_144 = __f2.clone();
v_145 = __f3.clone();
v_146 = __f4.clone();
t_147 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_148 = k_std_set_empty_e303dcfe();
t_149 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_150 = k_strata_kernel_erasure_needs_89af55e5_u(v_0, a1);
t_151 = k_std_set_of_array_e6506419_u(t_149, t_150);
r_210 = k_std_set_union_14dbc0a2_u(t_147, t_148, t_151);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
v_155 = __f3.clone();
v_156 = __f4.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
v_159 = __f2.clone();
t_160 = k_std_set_empty_e303dcfe();
r_210 = k_strata_kernel_operations_needs_ab004dea_u(v_0, v_157, v_158, t_160);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_161 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_162 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
t_165 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_166 = k_std_set_empty_e303dcfe();
t_167 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_168 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_163, v_164);
t_169 = k_std_set_of_array_e6506419_u(t_167, t_168);
r_210 = k_std_set_union_14dbc0a2_u(t_165, t_166, t_169);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_170 = __f0.clone();
v_171 = __f1.clone();
t_172 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_173 = k_std_set_empty_e303dcfe();
t_174 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_175 = k_strata_kernel_retention_needs_28aea3e9_u(v_0, a1);
t_176 = k_std_set_of_array_e6506419_u(t_174, t_175);
r_210 = k_std_set_union_14dbc0a2_u(t_172, t_173, t_176);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
t_179 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_180 = k_std_set_empty_e303dcfe();
t_181 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_181.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_181.clone())))) != 0 {
__nm_fail("strata.kernel.transition.needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_182 = ((__nm_btos(t_181)) as u32);
t_183 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(v_177, v_178, t_182)) };
r_210 = k_std_set_insert_cc1161f9_u(t_179, t_180, t_183);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
v_186 = __f2.clone();
t_187 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_188 = k_std_set_empty_e303dcfe();
t_189 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_190 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_0)) };
t_191 = k_strata_kernel_holds_intent_of_c57e0e9d(v_184);
t_192 = k_strata_kernel_transition_needs_dd0853ce_u(t_190, t_191);
t_193 = k_std_set_of_array_e6506419_u(t_189, t_192);
r_210 = k_std_set_union_14dbc0a2_u(t_187, t_188, t_193);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_194 = __f0.clone();
v_195 = __f1.clone();
v_196 = __f2.clone();
v_197 = __f3.clone();
t_198 = k_strata_kernel_holds_needs_of_f44f386c_u(v_0.clone(), v_194);
{ let __nm_s = t_198;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_206 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_199 = __f0.clone();
t_200 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_201 = k_std_set_empty_e303dcfe();
t_202 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_203 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_0)) };
t_204 = k_strata_kernel_transition_needs_dd0853ce_u(t_203, v_199);
t_205 = k_std_set_of_array_e6506419_u(t_202, t_204);
r_206 = k_std_set_union_14dbc0a2_u(t_200, t_201, t_205);
}
_ => {
__nm_trap();
}
}
}
r_210 = r_206;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
v_209 = __f2.clone();
r_210 = k_std_set_empty_e303dcfe();
}
_ => {
__nm_trap();
}
}
}
r_211 = k_std_set_elements_51b64cf8(r_210);
}
_ => {
__nm_trap();
}
}
}
return r_211;
}

pub fn k_strata_kernel_transition_refuse_021db25a_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Tstrata_types_Check { f_0: a1, f_1: 0u8, f_2: a2.clone() };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.transition.refuse", &mut __t, __v); __t };
t_3 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
return Tstrata_types_DomainError { f_0: a0, f_1: a2, f_2: t_2, f_3: t_3 };
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut v_0: Arc<str> = Arc::<str>::from("");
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
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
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
let mut v_49: Arc<str> = Arc::<str>::from("");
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
let mut t_70: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_71: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_72: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_73: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut r_76: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_78: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut r_79: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_81: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_82: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_83: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: u8 = 0u8;
let mut r_90: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_91: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_92: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_93: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_94: Tstd_Option_a1cfebd0 = Tstd_Option_a1cfebd0::__nm_zero();
let mut v_95: Tstrata_types_SessionId = Tstrata_types_SessionId::__nm_zero();
let mut r_96: u8 = 0u8;
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_102: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_103: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_1)) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_5)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_7)) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_20)) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
v_41 = __f4.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
v_46 = __f4.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
v_64 = __f3.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
t_70 = a1.f_1.clone();
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_72 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_72 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_71 = __f0.clone();
r_72 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_76 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_74 = __f0.clone();
t_75 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
r_76 = { let mut __t = t_75; let __v = v_74; __nm_push("strata.kernel.transition.refuse_reserved_principals", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_73;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_79 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_77 = __f0.clone();
t_78 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
r_79 = { let mut __t = t_78; let __v = v_77; __nm_push("strata.kernel.transition.refuse_reserved_principals", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_80 = k_std_array_concat_14a561e9_u(r_76, r_79);
t_81 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_82 = t_81;
t_84 = 0u64;
t_85 = (t_80.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.transition.refuse_reserved_principals");
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = t_80[__nm_ix(t_84)].clone();
{ let __nm_s = t_82.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_87 = t_83.f_0.clone();
t_88 = k_strata_kernel_transition_TEAM_PREFIX_5c459d22(0u8);
t_89 = k_std_str_starts_with_27c40306_u(t_87, t_88);
if (t_89) != 0 {
r_90 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_83)) };
} else {
r_90 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
r_92 = r_90;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_91 = __f0.clone();
r_92 = t_82;
}
_ => {
__nm_trap();
}
}
}
t_82 = r_92;
t_84 = (t_84).wrapping_add(1u64);
}
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_93 = a1.f_1.clone();
t_94 = a1.f_2.clone();
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_a1cfebd0::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Option_a1cfebd0::C1(__f0) => {
v_95 = __f0.clone();
r_96 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_97 = k_strata_kernel_automation_reserved_proble_c2a92e75_u(x_69, t_93, r_96);
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_101 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_98 = __f0.clone();
t_99 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_100 = k_strata_kernel_transition_refuse_021db25a_u(t_99, Arc::<str>::from("principal:id_is_not_reserved"), v_98);
r_101 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_101;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_102 = __f0.clone();
t_103 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_104 = v_102.f_0.clone();
t_105 = k_strata_kernel_transition_TEAM_PREFIX_5c459d22(0u8);
t_106 = __nm_cat(&*(Arc::<str>::from(" starts with the reserved prefix ")), &*(t_105));
t_107 = __nm_cat(&*(t_104), &*(t_106));
t_108 = __nm_cat(&*(Arc::<str>::from("the principal id ")), &*(t_107));
t_109 = k_strata_kernel_transition_refuse_021db25a_u(t_103, Arc::<str>::from("principal:id_is_not_reserved"), t_108);
r_110 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_109)) };
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_0(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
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
let mut v_66: Arc<str> = Arc::<str>::from("");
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
let mut v_86: Arc<str> = Arc::<str>::from("");
let mut v_87: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut v_89: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_90: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_91: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_92: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_93: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
v_8 = __f3.clone();
v_9 = __f4.clone();
v_10 = __f5.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_17 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_20 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_21 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_22 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_23 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_24 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_25 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_26 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_27 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_28 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_29 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_30 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_31 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_32 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_33 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_38 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_39 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_40 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_41 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_42 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_43 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_44 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_45 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_48 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_51 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_54 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_57 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_60 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_61 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_62 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_63 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_64 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_65 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_66 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_67 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_68 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_71 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_72 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
v_75 = __f2.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
v_79 = __f3.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
v_83 = __f3.clone();
v_84 = __f4.clone();
v_85 = __f5.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_88 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_89 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_90 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_91 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_92 = __f0.clone();
r_93 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_101(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_settings_is_setting_change_2af0567c(a0);
}

pub fn k_strata_kernel_transition_snake_case_e1b9ced2(mut a0: Arc<str>) -> Arc<str> {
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
t_1 = Arc::new(Vec::<Big>::new());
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

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstrata_types_Context) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_2: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_3: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_117: Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>);
let mut t_118: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_119: u64 = 0u64;
let mut t_120: u64 = 0u64;
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_2 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_2 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
r_2 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_1)) };
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_117 = { let __c0 = x_3; let __c1 = a1.f_3.clone(); (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> Tstrata_types_SchemaChange { k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_l_4(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>) };
t_118 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_119 = 0u64;
t_120 = (a0.len() as u64);
'l_L_121: loop {
__nm_tick("strata.kernel.triggers.stamp_definitions");
if ((((t_119) >= (t_120)) as u8)) != 0 {
break 'l_L_121;
} else {
}
{ let __v = (&*(t_117.clone()))(a0[__nm_ix(t_119)].clone()); __nm_push("strata.kernel.triggers.stamp_definitions", &mut t_118, __v); }
t_119 = (t_119).wrapping_add(1u64);
}
return t_118;
}

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_l_4(mut cp_38: Tstd_Option_1e1b3699, mut cp_39: Tstrata_types_Timestamp, mut a0: Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange {
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_21: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_24: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_25: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_26: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_27: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_28: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_29: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_30: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_31: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_32: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_33: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_34: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_35: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_36: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_37: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_40: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_41: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_42: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_43: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_44: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_47: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_48: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_49: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_50: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_51: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_52: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_53: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_54: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_55: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_56: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_62: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_63: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_64: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_65: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_66: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_67: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_68: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: u8 = 0u8;
let mut v_83: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_84: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_85: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_86: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_87: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_88: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_91: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_109: Arc<str> = Arc::<str>::from("");
let mut v_110: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut v_112: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_113: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_114: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_115: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_116: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
v_13 = __f4.clone();
v_14 = __f5.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_21 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_24 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_25 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_26 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_27 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_28 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_29 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_30 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_31 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_0.clone();
t_34 = v_32.f_1.clone();
t_35 = v_32.f_2.clone();
t_36 = v_32.f_3.clone();
t_37 = v_32.f_4.clone();
t_40 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(cp_39)) };
t_41 = Tstrata_types_TriggerDef { f_0: t_33, f_1: t_34, f_2: t_35, f_3: t_36, f_4: t_37, f_5: cp_38, f_6: t_40 };
r_116 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_41)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_42 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_43 = __f0.clone();
t_44 = v_43.f_0.clone();
t_45 = v_43.f_1.clone();
t_46 = v_43.f_2.clone();
t_47 = v_43.f_3.clone();
t_48 = v_43.f_4.clone();
t_49 = v_43.f_5.clone();
t_50 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(cp_39)) };
t_51 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) };
t_52 = v_43.f_9.clone();
t_53 = Tstrata_types_AutomationDef { f_0: t_44, f_1: t_45, f_2: t_46, f_3: t_47, f_4: t_48, f_5: t_49, f_6: cp_38, f_7: t_50, f_8: t_51, f_9: t_52 };
r_116 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_53)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_54 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_55 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_56 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_62 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_63 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_64 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_65 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_66 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_67 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_68 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_71 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_74 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_77 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_80 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_83 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_84 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_85 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_86 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_87 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_88 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_89 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_90 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_91 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_94 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_95 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
v_98 = __f2.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
v_102 = __f3.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
v_106 = __f3.clone();
v_107 = __f4.clone();
v_108 = __f5.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_111 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_112 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_113 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_114 = __f0.clone();
r_116 = a0;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_115 = __f0.clone();
r_116 = a0;
}
_ => {
__nm_trap();
}
}
}
return r_116;
}

