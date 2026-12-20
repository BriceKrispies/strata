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
use nmkp_strata_kernel_approvals::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_canon::*;
use nmkp_strata_kernel_capabilities::*;
use nmkp_strata_kernel_debug_cyc_1::*;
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
pub struct Tstd_Map_3fb0a56e {
pub f_0: Arc<Vec<Tstd_Tuple2_295394a8>>,
}

impl Tstd_Map_3fb0a56e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_8da33cbf {
pub f_0: Arc<Vec<Tstd_Tuple2_a62a73c8>>,
}

impl Tstd_Map_8da33cbf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_8da33cbf { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_e838bb02 {
pub f_0: Arc<Vec<Tstd_Tuple2_adeac801>>,
}

impl Tstd_Map_e838bb02 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_e838bb02 { f_0: Arc::new(Vec::new()) } }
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
pub enum __nm_Tstd_Option_0802e22f {
C0,
C1(Tstrata_kernel_summary_Declared),
}
#[derive(Clone)]
pub struct Tstd_Option_0802e22f { pub v: Arc<__nm_Tstd_Option_0802e22f> }

impl Tstd_Option_0802e22f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_6a090b69 {
C0,
C1(Arc<Vec<Tstrata_kernel_aggregates_Row>>),
}
#[derive(Clone)]
pub struct Tstd_Option_6a090b69 { pub v: Arc<__nm_Tstd_Option_6a090b69> }

impl Tstd_Option_6a090b69 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C0) } }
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
pub struct Tstd_Tuple2_a62a73c8 {
pub f_0: Arc<Vec<Tstd_Tuple2_07de8b64>>,
pub f_1: Arc<Vec<Tstrata_kernel_aggregates_Row>>,
}

impl Tstd_Tuple2_a62a73c8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a62a73c8 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_adeac801 {
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_summary_Declared,
}

impl Tstd_Tuple2_adeac801 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_adeac801 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } } }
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
pub struct Tstrata_kernel_aggregates_Row {
pub f_0: Tstrata_types_RecordId,
pub f_1: Arc<Vec<Arc<Vec<Tstd_Tuple2_07de8b64>>>>,
pub f_2: Tstd_Option_c822ccc5,
}

impl Tstrata_kernel_aggregates_Row {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_aggregates_Row { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Arc::new(Vec::new()), f_2: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) } }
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
pub struct Tstrata_kernel_summary_Acc {
pub f_0: i128,
pub f_1: i128,
pub f_2: i128,
pub f_3: Tstd_Map_787012b6,
}

impl Tstrata_kernel_summary_Acc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Acc { f_0: 0i128, f_1: 0i128, f_2: 0i128, f_3: Tstd_Map_787012b6 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_summary_Declared {
pub f_0: Tstrata_types_QueryDef,
pub f_1: Tstrata_types_AggregateDef,
pub f_2: Tstrata_types_SummaryDecl,
}

impl Tstrata_kernel_summary_Declared {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } }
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

pub fn k_std_array_bsearch_1d853553_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_b831b94c_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_4d5a2c94_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>, mut a2: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a3: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_9ed2e08e_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_bsearch_go_9ed2e08e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>, mut a2: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a3: Arc<Vec<Tstd_Tuple2_07de8b64>>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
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

pub fn k_std_array_bsearch_go_b831b94c_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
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

pub fn k_std_array_concat_224a322d_u(mut a0: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a1: Arc<Vec<Tstd_Tuple2_adeac801>>) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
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

pub fn k_std_array_concat_df6ec246_u(mut a0: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a1: Arc<Vec<Tstd_Tuple2_a62a73c8>>) -> Arc<Vec<Tstd_Tuple2_a62a73c8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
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

pub fn k_std_array_insert_at_1285e1b4_u(mut a0: Arc<Vec<Tstd_Tuple2_a62a73c8>>, mut a1: Big, mut a2: Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_a62a73c8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_df6ec246_u(t_3, t_7);
}

pub fn k_std_array_insert_at_8541543f_u(mut a0: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a1: Big, mut a2: Tstd_Tuple2_adeac801) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_224a322d_u(t_3, t_7);
}

pub fn k_std_fst_0cc6cba2(mut a0: Tstd_Tuple2_adeac801) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_std_fst_16c2b486(mut a0: Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>> {
return a0.f_0.clone();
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

fn k_std_map_empty_5253eb1d__nm_init() -> Tstd_Map_e838bb02 {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_adeac801>::new());
return Tstd_Map_e838bb02 { f_0: t_0 };
}

pub fn k_std_map_empty_5253eb1d() -> Tstd_Map_e838bb02 {
thread_local! { static __NM_C: Tstd_Map_e838bb02 = k_std_map_empty_5253eb1d__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_c8f857b8__nm_init() -> Tstd_Map_8da33cbf {
let mut t_0: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a62a73c8>::new());
return Tstd_Map_8da33cbf { f_0: t_0 };
}

pub fn k_std_map_empty_c8f857b8() -> Tstd_Map_8da33cbf {
thread_local! { static __NM_C: Tstd_Map_8da33cbf = k_std_map_empty_c8f857b8__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_0733fae9(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_d69e4caf(mut a0: Tstd_Map_8da33cbf) -> Arc<Vec<Tstd_Tuple2_a62a73c8>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_ea108baa(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_3eba894e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Option_6a090b69 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut r_7: Tstd_Option_6a090b69 = Tstd_Option_6a090b69::__nm_zero();
x_0 = k_std_map_search_7aa4ee6e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_d69e4caf(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C1(t_6)) };
} else {
r_7 = Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C0) };
}
return r_7;
}

pub fn k_std_map_get_fde456ee_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<str>) -> Tstd_Option_0802e22f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_6: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut r_7: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
x_0 = k_std_map_search_a86fbae0_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_0733fae9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C1(t_6)) };
} else {
r_7 = Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C0) };
}
return r_7;
}

pub fn k_std_map_has_0415908f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_da43d36e_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_254e1cdc_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>, mut a3: Arc<Vec<Tstrata_kernel_aggregates_Row>>) -> Tstd_Map_8da33cbf {
let mut x_0: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_d69e4caf(a1.clone());
x_1 = k_std_map_search_7aa4ee6e_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_a62a73c8 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_a62a73c8 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_1285e1b4_u(x_0, t_8, t_9);
}
return Tstd_Map_8da33cbf { f_0: r_10 };
}

pub fn k_std_map_insert_72ef31d5_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<str>, mut a3: Tstrata_kernel_summary_Declared) -> Tstd_Map_e838bb02 {
let mut x_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_0733fae9(a1.clone());
x_1 = k_std_map_search_a86fbae0_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_adeac801 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_adeac801 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_8541543f_u(x_0, t_8, t_9);
}
return Tstd_Map_e838bb02 { f_0: r_10 };
}

pub fn k_std_map_search_7aa4ee6e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_a62a73c8| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { k_std_fst_16c2b486(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>) };
t_1 = k_std_map_entries_d69e4caf(a1);
return k_std_array_bsearch_4d5a2c94_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_a86fbae0_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<str> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<str>>) };
t_1 = k_std_map_entries_0733fae9(a1);
return k_std_array_bsearch_1d853553_u(a0, t_0, t_1, a2);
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

pub fn k_std_set_elements_1e0e2f82(mut a0: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return a0.f_0.clone();
}

pub fn k_std_set_size_103f45ab(mut a0: Tstd_Set_af8caed9) -> Big {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_1e0e2f82(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<str> = Arc::<str>::from("");
t_0 = Arc::new(Vec::<Arc<str>>::new());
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

pub fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("agent-approve");
}

pub fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("agent:");
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_284063f7 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_24: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_30: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_31: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_36: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_39: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_40: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_47: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_49: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
x_0 = k_strata_kernel_agents_roles_held_72ca4d00_u(a0, a1.clone(), a2);
t_1 = a1.f_6.clone();
t_2 = k_std_map_values_8f64977d(t_1);
t_3 = k_std_set_elements_7ed4fff1(x_0.clone());
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_6 = k_std_set_has_4580e789_u(t_4, x_0.clone(), t_5);
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_std_set_empty_f00da84b();
r_9 = k_std_set_insert_9d1a40e7_u(t_7, t_8, Arc::<str>::from("the owner role"));
} else {
r_9 = k_std_set_empty_f00da84b();
}
t_10 = r_9;
t_12 = 0u64;
t_13 = (t_3.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_3[__nm_ix(t_12)].clone();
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
t_24 = { let __c0 = t_18.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_agents_admin_powers_9aa32daf_u_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_25 = k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(0u8);
t_26 = k_std_array_any_2cbde623_u(t_24, t_25);
if (t_26) != 0 {
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(t_18));
r_29 = k_std_set_insert_9d1a40e7_u(t_27, t_17, t_28);
} else {
r_29 = t_17;
}
t_17 = r_29;
t_19 = (t_19).wrapping_add(1u64);
}
t_10 = t_17;
t_12 = (t_12).wrapping_add(1u64);
}
t_30 = t_10;
t_32 = 0u64;
t_33 = (t_2.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_2[__nm_ix(t_32)].clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_36 = t_31.f_1.clone();
t_37 = k_std_set_has_4580e789_u(t_35, x_0.clone(), t_36);
t_38 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_39 = t_31.f_3.clone();
t_40 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_41 = k_std_set_has_996aac9e_u(t_38, t_39, t_40);
t_42 = ((t_37) & (t_41));
if (t_42) != 0 {
t_43 = t_31.f_2.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_44 = __f0.clone();
r_48 = t_30;
}
__nm_Tstrata_types_Resource::C1 => {
r_48 = t_30;
}
__nm_Tstrata_types_Resource::C2 => {
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_45, t_30, Arc::<str>::from("manage the schema"));
}
__nm_Tstrata_types_Resource::C3 => {
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_46, t_30, Arc::<str>::from("manage members"));
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_47 = __f0.clone();
r_48 = t_30;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
} else {
r_49 = t_30;
}
t_30 = r_49;
t_32 = (t_32).wrapping_add(1u64);
}
return t_30;
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_l_22(mut cp_23: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_23));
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

pub fn k_strata_kernel_agents_may_invoke_d72525f1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_0: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
t_0 = a2.f_3.clone();
t_1 = t_0.f_0.clone();
t_2 = Big::S(0i64);
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = t_0.f_1.clone();
t_5 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a1);
t_6 = k_std_set_inter_a80d9909_u(t_3, t_4, t_5);
t_7 = k_std_set_size_906a4d9b(t_6);
t_8 = __nm_blt(t_2, t_7);
return ((t_1) | (t_8));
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

pub fn k_strata_kernel_agents_roles_held_72ca4d00_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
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
t_8 = t_3.f_1.clone();
t_2 = k_std_set_insert_d807bca6_u(t_7, t_2, t_8);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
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

pub fn k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("group-bound-exceeded");
}

pub fn k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("scan-bound-exceeded");
}

pub fn k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("sum-overflow");
}

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_AggregateDef>> {
let mut t_0: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_2: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
t_0 = a0.f_6.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut t_0: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = a0.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_aggregates_dependencies_15d4c558_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstd_Option_0035ef32 {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut x_2: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_3: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_6: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_7: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_14: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_15: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_16: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_17: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_18: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_19: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
let mut r_20: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = a0.f_8.clone();
x_2 = k_std_map_get_44a7418e_u(t_0, t_1, a1);
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_20 = Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_3.clone());
t_5 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.aggregates.dependencies");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_11 = t_7.f_0.clone();
t_12 = k_strata_types_AggregateId_eq_ff20ac64_u(t_11, a2.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_7)) };
} else {
r_13 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_15 = r_13;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_14 = __f0.clone();
r_15 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_15;
t_8 = (t_8).wrapping_add(1u64);
}
x_16 = t_6;
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_19 = Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C0) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_aggregates_depends_on_e19dde97_u(a0, v_3, v_17);
r_19 = Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Set_ea0251ef {
let mut x_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_2: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_6: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_126: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>);
let mut t_127: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_128: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_129: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_131: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_133: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_136: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_138: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_140: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_141: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_143: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_144: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_145: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_148: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_149: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_150: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_151: u64 = 0u64;
let mut t_152: u64 = 0u64;
let mut t_154: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_156: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_157: u8 = 0u8;
let mut t_158: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_159: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_160: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_164: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_166: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_167: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_168: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_170: u64 = 0u64;
let mut t_171: u64 = 0u64;
let mut t_173: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_174: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_175: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_176: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_177: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_178: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_179: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_180: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_181: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
x_0 = a1.f_1.clone();
x_1 = a0.f_1.clone();
x_2 = k_std_set_singleton_d1d78338(x_0.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_72d7be2b_u(t_3, x_1, x_0.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_181 = x_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
x_6 = v_5.f_2.clone();
x_126 = { let __c0 = x_6.clone(); (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>) };
t_127 = k_strata_kernel_aggregates_declared_of_bb9a615b(a1.clone());
t_128 = a2.f_2.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_131 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_129 = __f0.clone();
t_130 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_131 = { let mut __t = t_130; let __v = v_129; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_132 = k_std_array_concat_02eb6597_u(t_127, r_131);
t_133 = a2.f_3.clone();
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_136 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_134 = __f0.clone();
t_135 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_136 = { let mut __t = t_135; let __v = v_134; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_137 = k_std_array_concat_02eb6597_u(t_132, r_136);
t_138 = a2.f_4.clone();
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_141 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_139 = __f0.clone();
t_140 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_141 = { let mut __t = t_140; let __v = v_139; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_142 = k_std_array_concat_02eb6597_u(t_137, r_141);
t_143 = a0.f_6.clone();
t_144 = k_std_map_values_8f64977d(t_143);
t_145 = a1.f_2.clone();
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_148 = x_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_146 = __f0.clone();
t_147 = (&*(x_126.clone()))(v_146);
r_148 = (&*(t_147))(x_2);
}
_ => {
__nm_trap();
}
}
}
t_149 = r_148;
t_151 = 0u64;
t_152 = (t_144.len() as u64);
'l_L_153: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_151) >= (t_152)) as u8)) != 0 {
break 'l_L_153;
} else {
}
t_150 = t_144[__nm_ix(t_151)].clone();
t_154 = t_150.f_2.clone();
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_155 = __f0.clone();
r_157 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_155, x_0.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_157 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_157 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_157 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_156 = __f0.clone();
r_157 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_158 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_159 = t_150.f_3.clone();
t_160 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_161 = k_std_set_has_996aac9e_u(t_158, t_159, t_160);
t_162 = ((r_157) & (t_161));
if (t_162) != 0 {
t_163 = t_150.f_4.clone();
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_166 = t_149;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_164 = __f0.clone();
t_165 = (&*(x_126.clone()))(v_164);
r_166 = (&*(t_165))(t_149);
}
_ => {
__nm_trap();
}
}
}
r_167 = r_166;
} else {
r_167 = t_149;
}
t_149 = r_167;
t_151 = (t_151).wrapping_add(1u64);
}
t_168 = t_149;
t_170 = 0u64;
t_171 = (t_142.len() as u64);
'l_L_172: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_170) >= (t_171)) as u8)) != 0 {
break 'l_L_172;
} else {
}
t_169 = t_142[__nm_ix(t_170)].clone();
t_173 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_174 = k_std_map_get_57f6cd71_u(t_173, x_6.clone(), t_169);
{ let __nm_s = t_174;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_180 = t_168;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_175 = __f0.clone();
t_176 = v_175.f_6.clone();
{ let __nm_s = t_176;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_179 = t_168;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_177 = __f0.clone();
t_178 = (&*(x_126.clone()))(v_177);
r_179 = (&*(t_178))(t_168);
}
_ => {
__nm_trap();
}
}
}
r_180 = r_179;
}
_ => {
__nm_trap();
}
}
}
t_168 = r_180;
t_170 = (t_170).wrapping_add(1u64);
}
r_181 = t_168;
}
_ => {
__nm_trap();
}
}
}
return r_181;
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(mut cp_125: Tstd_Map_32c06dab, mut a0: Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> {
let mut slf: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>);
slf = { let __c0 = cp_125.clone(); (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>) };
return { let __c0 = a0; let __c1 = cp_125; let __c2 = slf; (Arc::new(move |_a0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_8(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>) };
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_l_8(mut cp_9: Tstrata_types_Expr, mut cp_22: Tstd_Map_32c06dab, mut cp_35: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>, mut a0: Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef {
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_19: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_23: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_24: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_25: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_26: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_27: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_30: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_31: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_37: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_38: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut t_43: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_44: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_50: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_51: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_55: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_56: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_60: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_61: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_71: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_72: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_76: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_77: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_89: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_90: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_91: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_92: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_93: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_94: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_98: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_99: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_100: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_101: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_102: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_103: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_107: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_108: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_112: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_113: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_114: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_116: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_119: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_120: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_121: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_124: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
{ let __nm_s = cp_9;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_10 = __f0.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
t_16 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_14);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_17 = __f0.clone();
r_19 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_17)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_18 = __f0.clone();
r_19 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_19;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_23 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_23 = k_std_map_get_57f6cd71_u(t_21, cp_22, v_20);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_23;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_31 = a0;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_2.clone();
t_26 = k_strata_kernel_types_FieldType_ref_target_01044950(t_25);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_30 = a0;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_29 = v_27.f_0.clone();
r_30 = k_std_set_insert_05310601_u(t_28, a0, t_29);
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
r_124 = r_31;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_32 = __f0.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C4 => {
r_124 = a0;
}
__nm_Tstrata_types_Expr::C5 => {
r_124 = a0;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_33 = __f0.clone();
r_124 = a0;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_34 = __f0.clone();
t_36 = (&*(cp_35))(v_34);
r_124 = (&*(t_36))(a0);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_37 = __f0.clone();
t_38 = a0;
t_40 = 0u64;
t_41 = (v_37.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = v_37[__nm_ix(t_40)].clone();
t_43 = (&*(cp_35.clone()))(t_39);
t_38 = (&*(t_43))(t_38);
t_40 = (t_40).wrapping_add(1u64);
}
r_124 = t_38;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_44 = __f0.clone();
t_45 = a0;
t_47 = 0u64;
t_48 = (v_44.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = v_44[__nm_ix(t_47)].clone();
t_50 = (&*(cp_35.clone()))(t_46);
t_45 = (&*(t_50))(t_45);
t_47 = (t_47).wrapping_add(1u64);
}
r_124 = t_45;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
v_53 = __f2.clone();
t_54 = (&*(cp_35.clone()))(v_52);
t_55 = (&*(cp_35))(v_53);
t_56 = (&*(t_55))(a0);
r_124 = (&*(t_54))(t_56);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = (&*(cp_35.clone()))(v_57);
t_60 = (&*(cp_35))(v_58);
t_61 = (&*(t_60))(a0);
r_124 = (&*(t_59))(t_61);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_62 = __f0.clone();
t_63 = (&*(cp_35))(v_62);
r_124 = (&*(t_63))(a0);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_64 = __f0.clone();
t_65 = (&*(cp_35))(v_64);
r_124 = (&*(t_65))(a0);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_66 = __f0.clone();
t_67 = (&*(cp_35))(v_66);
r_124 = (&*(t_67))(a0);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = (&*(cp_35.clone()))(v_68);
t_71 = (&*(cp_35))(v_69);
t_72 = (&*(t_71))(a0);
r_124 = (&*(t_70))(t_72);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
t_75 = (&*(cp_35.clone()))(v_73);
t_76 = (&*(cp_35))(v_74);
t_77 = (&*(t_76))(a0);
r_124 = (&*(t_75))(t_77);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_78 = __f0.clone();
t_79 = (&*(cp_35))(v_78);
r_124 = (&*(t_79))(a0);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_80 = __f0.clone();
t_81 = (&*(cp_35))(v_80);
r_124 = (&*(t_81))(a0);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_82 = __f0.clone();
t_83 = (&*(cp_35))(v_82);
r_124 = (&*(t_83))(a0);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
v_87 = __f3.clone();
t_88 = (&*(cp_35.clone()))(v_84);
t_89 = (&*(cp_35.clone()))(v_85);
t_90 = (&*(cp_35.clone()))(v_86);
t_91 = (&*(cp_35))(v_87);
t_92 = (&*(t_91))(a0);
t_93 = (&*(t_90))(t_92);
t_94 = (&*(t_89))(t_93);
r_124 = (&*(t_88))(t_94);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
t_98 = (&*(cp_35.clone()))(v_95);
t_99 = (&*(cp_35.clone()))(v_96);
t_100 = (&*(cp_35))(v_97);
t_101 = (&*(t_100))(a0);
t_102 = (&*(t_99))(t_101);
r_124 = (&*(t_98))(t_102);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
t_106 = (&*(cp_35.clone()))(v_104);
t_107 = (&*(cp_35))(v_105);
t_108 = (&*(t_107))(a0);
r_124 = (&*(t_106))(t_108);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
t_111 = (&*(cp_35.clone()))(v_109);
t_112 = (&*(cp_35))(v_110);
t_113 = (&*(t_112))(a0);
r_124 = (&*(t_111))(t_113);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
t_116 = (&*(cp_35))(v_115);
r_124 = (&*(t_116))(a0);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
t_119 = (&*(cp_35.clone()))(v_117);
t_120 = (&*(cp_35))(v_118);
t_121 = (&*(t_120))(a0);
r_124 = (&*(t_119))(t_121);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_122 = __f0.clone();
t_123 = (&*(cp_35))(v_122);
r_124 = (&*(t_123))(a0);
}
_ => {
__nm_trap();
}
}
}
return r_124;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u(mut a0: Tstrata_types_AggregateDef, mut a1: Arc<Vec<Tstrata_kernel_aggregates_Row>>) -> Tstrata_types_Result_9f885fb7 {
let mut t_0: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_15: u8 = 0u8;
let mut v_16: i64 = 0i64;
let mut t_17: Big = Big::default();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: i64 = 0i64;
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_22: Big = Big::default();
let mut r_23: Big = Big::default();
let mut x_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: i64 = 0i64;
let mut t_32: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_33: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_36: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_50: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_51: u8 = 0u8;
let mut v_52: i64 = 0i64;
let mut t_53: Big = Big::default();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut v_55: i64 = 0i64;
let mut v_56: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_57: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_58: Big = Big::default();
let mut r_59: Big = Big::default();
let mut x_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_69: u8 = 0u8;
let mut v_70: i64 = 0i64;
let mut t_71: Big = Big::default();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut v_73: i64 = 0i64;
let mut v_74: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_76: Big = Big::default();
let mut r_77: Big = Big::default();
let mut x_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_81: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_83: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut x_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut t_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: i64 = 0i64;
let mut t_92: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_93: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_95: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_96: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut r_100: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut t_101: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_102: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_103: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: u64 = 0u64;
let mut t_107: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_108: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_109: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_110: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_111: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_112: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_113: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_114: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_115: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_116: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_117: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_118: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_119: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_120: u64 = 0u64;
let mut t_121: u64 = 0u64;
let mut t_123: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_124: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_125: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_126: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_127: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_128: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_129: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_130: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_132: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_133: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_135: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u64 = 0u64;
let mut t_139: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_140: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_141: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_142: Tstd_Tuple2_ff752859 = Tstd_Tuple2_ff752859::__nm_zero();
let mut r_143: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut x_144: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_159: Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_ff752859| -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>>);
let mut x_160: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_161: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_162: u32 = 0u32;
let mut r_163: Big = Big::default();
let mut x_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: Big = Big::default();
let mut x_169: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_170: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_183: Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap> = (Arc::new(|_p0: Tstd_Tuple2_ff752859| -> Tstrata_types_ValueMap { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap>);
let mut t_184: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_185: u64 = 0u64;
let mut t_186: u64 = 0u64;
let mut t_188: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut r_189: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_2 = ((__nm_btos(t_1)) as i64);
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_2)) };
t_4 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_3)) };
t_5 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_6 = Tstd_Tuple2_dc06b7c6 { f_0: t_4, f_1: t_5 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_6)) };
}
__nm_Tstrata_types_AggregateKind::C1 => {
t_7 = Big::S(0i64);
t_8 = t_7;
t_10 = 0u64;
t_11 = (a1.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = a1[__nm_ix(t_10)].clone();
t_13 = t_9.f_2.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_23 = t_8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_14 = __f0.clone();
{ let __nm_s = v_14;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_22 = t_8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_15 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_16 = __f0.clone();
t_17 = __nm_bofs(((v_16) as i128));
r_22 = __nm_badd(t_8, t_17);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_18 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0.clone();
r_22 = t_8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_21 = __f0.clone();
r_22 = t_8;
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
t_8 = r_23;
t_10 = (t_10).wrapping_add(1u64);
}
x_24 = t_8;
t_25 = __nm_blit("9223372036854775808");
t_26 = __nm_bneg(t_25);
t_27 = __nm_ble(t_26, x_24.clone());
t_28 = Big::S(9223372036854775807i64);
t_29 = __nm_ble(x_24.clone(), t_28);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
if (((__nm_blt(x_24.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_24.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_31 = ((__nm_btos(x_24)) as i64);
t_32 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_31)) };
t_33 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_32)) };
t_34 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_35 = Tstd_Tuple2_dc06b7c6 { f_0: t_33, f_1: t_34 };
r_42 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_35)) };
} else {
t_36 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_37 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_38 = __nm_bdec(x_24);
t_39 = __nm_cat(&*(Arc::<str>::from("a sum of ")), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" does not fit the type of its field")));
t_41 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_36, t_37, t_40);
r_42 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C1(t_41)) };
}
r_189 = r_42;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_43 = Big::S(0i64);
t_44 = t_43;
t_46 = 0u64;
t_47 = (a1.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = a1[__nm_ix(t_46)].clone();
t_49 = t_45.f_2.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_59 = t_44;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_50 = __f0.clone();
{ let __nm_s = v_50;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_58 = t_44;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_51 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_52 = __f0.clone();
t_53 = __nm_bofs(((v_52) as i128));
r_58 = __nm_badd(t_44, t_53);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_54 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_55 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_56 = __f0.clone();
r_58 = t_44;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_57 = __f0.clone();
r_58 = t_44;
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
t_44 = r_59;
t_46 = (t_46).wrapping_add(1u64);
}
x_60 = t_44;
t_61 = Big::S(0i64);
t_62 = t_61;
t_64 = 0u64;
t_65 = (a1.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = a1[__nm_ix(t_64)].clone();
t_67 = t_63.f_2.clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_77 = t_62;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_68 = __f0.clone();
{ let __nm_s = v_68;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_76 = t_62;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_69 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_70 = __f0.clone();
t_71 = Big::S(1i64);
r_76 = __nm_badd(t_62, t_71);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_72 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_73 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_74 = __f0.clone();
r_76 = t_62;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_75 = __f0.clone();
r_76 = t_62;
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
t_62 = r_77;
t_64 = (t_64).wrapping_add(1u64);
}
x_78 = t_62;
t_79 = Big::S(0i64);
t_80 = __nm_beq(x_78.clone(), t_79);
if (t_80) != 0 {
t_81 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_82 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_83 = Tstd_Tuple2_dc06b7c6 { f_0: t_81, f_1: t_82 };
r_100 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_83)) };
} else {
x_84 = k_std_int_div_trunc_aa261f63_u(x_60, x_78);
t_85 = __nm_blit("9223372036854775808");
t_86 = __nm_bneg(t_85);
t_87 = __nm_ble(t_86, x_84.clone());
t_88 = Big::S(9223372036854775807i64);
t_89 = __nm_ble(x_84.clone(), t_88);
t_90 = ((t_87) & (t_89));
if (t_90) != 0 {
if (((__nm_blt(x_84.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_84.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_91 = ((__nm_btos(x_84)) as i64);
t_92 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_91)) };
t_93 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_92)) };
t_94 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_95 = Tstd_Tuple2_dc06b7c6 { f_0: t_93, f_1: t_94 };
r_99 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_95)) };
} else {
t_96 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_97 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_98 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_96, t_97, Arc::<str>::from("an average does not fit the type of its field"));
r_99 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C1(t_98)) };
}
r_100 = r_99;
}
r_189 = r_100;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_101 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_102 = t_101;
t_104 = 0u64;
t_105 = (a1.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = a1[__nm_ix(t_104)].clone();
t_107 = t_103.f_2.clone();
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_113 = t_102;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_108 = __f0.clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_112 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_108)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_types_Value_cmp_bb1e0072_u(v_108.clone(), v_109.clone());
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_111 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_108)) };
}
__nm_Tstd_Ordering::C1 => {
r_111 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_109)) };
}
__nm_Tstd_Ordering::C2 => {
r_111 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
t_102 = r_113;
t_104 = (t_104).wrapping_add(1u64);
}
x_114 = t_102;
t_115 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_116 = Tstd_Tuple2_dc06b7c6 { f_0: x_114, f_1: t_115 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_116)) };
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_117 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_118 = t_117;
t_120 = 0u64;
t_121 = (a1.len() as u64);
'l_L_122: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_120) >= (t_121)) as u8)) != 0 {
break 'l_L_122;
} else {
}
t_119 = a1[__nm_ix(t_120)].clone();
t_123 = t_119.f_2.clone();
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_129 = t_118;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_124 = __f0.clone();
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_128 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_124)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_125 = __f0.clone();
t_126 = k_strata_types_Value_cmp_bb1e0072_u(v_124.clone(), v_125.clone());
{ let __nm_s = t_126;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_127 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_125)) };
}
__nm_Tstd_Ordering::C1 => {
r_127 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_124)) };
}
__nm_Tstd_Ordering::C2 => {
r_127 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_124)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
t_118 = r_129;
t_120 = (t_120).wrapping_add(1u64);
}
x_130 = t_118;
t_131 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_132 = Tstd_Tuple2_dc06b7c6 { f_0: x_130, f_1: t_131 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_132)) };
}
__nm_Tstrata_types_AggregateKind::C5 => {
t_133 = Arc::new(Vec::<Tstd_Tuple2_ff752859>::new());
t_134 = t_133;
t_136 = 0u64;
t_137 = (a1.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = a1[__nm_ix(t_136)].clone();
t_139 = t_135.f_2.clone();
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_143 = t_134;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_140 = __f0.clone();
t_141 = t_135.f_0.clone();
t_142 = Tstd_Tuple2_ff752859 { f_0: v_140, f_1: t_141 };
r_143 = { let mut __t = t_134; let __v = t_142; __nm_push("strata.kernel.aggregates.finish", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_134 = r_143;
t_136 = (t_136).wrapping_add(1u64);
}
x_144 = t_134;
t_159 = { let __c0 = a0.f_6.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> { k_strata_kernel_aggregates_finish_c05260f7_u_l_145(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>>) };
x_160 = k_std_array_sort_9bde1ecb_u(t_159, x_144);
t_161 = a0.f_5.clone();
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_163 = Big::S(1i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_162 = __f0.clone();
r_163 = __nm_bofu(((v_162) as u128));
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = Big::S(0i64);
t_166 = __nm_bofu((((x_160.len() as u64)) as u128));
t_167 = k_std_int_min_dc475d91_u(x_164, t_166);
t_168 = __nm_bofu((((x_160.len() as u64)) as u128));
if (((__nm_blt(t_165.clone(), Big::S(0i64))) | (((__nm_blt(t_167.clone(), Big::S(0i64))) | (((__nm_blt(t_168.clone(), t_165.clone())) | (__nm_blt(__nm_bsub(t_168.clone(), t_165.clone()), t_167.clone())))))))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_169 = __nm_arr_slice("strata.kernel.aggregates.finish", x_160, ((__nm_btos(t_165)) as u64), ((__nm_btos(t_167)) as u64));
t_170 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_183 = { (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Tstrata_types_ValueMap { k_strata_kernel_aggregates_finish_c05260f7_u_l_171(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap>) };
t_184 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_185 = 0u64;
t_186 = (x_169.len() as u64);
'l_L_187: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_185) >= (t_186)) as u8)) != 0 {
break 'l_L_187;
} else {
}
{ let __v = (&*(t_183.clone()))(x_169[__nm_ix(t_185)].clone()); __nm_push("strata.kernel.aggregates.finish", &mut t_184, __v); }
t_185 = (t_185).wrapping_add(1u64);
}
t_188 = Tstd_Tuple2_dc06b7c6 { f_0: t_170, f_1: t_184 };
r_189 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_188)) };
}
_ => {
__nm_trap();
}
}
}
return r_189;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_145(mut cp_158: u8, mut a0: Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_158; (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Tstd_Ordering { k_strata_kernel_aggregates_finish_c05260f7_u_l_146(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_146(mut cp_147: Tstd_Tuple2_ff752859, mut cp_151: u8, mut a0: Tstd_Tuple2_ff752859) -> Tstd_Ordering {
let mut t_148: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_149: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_150: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_152: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_153: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut x_154: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_155: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_156: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_157: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_148 = cp_147.f_0.clone();
t_149 = a0.f_0.clone();
x_150 = k_strata_types_Value_cmp_bb1e0072_u(t_148, t_149);
if (cp_151) != 0 {
{ let __nm_s = x_150;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_152 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
__nm_Tstd_Ordering::C1 => {
r_152 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_152 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
} else {
r_153 = x_150;
}
x_154 = r_153;
{ let __nm_s = x_154;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_157 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_155 = cp_147.f_1.clone();
t_156 = a0.f_1.clone();
r_157 = k_strata_types_RecordId_cmp_56318dd7_u(t_155, t_156);
}
__nm_Tstd_Ordering::C2 => {
r_157 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_157;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_171(mut a0: Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap {
let mut t_172: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_173: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_174: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_175: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_176: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_177: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_178: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_179: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_180: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_181: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_182: Arc<str> = Arc::<str>::from("");
t_172 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_173 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_174 = k_std_map_empty_0cbb3f3c();
t_175 = a0.f_1.clone();
t_176 = k_strata_kernel_json_types_RecordId_5bd2d2d8(t_175);
t_177 = k_std_map_insert_a965dc39_u(t_173, t_174, Arc::<str>::from("id"), t_176);
t_178 = a0.f_0.clone();
t_179 = k_strata_kernel_aggregates_plain_ea276c16(t_178);
t_180 = k_std_map_insert_a965dc39_u(t_172, t_177, Arc::<str>::from("value"), t_179);
t_181 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_180)) };
t_182 = k_strata_kernel_json_text_9f83c7e0(t_181);
return Tstrata_types_ValueMap { f_0: t_182 };
}

pub fn k_strata_kernel_aggregates_group_value_2dc3309f_u(mut a0: Arc<Vec<Tstd_Tuple2_07de8b64>>, mut a1: Big) -> Tstd_Option_c822ccc5 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_2, a1.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.group_value", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_3 = a0[__nm_ix(((__nm_btos(a1)) as u64))].clone();
t_4 = x_3.f_0.clone();
t_5 = (((t_4) == (0u8)) as u8);
if (t_5) != 0 {
t_6 = x_3.f_1.clone();
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_6)) };
} else {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_8 = r_7;
} else {
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
return r_8;
}

pub fn k_strata_kernel_aggregates_matches_0beed152_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut v_8: u8 = 0u8;
let mut v_9: i64 = 0i64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: i64 = 0i64;
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
if (x_7) != 0 {
r_16 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
} else {
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_8 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_9 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_11 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_types_Value_eq_f48447d0(a1);
r_15 = k_std_array_any_8ead2542_u(t_14, v_13);
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
return r_16;
}

pub fn k_strata_kernel_aggregates_plain_ea276c16(mut a0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_14: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut r_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofs(((v_1) as i128));
t_3 = __nm_bdec(t_2);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_3)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_4)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
t_6 = __nm_bofs(((v_5) as i128));
t_7 = __nm_bdec(t_6);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_7)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_0.clone();
t_10 = __nm_bofu(((t_9) as u128));
t_11 = __nm_bdec(t_10);
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_11)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_aggregates_plain_ea276c16(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_14 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_15 = 0u64;
t_16 = (v_12.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.aggregates.plain");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
{ let __v = (&*(t_13.clone()))(v_12[__nm_ix(t_15)].clone()); __nm_push("strata.kernel.aggregates.plain", &mut t_14, __v); }
t_15 = (t_15).wrapping_add(1u64);
}
r_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_14)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.aggregates.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_6: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_11: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_14: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_16: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_19: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_21: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_24: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_29: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_31: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_32: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_33: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_38: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_39: u8 = 0u8;
let mut r_40: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_41: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_42: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_51: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_52: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_61: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut r_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut r_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_68: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_70: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_71: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_77: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_78: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_79: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_80: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut t_85: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_86: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_102: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_105: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_109: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_112: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_113: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_114: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_115: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_117: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_118: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_119: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_120: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_123: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_124: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_126: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_127: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_128: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_129: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_130: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut v_135: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_136: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_137: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_138: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_139: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_146: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_147: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_148: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_150: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_151: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_153: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_154: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_155: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_156: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut r_157: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_158: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_159: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_160: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_161: u32 = 0u32;
let mut t_162: Big = Big::default();
let mut t_163: u32 = 0u32;
let mut t_164: Big = Big::default();
let mut t_165: u8 = 0u8;
let mut t_166: u32 = 0u32;
let mut t_167: u32 = 0u32;
let mut r_168: Big = Big::default();
let mut x_169: Big = Big::default();
let mut t_170: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_171: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_173: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_174: u32 = 0u32;
let mut t_175: u32 = 0u32;
let mut t_176: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_177: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_178: u32 = 0u32;
let mut t_179: Big = Big::default();
let mut t_180: Big = Big::default();
let mut t_181: u8 = 0u8;
let mut t_182: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: u32 = 0u32;
let mut t_196: Big = Big::default();
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_200: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_201: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_202: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_203: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_204: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_205: u32 = 0u32;
let mut t_206: u32 = 0u32;
let mut t_207: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_208: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_209: u32 = 0u32;
let mut t_210: Big = Big::default();
let mut t_211: Big = Big::default();
let mut t_212: u8 = 0u8;
let mut t_213: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: u32 = 0u32;
let mut t_227: Big = Big::default();
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_231: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_232: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_233: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_235: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_236: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_237: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_238: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_239: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_240: u64 = 0u64;
let mut t_241: u64 = 0u64;
let mut v_243: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_244: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_245: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_246: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_247: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_248: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_249: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_250: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_251: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_252: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_253: u32 = 0u32;
let mut t_254: Big = Big::default();
let mut t_255: Big = Big::default();
let mut t_256: u8 = 0u8;
let mut t_257: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Big = Big::default();
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: u32 = 0u32;
let mut t_274: Big = Big::default();
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_283: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_284: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_285: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_286: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_287: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_288: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_289: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_291: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_292: Big = Big::default();
let mut t_293: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_294: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_295: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_296: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_297: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_298: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_299: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_301: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_302: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_310: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_311: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_312: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_313: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_314: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_315: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_316: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_317: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a2.f_0.clone();
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_4, Arc::<str>::from("snapshot is of another tenant"));
r_317 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_5)) };
} else {
t_6 = a0.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("no such tenant"));
r_316 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a2.f_0.clone();
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_11);
if (t_12) != 0 {
t_13 = a0.f_2.clone();
x_14 = Tstrata_kernel_rules_Lookup { f_0: v_9.clone(), f_1: t_13 };
x_15 = v_9.f_5.clone();
x_16 = a1.f_0.clone();
x_17 = a2.f_1.clone();
x_18 = a2.f_3.clone();
x_19 = a1.f_2.clone();
t_20 = a2.f_1.clone();
x_21 = k_strata_kernel_rules_roles_of_b70b3808_u(v_9.clone(), t_20);
t_22 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_23 = x_15.f_8.clone();
t_24 = k_std_map_get_44a7418e_u(t_22, t_23, x_16.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_26 = x_16.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_26));
t_28 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_27);
r_312 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_28)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_29 = __f0.clone();
t_30 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_29.clone());
t_31 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_37 = t_33.f_0.clone();
t_38 = a1.f_1.clone();
t_39 = k_strata_types_AggregateId_eq_ff20ac64_u(t_37, t_38);
if (t_39) != 0 {
r_40 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_33)) };
} else {
r_40 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_42 = r_40;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_41 = __f0.clone();
r_42 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_42;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_44 = x_16.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" declares no aggregate ")));
t_47 = a1.f_1.clone();
t_48 = t_47.f_0.clone();
t_49 = __nm_cat(&*(t_46), &*(t_48));
t_50 = k_strata_kernel_intent_DomainError_new_996df661_u(t_43, t_49);
r_311 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_50)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_51 = __f0.clone();
t_52 = a1.f_2.clone();
t_53 = k_std_map_keys_28cb092c(t_52);
t_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_55 = t_54;
t_57 = 0u64;
t_58 = (t_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_53[__nm_ix(t_57)].clone();
{ let __nm_s = t_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_61 = v_29.f_3.clone();
t_62 = k_std_set_has_d3ea80de_u(t_60, t_61, t_56.clone());
t_63 = ((t_62) ^ (1u8));
if (t_63) != 0 {
r_64 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_56)) };
} else {
r_64 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_66 = r_64;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_55;
}
_ => {
__nm_trap();
}
}
}
t_55 = r_66;
t_57 = (t_57).wrapping_add(1u64);
}
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_67 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_68 = x_15.f_1.clone();
t_69 = v_29.f_1.clone();
t_70 = k_std_map_get_72d7be2b_u(t_67, t_68, t_69);
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_71 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_72 = v_29.f_1.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_73));
t_75 = k_strata_kernel_intent_DomainError_new_996df661_u(t_71, t_74);
r_302 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_75)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_76 = __f0.clone();
t_77 = a1.f_3.clone();
t_78 = k_std_map_keys_4df52101(t_77);
t_79 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_80 = t_79;
t_82 = 0u64;
t_83 = (t_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = t_78[__nm_ix(t_82)].clone();
{ let __nm_s = t_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_85 = k_strata_types_FieldId_eq_929a38f5(t_81.clone());
t_86 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_29.clone());
t_87 = k_std_array_any_5fb98682_u(t_85, t_86);
t_88 = ((t_87) ^ (1u8));
if (t_88) != 0 {
t_89 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_90 = x_16.f_0.clone();
t_91 = __nm_cat(&*(Arc::<str>::from("aggregate-filter:")), &*(t_90));
t_92 = __nm_cat(&*(t_91), &*(Arc::<str>::from(".")));
t_93 = t_81.f_0.clone();
t_94 = __nm_cat(&*(t_92), &*(t_93));
t_95 = x_16.f_0.clone();
t_96 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" does not declare ")));
t_98 = t_81.f_0.clone();
t_99 = __nm_cat(&*(t_97), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" as a field to filter on")));
t_101 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_89, t_94, t_100);
r_102 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_101)) };
} else {
r_102 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_104 = r_102;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_103 = __f0.clone();
r_104 = t_80;
}
_ => {
__nm_trap();
}
}
}
t_80 = r_104;
t_82 = (t_82).wrapping_add(1u64);
}
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_105 = k_strata_kernel_summary_answer_94a35133_u(a0, a1.clone(), a2);
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_a43afa2c::C0 => {
t_106 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_107 = a1.f_3.clone();
t_108 = k_std_map_keys_4df52101(t_107);
t_109 = v_51.f_2.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_112 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_110 = __f0.clone();
t_111 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_112 = { let mut __t = t_111; let __v = v_110; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_113 = k_std_array_concat_02eb6597_u(t_108, r_112);
t_114 = v_51.f_3.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_117 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_115 = __f0.clone();
t_116 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_117 = { let mut __t = t_116; let __v = v_115; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_118 = k_std_array_concat_02eb6597_u(t_113, r_117);
t_119 = v_51.f_4.clone();
{ let __nm_s = t_119;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_122 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_120 = __f0.clone();
t_121 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_122 = { let mut __t = t_121; let __v = v_120; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_123 = k_std_array_concat_02eb6597_u(t_118, r_122);
t_124 = k_std_set_of_array_9490bc44_u(t_106, t_123);
t_125 = k_std_set_elements_78e553b6(t_124);
t_126 = k_std_map_empty_7d07b3a5();
t_127 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_128 = Tstd_Tuple2_a62a8eea { f_0: t_126, f_1: t_127 };
t_129 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_128)) };
t_130 = t_129;
t_132 = 0u64;
t_133 = (t_125.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = t_125[__nm_ix(t_132)].clone();
{ let __nm_s = t_130.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_135 = __f0.clone();
t_136 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_137 = v_76.f_2.clone();
t_138 = k_std_map_get_57f6cd71_u(t_136, t_137, t_131.clone());
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_139 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
t_140 = v_76.f_0.clone();
t_141 = t_140.f_0.clone();
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" has no field ")));
t_143 = t_131.f_0.clone();
t_144 = __nm_cat(&*(t_142), &*(t_143));
t_145 = k_strata_kernel_intent_DomainError_new_996df661_u(t_139, t_144);
r_157 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_145)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_146 = __f0.clone();
x_147 = v_146.f_2.clone();
x_148 = v_146.f_6.clone();
t_149 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_150 = v_135.f_0.clone();
t_151 = k_std_map_insert_2ccd6ed1_u(t_149, t_150, t_131.clone(), x_147);
{ let __nm_s = x_148;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_155 = v_135.f_1.clone();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_152 = __f0.clone();
t_153 = v_135.f_1.clone();
t_154 = Tstd_Tuple2_a2ca5eaf { f_0: t_131, f_1: v_152 };
r_155 = { let mut __t = t_153; let __v = t_154; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_156 = Tstd_Tuple2_a62a8eea { f_0: t_151, f_1: r_155 };
r_157 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_156)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_157;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_158 = __f0.clone();
r_159 = t_130;
}
_ => {
__nm_trap();
}
}
}
t_130 = r_159;
t_132 = (t_132).wrapping_add(1u64);
}
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_160 = __f0.clone();
t_161 = v_51.f_7.clone();
t_162 = __nm_bofu(((t_161) as u128));
t_163 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_164 = __nm_bofu(((t_163) as u128));
t_165 = __nm_blt(t_162, t_164);
if (t_165) != 0 {
t_166 = v_51.f_7.clone();
r_168 = __nm_bofu(((t_166) as u128));
} else {
t_167 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_168 = __nm_bofu(((t_167) as u128));
}
x_169 = r_168;
t_170 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_17.clone())) };
t_171 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_15.clone(), v_29.clone(), x_19.clone(), t_170);
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_172 = v_29.f_1.clone();
t_173 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_174 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_175 = (t_174).wrapping_add(1u32);
t_176 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_14.clone(), t_172, t_173, t_175);
{ let __nm_s = t_176;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_177 = __f0.clone();
t_178 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_179 = __nm_bofu(((t_178) as u128));
t_180 = __nm_bofu((((v_177.len() as u64)) as u128));
t_181 = __nm_blt(t_179, t_180);
if (t_181) != 0 {
t_182 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_183 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_184 = v_51.f_0.clone();
t_185 = t_184.f_0.clone();
t_186 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(" of query ")));
t_188 = x_16.f_0.clone();
t_189 = __nm_cat(&*(t_187), &*(t_188));
t_190 = __nm_cat(&*(t_189), &*(Arc::<str>::from(" reads ")));
t_191 = v_29.f_1.clone();
t_192 = t_191.f_0.clone();
t_193 = __nm_cat(&*(t_190), &*(t_192));
t_194 = __nm_cat(&*(t_193), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_195 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_196 = __nm_bofu(((t_195) as u128));
t_197 = __nm_bdec(t_196);
t_198 = __nm_cat(&*(t_194), &*(t_197));
t_199 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_182, t_183, t_198);
r_200 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_199)) };
} else {
r_200 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_177)) };
}
r_202 = r_200;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_201 = __f0.clone();
r_202 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_201)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_202;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
t_203 = v_29.f_1.clone();
t_204 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_205 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_206 = (t_205).wrapping_add(1u32);
t_207 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_14.clone(), t_203, t_204, t_206);
{ let __nm_s = t_207;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_208 = __f0.clone();
t_209 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_210 = __nm_bofu(((t_209) as u128));
t_211 = __nm_bofu((((v_208.len() as u64)) as u128));
t_212 = __nm_blt(t_210, t_211);
if (t_212) != 0 {
t_213 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_214 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_215 = v_51.f_0.clone();
t_216 = t_215.f_0.clone();
t_217 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_216));
t_218 = __nm_cat(&*(t_217), &*(Arc::<str>::from(" of query ")));
t_219 = x_16.f_0.clone();
t_220 = __nm_cat(&*(t_218), &*(t_219));
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(" reads ")));
t_222 = v_29.f_1.clone();
t_223 = t_222.f_0.clone();
t_224 = __nm_cat(&*(t_221), &*(t_223));
t_225 = __nm_cat(&*(t_224), &*(Arc::<str>::from(", which holds more records than the scan window of ")));
t_226 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_227 = __nm_bofu(((t_226) as u128));
t_228 = __nm_bdec(t_227);
t_229 = __nm_cat(&*(t_225), &*(t_228));
t_230 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_213, t_214, t_229);
r_231 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_230)) };
} else {
r_231 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_208)) };
}
r_233 = r_231;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_232 = __f0.clone();
r_233 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_232)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_233;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_234 = __f0.clone();
v_235 = __f1.clone();
t_236 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_237 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_236)) };
t_238 = t_237;
t_240 = 0u64;
t_241 = (v_235.len() as u64);
'l_L_242: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_240) >= (t_241)) as u8)) != 0 {
break 'l_L_242;
} else {
}
t_239 = v_235[__nm_ix(t_240)].clone();
{ let __nm_s = t_238.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_243 = __f0.clone();
t_244 = v_29.f_1.clone();
t_245 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_14.clone(), t_244, v_234.clone(), t_239);
{ let __nm_s = t_245;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_246 = __f0.clone();
t_247 = k_std_array_concat_4edfa6b5_u(v_243, v_246);
r_249 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_247)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_248 = __f0.clone();
r_249 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_248)) };
}
_ => {
__nm_trap();
}
}
}
r_251 = r_249;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_250 = __f0.clone();
r_251 = t_238;
}
_ => {
__nm_trap();
}
}
}
t_238 = r_251;
t_240 = (t_240).wrapping_add(1u64);
}
{ let __nm_s = t_238;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_252 = __f0.clone();
t_253 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_254 = __nm_bofu(((t_253) as u128));
t_255 = __nm_bofu((((v_252.len() as u64)) as u128));
t_256 = __nm_blt(t_254, t_255);
if (t_256) != 0 {
t_257 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_258 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_259 = v_51.f_0.clone();
t_260 = t_259.f_0.clone();
t_261 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_260));
t_262 = __nm_cat(&*(t_261), &*(Arc::<str>::from(" of query ")));
t_263 = x_16.f_0.clone();
t_264 = __nm_cat(&*(t_262), &*(t_263));
t_265 = __nm_cat(&*(t_264), &*(Arc::<str>::from(" matches ")));
t_266 = __nm_bofu((((v_252.len() as u64)) as u128));
t_267 = __nm_bdec(t_266);
t_268 = __nm_cat(&*(t_265), &*(t_267));
t_269 = __nm_cat(&*(t_268), &*(Arc::<str>::from(" records through the index of ")));
t_270 = v_234.f_0.clone();
t_271 = __nm_cat(&*(t_269), &*(t_270));
t_272 = __nm_cat(&*(t_271), &*(Arc::<str>::from(", more than the scan window of ")));
t_273 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_274 = __nm_bofu(((t_273) as u128));
t_275 = __nm_bdec(t_274);
t_276 = __nm_cat(&*(t_272), &*(t_275));
t_277 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_257, t_258, t_276);
r_285 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_277)) };
} else {
t_283 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_u_l_278(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_284 = k_std_array_sort_35bf9234_u(t_283, v_252);
r_285 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_284)) };
}
r_287 = r_285;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_286 = __f0.clone();
r_287 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_286)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_287;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_288;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_289 = __f0.clone();
t_290 = v_160.f_1.clone();
t_291 = v_160.f_0.clone();
t_292 = Big::S(0i64);
t_293 = Arc::new(Vec::<Tstrata_types_Record>::new());
r_295 = k_strata_kernel_aggregates_run_loop0_16b6b066_u(v_289, x_169, t_290, t_291, v_51, v_29, x_21, x_19, x_18, x_17, x_16, x_15, x_14, v_9, a1, t_292, t_293);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_294 = __f0.clone();
r_295 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_294)) };
}
_ => {
__nm_trap();
}
}
}
r_297 = r_295;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_296 = __f0.clone();
r_297 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_296)) };
}
_ => {
__nm_trap();
}
}
}
r_299 = r_297;
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
v_298 = __f0.clone();
r_299 = v_298;
}
_ => {
__nm_trap();
}
}
}
r_301 = r_299;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_300 = __f0.clone();
r_301 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_300)) };
}
_ => {
__nm_trap();
}
}
}
r_302 = r_301;
}
_ => {
__nm_trap();
}
}
}
r_310 = r_302;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_303 = __f0.clone();
t_304 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_305 = x_16.f_0.clone();
t_306 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_305));
t_307 = __nm_cat(&*(t_306), &*(Arc::<str>::from(" has no parameter ")));
t_308 = __nm_cat(&*(t_307), &*(v_303));
t_309 = k_strata_kernel_intent_DomainError_new_996df661_u(t_304, t_308);
r_310 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_309)) };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_310;
}
_ => {
__nm_trap();
}
}
}
r_312 = r_311;
}
_ => {
__nm_trap();
}
}
}
r_315 = r_312;
} else {
t_313 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_314 = k_strata_kernel_intent_DomainError_new_996df661_u(t_313, Arc::<str>::from("no such tenant"));
r_315 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_314)) };
}
r_316 = r_315;
}
_ => {
__nm_trap();
}
}
}
r_317 = r_316;
}
return r_317;
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_278(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_u_l_279(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_279(mut cp_280: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
let mut t_281: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_282: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_281 = cp_280.f_0.clone();
t_282 = a0.f_0.clone();
return k_strata_types_RecordId_cmp_56318dd7_u(t_281, t_282);
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Big, mut a2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut a3: Tstd_Map_a09e0c29, mut a4: Tstrata_types_AggregateDef, mut a5: Tstrata_types_QueryDef, mut a6: Tstd_Set_a4e5261e, mut a7: Tstd_Map_7ba94ddd, mut a8: Tstrata_types_Timestamp, mut a9: Tstrata_types_Principal, mut a10: Tstrata_types_QueryId, mut a11: Tstrata_types_TenantSchema, mut a12: Tstrata_kernel_rules_Lookup, mut a13: Tstrata_types_TenantState, mut a14: Tstrata_types_AggregateRequest, mut a15: Big, mut a16: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_13: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_14: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_15: u8 = 0u8;
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_21: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_22: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_24: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_25: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_26: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_27: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_28: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_29: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut v_33: u8 = 0u8;
let mut t_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_36: u8 = 0u8;
let mut v_37: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_39: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_42: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_43: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_46: u8 = 0u8;
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut r_52: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_55: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut r_58: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_61: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_62: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_63: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_64: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_65: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_66: u8 = 0u8;
let mut t_72: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_73: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_74: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_75: u8 = 0u8;
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_77: u8 = 0u8;
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_81: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_82: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_83: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_84: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_85: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_86: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_87: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_88: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_89: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut v_93: u8 = 0u8;
let mut t_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_95: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_96: u8 = 0u8;
let mut v_97: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_102: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_103: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_104: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_105: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_106: u8 = 0u8;
let mut t_107: Big = Big::default();
let mut t_108: Big = Big::default();
let mut t_109: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut r_112: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_114: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_115: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_116: Big = Big::default();
let mut t_117: Big = Big::default();
let mut r_118: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_119: Big = Big::default();
let mut t_120: Big = Big::default();
let mut r_121: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_122: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_123: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_124: Big = Big::default();
let mut t_125: Big = Big::default();
let mut v_126: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_127: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_128: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_129: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut r_132: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_134: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_135: Big = Big::default();
let mut t_136: u8 = 0u8;
let mut t_137: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_172: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstrata_kernel_aggregates_Row { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row>);
let mut t_173: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_174: u64 = 0u64;
let mut t_175: u64 = 0u64;
let mut x_177: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_178: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_179: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_180: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_181: u8 = 0u8;
let mut v_182: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_183: u8 = 0u8;
let mut t_184: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut v_185: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_186: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_187: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_188: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_189: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_191: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut x_192: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut t_195: u8 = 0u8;
let mut t_196: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Big = Big::default();
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Big = Big::default();
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_213: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_214: Big = Big::default();
let mut t_215: u32 = 0u32;
let mut t_216: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_217: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_218: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_219: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_220: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_221: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_222: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_223: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_224: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_225: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_226: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_227: u64 = 0u64;
let mut t_228: u64 = 0u64;
let mut t_230: Arc<Vec<Arc<Vec<Tstd_Tuple2_07de8b64>>>> = Arc::new(Vec::new());
let mut t_231: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_232: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_233: u64 = 0u64;
let mut t_234: u64 = 0u64;
let mut t_236: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_237: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_238: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_239: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_240: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut t_241: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_242: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_243: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_244: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_245: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut t_246: Tstd_Option_6a090b69 = Tstd_Option_6a090b69::__nm_zero();
let mut v_247: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut r_248: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_249: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_250: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_251: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_252: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_253: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_254: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_255: u64 = 0u64;
let mut t_256: u64 = 0u64;
let mut v_258: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_259: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_260: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut v_261: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_262: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_263: Big = Big::default();
let mut t_264: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_265: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_266: Big = Big::default();
let mut t_267: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_268: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_269: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_270: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut t_271: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut v_272: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_273: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_274: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_275: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_276: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut x_277: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_278: Big = Big::default();
let mut t_279: Big = Big::default();
let mut t_280: u8 = 0u8;
let mut t_281: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Big = Big::default();
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Big = Big::default();
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_298: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_299: Big = Big::default();
let mut t_300: u32 = 0u32;
let mut t_301: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_302: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_303: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_304: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_305: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_306: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_307: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_308: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_309: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_310: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_311: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut tcp_a4: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut tcp_a5: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut tcp_a6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut tcp_a7: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut tcp_a8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut tcp_a9: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut tcp_a10: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut tcp_a11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a13: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut tcp_a14: Tstrata_types_AggregateRequest = Tstrata_types_AggregateRequest::__nm_zero();
let mut tcp_a15: Big = Big::default();
let mut tcp_a16: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a15.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a15.clone(), Big::S(0i64))) | (__nm_ble(t_2, a15.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_3 = a0[__nm_ix(((__nm_btos(a15.clone())) as u64))].clone();
t_4 = k_strata_kernel_read_visible_in_a16c2a52_u(a12.clone(), a9.clone(), x_3.clone(), a8.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_5 = __f0.clone();
if (v_5) != 0 {
t_6 = a5.f_2.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_12 = { let __c0 = x_3.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_13 = a14.f_3.clone();
t_14 = k_std_map_entries_53c3aff2(t_13);
t_15 = k_std_array_all_ed145705_u(t_12, t_14);
if (t_15) != 0 {
{ let __nm_s = a9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_17 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_17 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_16 = __f0.clone();
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_17) != 0 {
t_18 = Big::S(1i64);
t_19 = __nm_badd(a15, t_18);
t_20 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_19;
tcp_a16 = t_20;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
} else {
t_21 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_22 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_23 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_24 = k_std_map_empty_a5915e25();
t_25 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a12.clone())) };
x_26 = Tstrata_kernel_expr_Env { f_0: t_21, f_1: t_22, f_2: t_23, f_3: t_24, f_4: a8.clone(), f_5: a9.clone(), f_6: a6.clone(), f_7: t_25 };
t_27 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
t_28 = t_27;
t_30 = 0u64;
t_31 = (a2.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = a2[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_33 = __f0.clone();
if (v_33) != 0 {
t_34 = t_29.f_1.clone();
t_35 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_34, x_26.clone());
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_36 = __f0.clone();
r_42 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_36)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_37 = __f0.clone();
t_38 = t_29.f_1.clone();
t_39 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_38, x_26.clone());
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_41 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_40)) };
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
r_43 = r_42;
} else {
r_43 = t_28;
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_44 = __f0.clone();
r_45 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_45;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_46 = __f0.clone();
if (v_46) != 0 {
t_47 = Big::S(1i64);
t_48 = __nm_badd(a15, t_47);
t_49 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_48;
tcp_a16 = t_49;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
} else {
t_50 = Big::S(1i64);
t_51 = __nm_badd(a15, t_50);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_51;
tcp_a16 = a16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_53 = __f0.clone();
r_54 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
r_58 = r_55;
} else {
t_56 = Big::S(1i64);
t_57 = __nm_badd(a15, t_56);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_57;
tcp_a16 = a16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
}
r_129 = r_58;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_59 = __f0.clone();
t_60 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_61 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_62 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_63 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a12.clone())) };
x_64 = Tstrata_kernel_expr_Env { f_0: t_60, f_1: t_61, f_2: t_62, f_3: a7.clone(), f_4: a8.clone(), f_5: a9.clone(), f_6: a6.clone(), f_7: t_63 };
t_65 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_59.clone(), x_64.clone());
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_66 = __f0.clone();
if (v_66) != 0 {
t_72 = { let __c0 = x_3.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_67(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_73 = a14.f_3.clone();
t_74 = k_std_map_entries_53c3aff2(t_73);
t_75 = k_std_array_all_ed145705_u(t_72, t_74);
if (t_75) != 0 {
{ let __nm_s = a9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_77 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_77 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_76 = __f0.clone();
r_77 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_77) != 0 {
t_78 = Big::S(1i64);
t_79 = __nm_badd(a15, t_78);
t_80 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_79;
tcp_a16 = t_80;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
} else {
t_81 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_82 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_83 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_84 = k_std_map_empty_a5915e25();
t_85 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a12.clone())) };
x_86 = Tstrata_kernel_expr_Env { f_0: t_81, f_1: t_82, f_2: t_83, f_3: t_84, f_4: a8.clone(), f_5: a9.clone(), f_6: a6.clone(), f_7: t_85 };
t_87 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
t_88 = t_87;
t_90 = 0u64;
t_91 = (a2.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = a2[__nm_ix(t_90)].clone();
{ let __nm_s = t_88.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_93 = __f0.clone();
if (v_93) != 0 {
t_94 = t_89.f_1.clone();
t_95 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_94, x_86.clone());
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_96 = __f0.clone();
r_102 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_96)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_97 = __f0.clone();
t_98 = t_89.f_1.clone();
t_99 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_98, x_86.clone());
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_101 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_100 = __f0.clone();
r_101 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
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
r_103 = t_88;
}
r_105 = r_103;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_104 = __f0.clone();
r_105 = t_88;
}
_ => {
__nm_trap();
}
}
}
t_88 = r_105;
t_90 = (t_90).wrapping_add(1u64);
}
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_106 = __f0.clone();
if (v_106) != 0 {
t_107 = Big::S(1i64);
t_108 = __nm_badd(a15, t_107);
t_109 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_108;
tcp_a16 = t_109;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
} else {
t_110 = Big::S(1i64);
t_111 = __nm_badd(a15, t_110);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_111;
tcp_a16 = a16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_113 = __f0.clone();
r_114 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_114;
}
r_118 = r_115;
} else {
t_116 = Big::S(1i64);
t_117 = __nm_badd(a15, t_116);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_117;
tcp_a16 = a16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
}
r_121 = r_118;
} else {
t_119 = Big::S(1i64);
t_120 = __nm_badd(a15, t_119);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_120;
tcp_a16 = a16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
}
r_128 = r_121;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_122 = __f0.clone();
t_123 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_59, x_64);
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_124 = Big::S(1i64);
t_125 = __nm_badd(a15, t_124);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_125;
tcp_a16 = a16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_126 = __f0.clone();
r_127 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_126)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
r_132 = r_129;
} else {
t_130 = Big::S(1i64);
t_131 = __nm_badd(a15, t_130);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = a10;
tcp_a11 = a11;
tcp_a12 = a12;
tcp_a13 = a13;
tcp_a14 = a14;
tcp_a15 = t_131;
tcp_a16 = a16;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
a11 = tcp_a11;
a12 = tcp_a12;
a13 = tcp_a13;
a14 = tcp_a14;
a15 = tcp_a15;
a16 = tcp_a16;
continue 'l_tail;
}
r_134 = r_132;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_133 = __f0.clone();
r_134 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_134;
} else {
t_135 = __nm_bofu((((a16.len() as u64)) as u128));
t_136 = __nm_blt(a1.clone(), t_135);
if (t_136) != 0 {
t_137 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_138 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_139 = a4.f_0.clone();
t_140 = t_139.f_0.clone();
t_141 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_140));
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" of query ")));
t_143 = a10.f_0.clone();
t_144 = __nm_cat(&*(t_142), &*(t_143));
t_145 = __nm_cat(&*(t_144), &*(Arc::<str>::from(" would examine more than its scan bound of ")));
t_146 = __nm_bdec(a1);
t_147 = __nm_cat(&*(t_145), &*(t_146));
t_148 = __nm_cat(&*(t_147), &*(Arc::<str>::from(" records")));
t_149 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_137, t_138, t_148);
r_310 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_149)) };
} else {
t_172 = { let __c0 = a4.clone(); let __c1 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstrata_kernel_aggregates_Row { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_150(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row>) };
t_173 = Arc::new(Vec::<Tstrata_kernel_aggregates_Row>::new());
t_174 = 0u64;
t_175 = (a16.len() as u64);
'l_L_176: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_174) >= (t_175)) as u8)) != 0 {
break 'l_L_176;
} else {
}
{ let __v = (&*(t_172.clone()))(a16[__nm_ix(t_174)].clone()); __nm_push("strata.kernel.aggregates.run/loop0", &mut t_173, __v); }
t_174 = (t_174).wrapping_add(1u64);
}
x_177 = t_173;
t_178 = a4.f_3.clone();
{ let __nm_s = t_178;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_179 = a4.f_4.clone();
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_181 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_180 = __f0.clone();
r_181 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_183 = r_181;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_182 = __f0.clone();
r_183 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_183) != 0 {
t_184 = k_strata_kernel_aggregates_finish_c05260f7_u(a4.clone(), x_177);
{ let __nm_s = t_184;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f885fb7::C0(__f0) => {
v_185 = __f0.clone();
t_186 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
t_187 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_188 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_189 = v_185.f_0.clone();
t_190 = v_185.f_1.clone();
t_191 = Tstrata_types_AggregateGroup { f_0: t_187, f_1: t_188, f_2: t_189, f_3: t_190 };
x_192 = { let mut __t = t_186; let __v = t_191; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
t_193 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_194 = __nm_bofu((((x_192.len() as u64)) as u128));
t_195 = __nm_blt(t_193, t_194);
if (t_195) != 0 {
t_196 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_197 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_198 = a4.f_0.clone();
t_199 = t_198.f_0.clone();
t_200 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_199));
t_201 = __nm_cat(&*(t_200), &*(Arc::<str>::from(" of query ")));
t_202 = a10.f_0.clone();
t_203 = __nm_cat(&*(t_201), &*(t_202));
t_204 = __nm_cat(&*(t_203), &*(Arc::<str>::from(" has ")));
t_205 = __nm_bofu((((x_192.len() as u64)) as u128));
t_206 = __nm_bdec(t_205);
t_207 = __nm_cat(&*(t_204), &*(t_206));
t_208 = __nm_cat(&*(t_207), &*(Arc::<str>::from(" groups, more than the maximum of ")));
t_209 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_210 = __nm_bdec(t_209);
t_211 = __nm_cat(&*(t_208), &*(t_210));
t_212 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_196, t_197, t_211);
r_221 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_212)) };
} else {
t_213 = a4.f_0.clone();
t_214 = __nm_bofu((((a16.len() as u64)) as u128));
if (((__nm_blt(t_214.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_214.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run/loop0", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_215 = ((__nm_btos(t_214)) as u32);
t_216 = k_strata_kernel_aggregates_depends_on_e19dde97_u(a11.clone(), a5, a4);
t_217 = a13.f_2.clone();
t_218 = a11.f_0.clone();
t_219 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
t_220 = Tstrata_types_AggregateResult { f_0: a10, f_1: t_213, f_2: x_192, f_3: t_215, f_4: t_216, f_5: t_217, f_6: t_218, f_7: t_219 };
r_221 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_220)) };
}
r_223 = r_221;
}
__nm_Tstrata_types_Result_9f885fb7::C1(__f0) => {
v_222 = __f0.clone();
r_223 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_222)) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_223;
} else {
t_224 = k_std_map_empty_c8f857b8();
t_225 = t_224;
t_227 = 0u64;
t_228 = (x_177.len() as u64);
'l_L_229: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_227) >= (t_228)) as u8)) != 0 {
break 'l_L_229;
} else {
}
t_226 = x_177[__nm_ix(t_227)].clone();
t_230 = t_226.f_1.clone();
t_231 = t_225;
t_233 = 0u64;
t_234 = (t_230.len() as u64);
'l_L_235: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_233) >= (t_234)) as u8)) != 0 {
break 'l_L_235;
} else {
}
t_232 = t_230[__nm_ix(t_233)].clone();
t_236 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_237 = k_std_Tuple2_cmp_0fb8e521(t_236);
t_238 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_239 = (&*(t_237))(t_238);
t_240 = k_std_cmp_array_408a4842(t_239);
t_241 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_242 = k_std_Tuple2_cmp_0fb8e521(t_241);
t_243 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_244 = (&*(t_242))(t_243);
t_245 = k_std_cmp_array_408a4842(t_244);
t_246 = k_std_map_get_3eba894e_u(t_245, t_231.clone(), t_232.clone());
{ let __nm_s = t_246;
match &*__nm_s.v {
__nm_Tstd_Option_6a090b69::C0 => {
r_248 = Arc::new(Vec::<Tstrata_kernel_aggregates_Row>::new());
}
__nm_Tstd_Option_6a090b69::C1(__f0) => {
v_247 = __f0.clone();
r_248 = v_247;
}
_ => {
__nm_trap();
}
}
}
t_249 = { let mut __t = r_248; let __v = t_226.clone(); __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
t_231 = k_std_map_insert_254e1cdc_u(t_240, t_231, t_232, t_249);
t_233 = (t_233).wrapping_add(1u64);
}
t_225 = t_231;
t_227 = (t_227).wrapping_add(1u64);
}
t_250 = k_std_map_entries_d69e4caf(t_225);
t_251 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
t_252 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_251)) };
t_253 = t_252;
t_255 = 0u64;
t_256 = (t_250.len() as u64);
'l_L_257: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_255) >= (t_256)) as u8)) != 0 {
break 'l_L_257;
} else {
}
t_254 = t_250[__nm_ix(t_255)].clone();
{ let __nm_s = t_253.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_258 = __f0.clone();
t_259 = t_254.f_1.clone();
t_260 = k_strata_kernel_aggregates_finish_c05260f7_u(a4.clone(), t_259);
{ let __nm_s = t_260;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9f885fb7::C0(__f0) => {
v_261 = __f0.clone();
t_262 = t_254.f_0.clone();
t_263 = Big::S(0i64);
t_264 = k_strata_kernel_aggregates_group_value_2dc3309f_u(t_262, t_263);
t_265 = t_254.f_0.clone();
t_266 = Big::S(1i64);
t_267 = k_strata_kernel_aggregates_group_value_2dc3309f_u(t_265, t_266);
t_268 = v_261.f_0.clone();
t_269 = v_261.f_1.clone();
t_270 = Tstrata_types_AggregateGroup { f_0: t_264, f_1: t_267, f_2: t_268, f_3: t_269 };
t_271 = { let mut __t = v_258; let __v = t_270; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
r_273 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_271)) };
}
__nm_Tstrata_types_Result_9f885fb7::C1(__f0) => {
v_272 = __f0.clone();
r_273 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_272)) };
}
_ => {
__nm_trap();
}
}
}
r_275 = r_273;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_274 = __f0.clone();
r_275 = t_253;
}
_ => {
__nm_trap();
}
}
}
t_253 = r_275;
t_255 = (t_255).wrapping_add(1u64);
}
{ let __nm_s = t_253;
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_276 = __f0.clone();
x_277 = v_276;
t_278 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_279 = __nm_bofu((((x_277.len() as u64)) as u128));
t_280 = __nm_blt(t_278, t_279);
if (t_280) != 0 {
t_281 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_282 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_283 = a4.f_0.clone();
t_284 = t_283.f_0.clone();
t_285 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_284));
t_286 = __nm_cat(&*(t_285), &*(Arc::<str>::from(" of query ")));
t_287 = a10.f_0.clone();
t_288 = __nm_cat(&*(t_286), &*(t_287));
t_289 = __nm_cat(&*(t_288), &*(Arc::<str>::from(" has ")));
t_290 = __nm_bofu((((x_277.len() as u64)) as u128));
t_291 = __nm_bdec(t_290);
t_292 = __nm_cat(&*(t_289), &*(t_291));
t_293 = __nm_cat(&*(t_292), &*(Arc::<str>::from(" groups, more than the maximum of ")));
t_294 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_295 = __nm_bdec(t_294);
t_296 = __nm_cat(&*(t_293), &*(t_295));
t_297 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_281, t_282, t_296);
r_306 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_297)) };
} else {
t_298 = a4.f_0.clone();
t_299 = __nm_bofu((((a16.len() as u64)) as u128));
if (((__nm_blt(t_299.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_299.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run/loop0", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_300 = ((__nm_btos(t_299)) as u32);
t_301 = k_strata_kernel_aggregates_depends_on_e19dde97_u(a11.clone(), a5, a4);
t_302 = a13.f_2.clone();
t_303 = a11.f_0.clone();
t_304 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
t_305 = Tstrata_types_AggregateResult { f_0: a10, f_1: t_298, f_2: x_277, f_3: t_300, f_4: t_301, f_5: t_302, f_6: t_303, f_7: t_304 };
r_306 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_305)) };
}
r_308 = r_306;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_307 = __f0.clone();
r_308 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_307)) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
}
r_310 = r_309;
}
r_311 = r_310;
}
return r_311;
}
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_150(mut cp_152: Tstrata_types_AggregateDef, mut cp_153: Tstd_Map_a09e0c29, mut a0: Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row {
let mut t_151: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_154: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_165: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut t_166: Arc<Vec<Arc<Vec<Tstd_Tuple2_07de8b64>>>> = Arc::new(Vec::new());
let mut t_167: u64 = 0u64;
let mut t_168: u64 = 0u64;
let mut t_170: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_171: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_151 = a0.f_0.clone();
t_154 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a0.clone(), cp_152.clone(), cp_153.clone());
t_165 = { (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Value>>| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_155(_a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>) };
t_166 = Arc::new(Vec::<Arc<Vec<Tstd_Tuple2_07de8b64>>>::new());
t_167 = 0u64;
t_168 = (t_154.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
{ let __v = (&*(t_165.clone()))(t_154[__nm_ix(t_167)].clone()); __nm_push("strata.kernel.aggregates.run/loop0", &mut t_166, __v); }
t_167 = (t_167).wrapping_add(1u64);
}
t_170 = cp_152.f_2.clone();
t_171 = k_strata_kernel_aggregates_value_in_a4b03f67_u(a0, t_170, cp_153);
return Tstrata_kernel_aggregates_Row { f_0: t_151, f_1: t_166, f_2: t_171 };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_155(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>> {
let mut t_160: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>);
let mut t_161: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_162: u64 = 0u64;
let mut t_163: u64 = 0u64;
t_160 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_156(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>) };
t_161 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_162 = 0u64;
t_163 = (a0.len() as u64);
'l_L_164: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_162) >= (t_163)) as u8)) != 0 {
break 'l_L_164;
} else {
}
{ let __v = (&*(t_160.clone()))(a0[__nm_ix(t_162)].clone()); __nm_push("strata.kernel.aggregates.run/loop0", &mut t_161, __v); }
t_162 = (t_162).wrapping_add(1u64);
}
return t_161;
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_156(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_07de8b64 {
let mut t_157: u8 = 0u8;
let mut t_158: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_159: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
t_157 = k_strata_kernel_types_Value_is_null_1f043704(a0.clone());
if (t_157) != 0 {
t_158 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_159 = Tstd_Tuple2_07de8b64 { f_0: 1u8, f_1: t_158 };
} else {
r_159 = Tstd_Tuple2_07de8b64 { f_0: 0u8, f_1: a0 };
}
return r_159;
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_67(mut cp_68: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_71: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_69 = a0.f_0.clone();
t_70 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_68, t_69);
t_71 = a0.f_1.clone();
return k_strata_kernel_aggregates_matches_0beed152_u(t_70, t_71);
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_7(mut cp_8: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_9 = a0.f_0.clone();
t_10 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_8, t_9);
t_11 = a0.f_1.clone();
return k_strata_kernel_aggregates_matches_0beed152_u(t_10, t_11);
}

pub fn k_strata_kernel_aggregates_value_in_a4b03f67_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Option_e67dac91, mut a2: Tstd_Map_a09e0c29) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_265ff280 = Tstd_Option_265ff280::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_6: u8 = 0u8;
let mut r_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_9: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_10: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_0 = __f0.clone();
x_1 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, v_0.clone());
t_2 = k_strata_kernel_types_Value_is_null_1f043704(x_1.clone());
if (t_2) != 0 {
r_9 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
} else {
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_3a4410c1_u(t_3, a2, v_0);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_265ff280::C0 => {
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_types_FieldType_admits_1f78a871_u(v_5, x_1.clone());
if (t_6) != 0 {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_1)) };
} else {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("automations-define");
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

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>) };
}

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
r_311 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_41 = __nm_blt(x_39, x_20);
if (t_41) != 0 {
r_310 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_42 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_types_QueryId_cmp_af888ddf_u(v_42, v_43);
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_45 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_45 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_45 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_45;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_46 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_47 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_48 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_49 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_50 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_61 = __f0.clone();
r_62 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_62;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_63 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_64 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_65 = __f0.clone();
t_66 = k_strata_types_PolicyId_cmp_5090e73e_u(v_63, v_65);
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_67 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_67 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_67 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_67;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_68 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_69 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_70 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_71 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_82 = __f0.clone();
r_83 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_83;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_84 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_85 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_86 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_84, v_87);
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_89 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_89 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_89 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_89;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_90 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_91 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_92 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_103 = __f0.clone();
r_104 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_104;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_105 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_106 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_107 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_108 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_types_TriggerId_cmp_3c6b0246_u(v_105, v_109);
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_111 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_111 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_111 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_111;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_112 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_113 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_124 = __f0.clone();
r_125 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_125;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_126 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_127 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_128 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_129 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_130 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_131 = __f0.clone();
t_132 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_126, v_131);
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_133 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_133 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_133 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_133;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_134 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_137 = __f0.clone();
v_138 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_145 = __f0.clone();
r_146 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_146;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_147 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_148 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_149 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_150 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_151 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_152 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_153 = __f0.clone();
t_154 = k_strata_types_ViewId_cmp_1ee8baad_u(v_147, v_153);
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_155 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_155 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_155 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_155;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_158 = __f0.clone();
v_159 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_160 = __f0.clone();
v_161 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_162 = __f0.clone();
v_163 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_164 = __f0.clone();
v_165 = __f1.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_166 = __f0.clone();
r_167 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_167;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_170 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_171 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_172 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_173 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_174 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_175 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_176 = __f0.clone();
v_177 = __f1.clone();
t_178 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_168, v_176);
{ let __nm_s = t_178;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_181 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_179 = k_strata_types_ConstraintId_cmp_19766963_u(v_169, v_177);
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_180 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_180 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_180 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_181 = r_180;
}
__nm_Tstd_Ordering::C2 => {
r_181 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_181;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_186 = __f0.clone();
v_187 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_188 = __f0.clone();
v_189 = __f1.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_190 = __f0.clone();
r_191 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_191;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_192 = __f0.clone();
v_193 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_194 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_195 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_196 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_197 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_198 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_199 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_200 = __f0.clone();
v_201 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_202 = __f0.clone();
v_203 = __f1.clone();
t_204 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_192, v_202);
{ let __nm_s = t_204;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_207 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_205 = k_strata_types_ConstraintId_cmp_19766963_u(v_193, v_203);
{ let __nm_s = t_205;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_206 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_206 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_206 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
}
__nm_Tstd_Ordering::C2 => {
r_207 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_207;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_208 = __f0.clone();
v_209 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_210 = __f0.clone();
v_211 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_214 = __f0.clone();
r_215 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_215;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_216 = __f0.clone();
v_217 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_218 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_219 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_220 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_221 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_222 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_223 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_224 = __f0.clone();
v_225 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_226 = __f0.clone();
v_227 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_228 = __f0.clone();
v_229 = __f1.clone();
t_230 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_216, v_228);
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_233 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_231 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_217, v_229);
{ let __nm_s = t_231;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_232 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_232 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_232 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
}
__nm_Tstd_Ordering::C2 => {
r_233 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_233;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_234 = __f0.clone();
v_235 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_236 = __f0.clone();
v_237 = __f1.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_238 = __f0.clone();
r_239 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_239;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_240 = __f0.clone();
v_241 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_242 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_243 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_244 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_245 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_246 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_247 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_248 = __f0.clone();
v_249 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_250 = __f0.clone();
v_251 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_252 = __f0.clone();
v_253 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_254 = __f0.clone();
v_255 = __f1.clone();
t_256 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_240, v_254);
{ let __nm_s = t_256;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_259 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_257 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_241, v_255);
{ let __nm_s = t_257;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_258 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_258 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_258 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_259 = r_258;
}
__nm_Tstd_Ordering::C2 => {
r_259 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_263 = r_259;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_260 = __f0.clone();
v_261 = __f1.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_262 = __f0.clone();
r_263 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_263;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_264 = __f0.clone();
v_265 = __f1.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_266 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_267 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_268 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_269 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_270 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_271 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_272 = __f0.clone();
v_273 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_274 = __f0.clone();
v_275 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_276 = __f0.clone();
v_277 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_278 = __f0.clone();
v_279 = __f1.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_280 = __f0.clone();
v_281 = __f1.clone();
t_282 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_264, v_280);
{ let __nm_s = t_282;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_285 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_283 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_265, v_281);
{ let __nm_s = t_283;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_284 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_284 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_284 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_285 = r_284;
}
__nm_Tstd_Ordering::C2 => {
r_285 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_285;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_286 = __f0.clone();
r_287 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_287;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_288 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_289 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_290 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_291 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_292 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_293 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_294 = __f0.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_295 = __f0.clone();
v_296 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_297 = __f0.clone();
v_298 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_299 = __f0.clone();
v_300 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_301 = __f0.clone();
v_302 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_303 = __f0.clone();
v_304 = __f1.clone();
r_308 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_305 = __f0.clone();
t_306 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_288, v_305);
{ let __nm_s = t_306;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_307 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_307 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_307 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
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

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
let mut v_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_1));
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("policy ")), &*(t_3));
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("workflow ")), &*(t_5));
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("trigger ")), &*(t_7));
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_9));
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("view ")), &*(t_11));
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = v_12.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("constraint ")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(".")));
t_17 = v_13.f_0.clone();
r_44 = __nm_cat(&*(t_16), &*(t_17));
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
t_20 = v_18.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("unique constraint ")), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(".")));
t_23 = v_19.f_0.clone();
r_44 = __nm_cat(&*(t_22), &*(t_23));
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = v_24.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("read rule of ")), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(".")));
t_29 = v_25.f_0.clone();
r_44 = __nm_cat(&*(t_28), &*(t_29));
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
t_32 = v_30.f_0.clone();
t_33 = __nm_cat(&*(Arc::<str>::from("computed field ")), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(".")));
t_35 = v_31.f_0.clone();
r_44 = __nm_cat(&*(t_34), &*(t_35));
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
t_38 = v_36.f_0.clone();
t_39 = __nm_cat(&*(Arc::<str>::from("reference ")), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(".")));
t_41 = v_37.f_0.clone();
r_44 = __nm_cat(&*(t_40), &*(t_41));
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_42 = __f0.clone();
t_43 = v_42.f_0.clone();
r_44 = __nm_cat(&*(Arc::<str>::from("settings of ")), &*(t_43));
}
_ => {
__nm_trap();
}
}
}
return r_44;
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
let mut t_4: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_9: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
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
t_4 = k_std_set_empty_dda9c184();
r_9 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(v_3, v_1, a3, a0, t_4, a4, 0u32);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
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
v_10 = __f0.clone();
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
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

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(mut a0: Tstrata_types_FieldId, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId, mut a3: Tstrata_kernel_rules_Lookup, mut a4: Tstd_Set_bfa29576, mut a5: Tstrata_types_RecordId, mut a6: u32) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: u8 = 0u8;
let mut t_1: u32 = 0u32;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: u32 = 0u32;
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_18: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_19: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_20: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_32: i64 = 0i64;
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_50: i64 = 0i64;
let mut t_51: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_60: u32 = 0u32;
let mut v_61: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_70: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_71: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_74: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_75: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_76: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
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
r_76 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
} else {
t_1 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_2 = (((a6) == (t_1)) as u8);
if (t_2) != 0 {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_4 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_5 = __nm_bofu(((t_4) as u128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the walk is longer than ")), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" hops")));
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_8);
r_75 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_9)) };
} else {
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_4921f2be_u(t_10, a4.clone(), a5.clone());
if (t_11) != 0 {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = a0.f_0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the references through ")), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" form a cycle")));
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_15);
r_74 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_16)) };
} else {
t_17 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_18 = k_std_set_insert_52a42234_u(t_17, a4, a5.clone());
t_19 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a3.clone(), a1.clone(), a5);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_20 = __f0.clone();
{ let __nm_s = v_20;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_71 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_21 = __f0.clone();
x_22 = k_strata_kernel_state_Record_get_4ef205d7_u(v_21, a0.clone());
{ let __nm_s = x_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
t_24 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_25 = a0.f_0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" holds ")));
t_28 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_29 = __nm_cat(&*(t_27), &*(t_28));
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(", not a reference")));
t_31 = k_strata_kernel_intent_DomainError_new_996df661_u(t_24, t_30);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_31)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_34 = a0.f_0.clone();
t_35 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" holds ")));
t_37 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(", not a reference")));
t_40 = k_strata_kernel_intent_DomainError_new_996df661_u(t_33, t_39);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_40)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_43 = a0.f_0.clone();
t_44 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_43));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" holds ")));
t_46 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_47 = __nm_cat(&*(t_45), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(", not a reference")));
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_42, t_48);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_49)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_52 = a0.f_0.clone();
t_53 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_52));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" holds ")));
t_55 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(", not a reference")));
t_58 = k_strata_kernel_intent_DomainError_new_996df661_u(t_51, t_57);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_58)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_59 = __f0.clone();
t_60 = (a6).wrapping_add(1u32);
if ((((t_60) < (a6)) as u8)) != 0 {
__nm_fail("strata.kernel.expr.ancestor_walk/loop0", &*(Arc::<str>::from("u32 overflow")));
} else {
}
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = x_18;
tcp_a5 = v_59;
tcp_a6 = t_60;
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
v_61 = __f0.clone();
t_62 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_63 = a0.f_0.clone();
t_64 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" holds ")));
t_66 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_67 = __nm_cat(&*(t_65), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(", not a reference")));
t_69 = k_strata_kernel_intent_DomainError_new_996df661_u(t_62, t_68);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
}
return r_76;
}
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

pub fn k_strata_kernel_expr_holds_7b3c8b1f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_kernel_expr_Scopes = Tstrata_kernel_expr_Scopes::__nm_zero();
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env = Tstrata_kernel_model_core_tenant_rule_language_Env::__nm_zero();
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(a0, t_1);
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

pub fn k_strata_kernel_expr_system_attribute_0b598687_u(mut a0: Tstrata_types_Record, mut a1: Arc<str>) -> Tstd_Option_c822ccc5 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u64 = 0u64;
let mut t_5: i64 = 0i64;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_9: i64 = 0i64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_13: i64 = 0i64;
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_20: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_21: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_22: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_23: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_24: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$id")));
if (t_0) != 0 {
t_1 = a0.f_0.clone();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_1)) };
r_24 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_2)) };
} else {
t_3 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$version")));
if (t_3) != 0 {
t_4 = a0.f_2.clone();
t_5 = ((t_4) as i64);
t_6 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_5)) };
r_23 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_6)) };
} else {
t_7 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
if (t_7) != 0 {
t_8 = a0.f_4.clone();
t_9 = t_8.f_0.clone();
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
r_22 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_10)) };
} else {
t_11 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$updated_at")));
if (t_11) != 0 {
t_12 = a0.f_5.clone();
t_13 = t_12.f_0.clone();
t_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_13)) };
r_21 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_14)) };
} else {
t_15 = __nm_seq(&*(a1), &*(Arc::<str>::from("$created_by")));
if (t_15) != 0 {
t_16 = a0.f_3.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_17 = __f0.clone();
t_18 = v_17.f_0.clone();
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_19)) };
} else {
r_20 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_21 = r_20;
}
r_22 = r_21;
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_holds_DECIDED_RETENTION_MS_51b496bd(mut a0: u8) -> i64 {
return (7776000000u64 as i64);
}

pub fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("holds-define");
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

pub fn k_strata_kernel_holds_intent_of_c57e0e9d(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Intent {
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
let mut r_23: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C18(v_0, v_1, v_2)) };
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(v_3, v_4)) };
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C4(v_5, v_6)) };
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C6(v_7, v_8)) };
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C7(v_9, v_10)) };
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C8(v_11, v_12)) };
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C9(v_13, v_14)) };
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C10(v_15, v_16, v_17)) };
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
v_21 = __f3.clone();
v_22 = __f4.clone();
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

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-configure");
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

pub fn k_strata_kernel_ledger_scope_text_dc8db58d(mut a0: Tstd_Option_19a690c6) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = Arc::<str>::from("");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0.clone();
r_1 = v_0.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_ledger_scope_value_6b18bec3(mut a0: Arc<str>) -> Tstrata_types_LedgerScope {
return Tstrata_types_LedgerScope { f_0: a0 };
}

pub fn k_strata_kernel_read_visible_in_a16c2a52_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_6: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_7: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_8: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_9: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_16: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_0.clone();
t_2 = t_0.f_5.clone();
t_3 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_4 = a2.f_1.clone();
t_5 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_4)) };
t_6 = k_strata_kernel_rules_Subject_stored_2b30de6e(a2);
t_7 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
t_8 = k_strata_kernel_rules_authorize_needing_68404312_u(t_1, t_2, a1, a3, t_3, t_5, t_6, t_7);
t_9 = t_8.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_10 = t_8.f_0.clone();
r_16 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_10)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_11 = __f0.clone();
t_12 = t_8.f_0.clone();
if (t_12) != 0 {
t_13 = t_8.f_0.clone();
r_15 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_13)) };
} else {
t_14 = k_strata_kernel_rules_insufficient_f1fa08ec(v_11);
r_15 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_14)) };
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_Value) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_21: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_22: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a1.clone(), a2.clone(), a3.clone())) };
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_2, x_1.clone());
if (t_3) != 0 {
t_18 = { let __c0 = a2; let __c1 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_4(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = t_0.f_7.clone();
x_21 = k_std_map_get_c0f25c9a_u(t_19, t_20, a1);
{ let __nm_s = x_21;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_23 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_22 = __f0.clone();
r_23 = k_std_map_values_f3310c06(v_22);
}
_ => {
__nm_trap();
}
}
}
t_24 = k_std_array_filter_7cea53a3_u(t_18, r_23);
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_24)) };
} else {
t_25 = k_strata_kernel_rules_insufficient_f1fa08ec(x_1);
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_25)) };
}
return r_26;
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_14(mut cp_15: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_15);
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_4(mut cp_5: Tstrata_types_FieldId, mut cp_7: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut x_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_8: u8 = 0u8;
let mut v_9: i64 = 0i64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: i64 = 0i64;
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_17: u8 = 0u8;
x_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_5);
{ let __nm_s = x_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_8 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_9 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_11 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_13 = __f0.clone();
t_16 = { let __c0 = cp_7; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_14(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_17 = k_std_array_any_8ead2542_u(t_16, v_13);
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_9c2dd50d, mut a3: u32) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_6: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_7: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_8: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_9: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_18: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.clone(), a2.clone(), a3)) };
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = t_0.f_7.clone();
x_6 = k_std_map_get_c0f25c9a_u(t_4, t_5, a1);
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_7 = __f0.clone();
r_8 = k_std_map_values_f3310c06(v_7);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_17 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_18 = k_std_array_filter_7cea53a3_u(t_17, x_9);
t_19 = Big::S(0i64);
t_20 = __nm_bofu((((x_18.len() as u64)) as u128));
t_21 = __nm_bofu(((a3) as u128));
t_22 = k_std_int_min_dc475d91_u(t_20, t_21);
t_23 = __nm_bofu((((x_18.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_23.clone(), t_19.clone()), t_22.clone())))))))) != 0 {
__nm_fail("strata.kernel.rules.Lookup.page_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_24 = __nm_arr_slice("strata.kernel.rules.Lookup.page_of", x_18, ((__nm_btos(t_19)) as u64), ((__nm_btos(t_22)) as u64));
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_24)) };
} else {
t_25 = k_strata_kernel_rules_insufficient_f1fa08ec(x_1);
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_25)) };
}
return r_26;
}

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_l_10(mut cp_11: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut r_16: u8 = 0u8;
{ let __nm_s = cp_11;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_16 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_12 = __f0.clone();
t_13 = a0.f_0.clone();
t_14 = v_12.f_0.clone();
t_15 = t_13.f_0.clone();
r_16 = (((t_14) < (t_15)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_16;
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

pub fn k_strata_kernel_rules_Subject_stored_2b30de6e(mut a0: Tstrata_types_Record) -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0.clone())) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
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
let mut t_12: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_30473c54_u(t_0, a0, a2.clone());
{ let __nm_s = x_1;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_3 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_2 = __f0.clone();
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
t_12 = t_7.f_2.clone();
t_13 = k_std_set_has_f7dc0dff_u(t_11, t_12, a2.clone());
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_15 = t_7.f_3.clone();
r_16 = k_std_set_union_8cc807ba_u(t_14, t_6, t_15);
} else {
r_16 = t_6;
}
t_6 = r_16;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6;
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

pub fn k_strata_kernel_rules_effective_permission_f4c239b6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_3: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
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
t_9 = a0.f_5.clone();
t_10 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(t_9, t_4);
t_3 = k_std_set_union_b5836fc7_u(t_8, t_3, t_10);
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

pub fn k_strata_kernel_rules_missing_error_4c4b271b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_6699705b {
let mut t_0: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_3: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
t_0 = k_strata_kernel_expr_missing_d44c9965_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_3 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_1 = __f0.clone();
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

pub fn k_strata_kernel_rules_role_capabilities_72752e36_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut r_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0, a1);
t_2 = k_std_set_elements_900ebbb8(t_1);
t_3 = Arc::new(Vec::<Arc<str>>::new());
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
match &*__nm_s.v {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_9 = __f0.clone();
r_12 = { let mut __t = t_4; let __v = v_9; __nm_push("strata.kernel.rules.role_capabilities", &mut __t, __v); __t };
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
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

pub fn k_strata_kernel_rules_roles_of_b70b3808_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_a4e5261e {
let mut t_0: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_3: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut t_4: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_11 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_Principal::C1 => {
t_0 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_11 = k_std_set_singleton_da42c43d(t_0);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_5.clone();
x_3 = k_strata_kernel_automation_automation_role_d889f745_u(t_2, v_1.clone());
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
t_4 = a0.f_6.clone();
t_5 = a0.f_5.clone();
x_6 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_4, t_5, v_1);
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_10 = k_std_set_insert_d807bca6_u(t_7, x_6, t_8);
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_9 = __f0.clone();
r_10 = v_9;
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

pub fn k_strata_kernel_schema_Permission_grants_2675fc16(mut a0: Tstrata_types_Permission) -> Arc<Vec<Tstrata_types_Grant>> {
let mut v_0: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_0 = __f0.clone();
t_1 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_2 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_0)) };
r_13 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.schema.Permission.grants", &mut __t, __v); __t };
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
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

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_l_6(mut cp_7: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Grant {
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_7, a0)) };
}

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_TeamDef>> {
let mut t_0: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_1: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_TeamDef>::new());
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_372d457e(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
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

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut v_1: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut x_4: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_6: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
t_0 = a0.f_3.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d6ed177d::C0 => {
r_3 = Tstd_Option_236bd226 { v: Arc::new(__nm_Tstd_Option_236bd226::C0) };
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_98514bb9_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_236bd226::C0 => {
r_6 = Arc::new(Vec::<Tstrata_types_Permission>::new());
}
__nm_Tstd_Option_236bd226::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_9 = t_8;
t_11 = 0u64;
t_12 = (x_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.schema.TenantSchema.grants_of");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = x_7[__nm_ix(t_11)].clone();
t_14 = k_strata_kernel_schema_Permission_grants_2675fc16(t_10);
t_9 = k_std_array_concat_24c5c3a1_u(t_9, t_14);
t_11 = (t_11).wrapping_add(1u64);
}
x_15 = t_9;
t_16 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
return k_std_set_of_array_893d8d87_u(t_16, x_15);
}

pub fn k_strata_kernel_scoped_of_8d431571_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_ScopedRole>> {
let mut t_0: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut r_6: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
t_0 = a0.f_21.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_6 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_1 = __f0.clone();
t_5 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_of_8d431571_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
r_6 = k_std_array_filter_718768e5_u(t_5, v_1);
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_scoped_of_8d431571_u_l_2(mut cp_4: Tstrata_types_PrincipalId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_3 = a0.f_0.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_3, cp_4);
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("setting-define");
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

pub fn k_strata_kernel_summary_Acc_of_e3839de6(mut a0: Tstrata_types_SummaryGroup) -> Tstrata_kernel_summary_Acc {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_6: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut r_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut r_48: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut r_49: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut r_50: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut r_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: u8 = 0u8;
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut r_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut r_67: i128 = 0i128;
let mut x_68: i128 = 0i128;
let mut t_69: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_70: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_71: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_72: Tstrata_types_SummaryCount = Tstrata_types_SummaryCount::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_76: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_77: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_78: i64 = 0i64;
let mut t_79: i128 = 0i128;
let mut x_80: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_81: i64 = 0i64;
let mut t_82: i128 = 0i128;
let mut t_83: i64 = 0i64;
let mut t_84: i128 = 0i128;
t_0 = a0.f_3.clone();
t_1 = k_std_str_bytes_33c0a508(t_0);
t_2 = Big::S(0i64);
t_3 = Big::S(0i64);
t_4 = Big::S(0i64);
t_5 = Tstd_Tuple3_91cd3e37 { f_0: t_2, f_1: t_3, f_2: t_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.Acc.of");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_1[__nm_ix(t_8)].clone();
x_11 = __nm_bofu(((t_7) as u128));
t_12 = Big::S(48i64);
x_13 = __nm_bsub(x_11.clone(), t_12);
t_14 = t_6.f_2.clone();
t_15 = Big::S(3i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
t_17 = t_6.f_0.clone();
t_18 = t_6.f_1.clone();
t_19 = Big::S(3i64);
r_50 = Tstd_Tuple3_91cd3e37 { f_0: t_17, f_1: t_18, f_2: t_19 };
} else {
t_20 = Big::S(48i64);
t_21 = __nm_ble(t_20, x_11.clone());
t_22 = Big::S(57i64);
t_23 = __nm_ble(x_11.clone(), t_22);
t_24 = ((t_21) & (t_23));
if (t_24) != 0 {
t_25 = t_6.f_0.clone();
t_26 = Big::S(10i64);
t_27 = __nm_bmul(t_25, t_26);
t_28 = __nm_badd(t_27, x_13);
t_29 = t_6.f_1.clone();
t_30 = Big::S(2i64);
r_49 = Tstd_Tuple3_91cd3e37 { f_0: t_28, f_1: t_29, f_2: t_30 };
} else {
t_31 = t_6.f_2.clone();
t_32 = Big::S(0i64);
t_33 = __nm_beq(t_31, t_32);
t_34 = Big::S(43i64);
t_35 = __nm_beq(x_11.clone(), t_34);
t_36 = Big::S(45i64);
t_37 = __nm_beq(x_11.clone(), t_36);
t_38 = ((t_35) | (t_37));
t_39 = ((t_33) & (t_38));
if (t_39) != 0 {
t_40 = t_6.f_0.clone();
t_41 = Big::S(45i64);
t_42 = __nm_beq(x_11, t_41);
if (t_42) != 0 {
r_43 = Big::S(1i64);
} else {
r_43 = t_6.f_1.clone();
}
t_44 = Big::S(1i64);
r_48 = Tstd_Tuple3_91cd3e37 { f_0: t_40, f_1: r_43, f_2: t_44 };
} else {
t_45 = t_6.f_0.clone();
t_46 = t_6.f_1.clone();
t_47 = Big::S(3i64);
r_48 = Tstd_Tuple3_91cd3e37 { f_0: t_45, f_1: t_46, f_2: t_47 };
}
r_49 = r_48;
}
r_50 = r_49;
}
t_6 = r_50;
t_8 = (t_8).wrapping_add(1u64);
}
t_51 = t_6.f_2.clone();
t_52 = Big::S(2i64);
t_53 = __nm_beq(t_51, t_52);
t_54 = t_6.f_0.clone();
t_55 = t_6.f_1.clone();
t_56 = Big::S(1i64);
t_57 = __nm_beq(t_55, t_56);
if (t_57) != 0 {
r_58 = __nm_blit("170141183460469231731687303715884105728");
} else {
r_58 = __nm_blit("170141183460469231731687303715884105727");
}
t_59 = __nm_ble(t_54, r_58);
t_60 = ((t_53) & (t_59));
if (t_60) != 0 {
t_61 = t_6.f_1.clone();
t_62 = Big::S(1i64);
t_63 = __nm_beq(t_61, t_62);
if (t_63) != 0 {
t_64 = t_6.f_0.clone();
r_65 = __nm_bneg(t_64);
} else {
r_65 = t_6.f_0.clone();
}
if (((__nm_blt(r_65.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), r_65.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.of", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_67 = ((__nm_btos(r_65)) as i128);
} else {
t_66 = Big::S(0i64);
if (((__nm_blt(t_66.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_66.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.of", &*(Arc::<str>::from("i128 out of range")));
} else {
}
r_67 = ((__nm_btos(t_66)) as i128);
}
x_68 = r_67;
t_69 = a0.f_4.clone();
t_70 = k_std_map_empty_7a2b7f79();
t_71 = t_70;
t_73 = 0u64;
t_74 = (t_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.summary.Acc.of");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_69[__nm_ix(t_73)].clone();
t_76 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_77 = t_72.f_0.clone();
t_78 = t_72.f_1.clone();
t_79 = ((t_78) as i128);
t_71 = k_std_map_insert_a1f5ebd0_u(t_76, t_71, t_77, t_79);
t_73 = (t_73).wrapping_add(1u64);
}
x_80 = t_71;
t_81 = a0.f_1.clone();
t_82 = ((t_81) as i128);
t_83 = a0.f_2.clone();
t_84 = ((t_83) as i128);
return Tstrata_kernel_summary_Acc { f_0: t_82, f_1: t_84, f_2: x_68, f_3: x_80 };
}

pub fn k_strata_kernel_summary_DAY_MS_f8ff4cff(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_summary_admitted_626bdf3f_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId, mut a2: Tstd_Map_a09e0c29) -> Tstd_Option_c822ccc5 {
let mut x_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_265ff280 = Tstd_Option_265ff280::__nm_zero();
let mut v_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_5: u8 = 0u8;
let mut r_6: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
x_0 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, a1.clone());
t_1 = k_strata_kernel_types_Value_is_null_1f043704(x_0.clone());
if (t_1) != 0 {
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
} else {
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_3a4410c1_u(t_2, a2, a1);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_265ff280::C0 => {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_types_FieldType_admits_1f78a871_u(v_4, x_0.clone());
if (t_5) != 0 {
r_6 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_0)) };
} else {
r_6 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
return r_8;
}

pub fn k_strata_kernel_summary_answer_94a35133_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_8: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_9: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_10: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut r_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut x_18: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_19: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_24: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_25: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_28: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_38: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_39: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_40: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_41: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_42: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_43: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_44: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_45: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_46: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_46 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
x_2 = v_1.f_5.clone();
x_3 = a2.f_1.clone();
x_4 = k_strata_kernel_summary_served_key_98acb0bd_u(x_2.clone(), a1);
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_45 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = k_strata_kernel_summary_declared_36903441(x_2.clone());
t_8 = k_std_map_get_fde456ee_u(t_6, t_7, v_5.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_44 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_9 = __f0.clone();
x_10 = v_9.f_2.clone();
t_11 = k_strata_kernel_summary_in_audience_17598c2d_u(v_1.clone(), x_10, x_3);
t_12 = ((t_11) ^ (1u8));
t_13 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_2.clone(), v_9.clone());
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_14 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_15 = __f0.clone();
r_16 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_17 = ((t_12) | (r_16));
if (t_17) != 0 {
r_43 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
} else {
x_18 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_5.clone())) };
t_19 = a0.f_2.clone();
t_20 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_19, x_18.clone());
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
t_22 = k_strata_kernel_rules_insufficient_f1fa08ec(x_18);
t_23 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_22)) };
r_42 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_23)) };
} else {
t_24 = v_1.f_10.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_41 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_std_map_get_38819e79_u(t_26, v_25, v_5);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_40 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_1.clone();
t_30 = ((t_29) ^ (1u8));
t_31 = x_2.f_0.clone();
t_32 = t_31.f_0.clone();
t_33 = v_28.f_0.clone();
t_34 = t_33.f_0.clone();
t_35 = (((t_32) < (t_34)) as u8);
t_36 = ((t_30) | (t_35));
if (t_36) != 0 {
r_39 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
} else {
t_37 = v_1.f_2.clone();
t_38 = k_strata_kernel_summary_result_of_5ae99368_u(x_2, v_9, v_28, t_37);
r_39 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_38)) };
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
r_43 = r_42;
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
return r_46;
}

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u(mut a0: Tstrata_types_TimeBucket, mut a1: i64) -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_4: i64 = 0i64;
let mut r_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut x_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut x_19: i64 = 0i64;
let mut t_20: Tstrata_types_TimeBucketUnit = Tstrata_types_TimeBucketUnit::__nm_zero();
let mut x_21: Big = Big::default();
let mut t_22: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_23: u32 = 0u32;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut r_26: Big = Big::default();
let mut x_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut x_34: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut r_37: i64 = 0i64;
let mut x_38: i64 = 0i64;
let mut x_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut x_52: Big = Big::default();
t_0 = Big::S(1440i64);
t_1 = __nm_bneg(t_0);
t_2 = Big::S(1440i64);
t_3 = a0.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_5 = Big::S(0i64);
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_4 = __f0.clone();
r_5 = __nm_bofs(((v_4) as i128));
}
_ => {
__nm_trap();
}
}
}
t_6 = k_std_int_min_dc475d91_u(t_2, r_5);
x_7 = k_std_int_max_e3d80f03_u(t_1, t_6);
t_8 = Big::S(60000i64);
x_9 = __nm_bmul(x_7, t_8);
t_10 = __nm_blit("9223372036854775808");
t_11 = __nm_bneg(t_10);
t_12 = Big::S(9223372036854775807i64);
t_13 = __nm_bofs(((a1) as i128));
t_14 = __nm_badd(t_13, x_9.clone());
t_15 = k_std_int_min_dc475d91_u(t_12, t_14);
x_16 = k_std_int_max_e3d80f03_u(t_11, t_15);
if (((__nm_blt(x_16.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_16.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_17 = ((__nm_btos(x_16)) as i64);
t_18 = k_strata_kernel_summary_DAY_MS_f8ff4cff(0u8);
x_19 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_17, t_18);
t_20 = a0.f_0.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_37 = x_19;
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
x_21 = __nm_bofs(((x_19) as i128));
t_22 = a0.f_2.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_26 = Big::S(0i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_23 = __f0.clone();
t_24 = __nm_bofu(((v_23) as u128));
t_25 = Big::S(6i64);
r_26 = k_std_int_min_dc475d91_u(t_24, t_25);
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = Big::S(3i64);
t_29 = __nm_badd(x_21.clone(), t_28);
t_30 = __nm_bsub(t_29, x_27);
t_31 = Big::S(7i64);
t_32 = k_std_int_rem_euclid_cb15806e_u(t_30, t_31);
t_33 = __nm_bsub(x_21, t_32);
if (((__nm_blt(t_33.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_37 = ((__nm_btos(t_33)) as i64);
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
x_34 = k_strata_kernel_summary_civil_from_days_7537ac48(x_19);
t_35 = x_34.f_0.clone();
t_36 = x_34.f_1.clone();
r_37 = k_strata_kernel_summary_days_from_civil_f9583f43_u(t_35, t_36, (1u64 as i64));
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
x_39 = __nm_bofs(((x_38) as i128));
t_40 = __nm_blit("9223372036854775808");
t_41 = __nm_bneg(t_40);
t_42 = Big::S(9223372036854775807i64);
t_43 = Big::S(86400000i64);
t_44 = __nm_bmul(x_39, t_43);
t_45 = k_std_int_min_dc475d91_u(t_42, t_44);
x_46 = k_std_int_max_e3d80f03_u(t_41, t_45);
t_47 = __nm_blit("9223372036854775808");
t_48 = __nm_bneg(t_47);
t_49 = Big::S(9223372036854775807i64);
t_50 = __nm_bsub(x_46, x_9);
t_51 = k_std_int_min_dc475d91_u(t_49, t_50);
x_52 = k_std_int_max_e3d80f03_u(t_48, t_51);
if (((__nm_blt(x_52.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_52.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(x_52)) as i64);
}

pub fn k_strata_kernel_summary_civil_from_days_7537ac48(mut a0: i64) -> Tstd_Tuple2_ebe226a8 {
let mut t_0: i64 = 0i64;
let mut x_1: i64 = 0i64;
let mut x_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut x_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut x_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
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
let mut t_24: i64 = 0i64;
let mut t_25: i64 = 0i64;
let mut r_26: i64 = 0i64;
let mut x_27: i64 = 0i64;
let mut t_28: i64 = 0i64;
let mut t_29: i64 = 0i64;
let mut t_30: u8 = 0u8;
let mut r_31: i64 = 0i64;
let mut t_32: i64 = 0i64;
let mut x_33: i64 = 0i64;
t_0 = (a0).wrapping_add((719468u64 as i64));
if ((((((((a0) ^ (t_0))) & ((((719468u64 as i64)) ^ (t_0))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_1 = t_0;
x_2 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_1, (146097u64 as i64));
t_3 = (x_2).wrapping_mul((146097u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_3) / (x_2))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_4 = (x_1).wrapping_sub(t_3);
if ((((((((x_1) ^ (t_3))) & (((x_1) ^ (t_4))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_5 = t_4;
if (((((1460u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((1460u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_6 = ((x_5) / ((1460u64 as i64)));
t_7 = (x_5).wrapping_sub(t_6);
if ((((((((x_5) ^ (t_6))) & (((x_5) ^ (t_7))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((36524u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((36524u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_8 = ((x_5) / ((36524u64 as i64)));
t_9 = (t_7).wrapping_add(t_8);
if ((((((((t_7) ^ (t_9))) & (((t_8) ^ (t_9))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((146096u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((146096u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_10 = ((x_5) / ((146096u64 as i64)));
t_11 = (t_9).wrapping_sub(t_10);
if ((((((((t_9) ^ (t_10))) & (((t_9) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((365u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_12 = ((t_11) / ((365u64 as i64)));
t_13 = ((365u64 as i64)).wrapping_mul(x_12);
if (((((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_12) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if (((((365u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_13) / ((365u64 as i64)))) != (x_12)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_14 = ((x_12) / ((4u64 as i64)));
t_15 = (t_13).wrapping_add(t_14);
if ((((((((t_13) ^ (t_15))) & (((t_14) ^ (t_15))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_16 = ((x_12) / ((100u64 as i64)));
t_17 = (t_15).wrapping_sub(t_16);
if ((((((((t_15) ^ (t_16))) & (((t_15) ^ (t_17))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_18 = (x_5).wrapping_sub(t_17);
if ((((((((x_5) ^ (t_17))) & (((x_5) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_19 = t_18;
t_20 = ((5u64 as i64)).wrapping_mul(x_19);
if (((((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_19) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if (((((5u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_20) / ((5u64 as i64)))) != (x_19)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_21 = (t_20).wrapping_add((2u64 as i64));
if ((((((((t_20) ^ (t_21))) & ((((2u64 as i64)) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((153u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_21) == ((9223372036854775808u64 as i64))) as u8)) & (((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_22 = ((t_21) / ((153u64 as i64)));
t_23 = (((x_22) < ((10u64 as i64))) as u8);
if (t_23) != 0 {
t_24 = (x_22).wrapping_add((3u64 as i64));
if ((((((((x_22) ^ (t_24))) & ((((3u64 as i64)) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_26 = t_24;
} else {
t_25 = (x_22).wrapping_sub((9u64 as i64));
if ((((((((x_22) ^ ((9u64 as i64)))) & (((x_22) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_26 = t_25;
}
x_27 = r_26;
t_28 = (x_2).wrapping_mul((400u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((400u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_28) / (x_2))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_29 = (x_12).wrapping_add(t_28);
if ((((((((x_12) ^ (t_29))) & (((t_28) ^ (t_29))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_30 = (((x_27) <= ((2u64 as i64))) as u8);
if (t_30) != 0 {
r_31 = (1u64 as i64);
} else {
r_31 = (0u64 as i64);
}
t_32 = (t_29).wrapping_add(r_31);
if ((((((((t_29) ^ (t_32))) & (((r_31) ^ (t_32))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_33 = t_32;
return Tstd_Tuple2_ebe226a8 { f_0: x_33, f_1: x_27 };
}

pub fn k_strata_kernel_summary_days_from_civil_f9583f43_u(mut a0: i64, mut a1: i64, mut a2: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut t_1: i64 = 0i64;
let mut r_2: i64 = 0i64;
let mut x_3: i64 = 0i64;
let mut x_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut x_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut x_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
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
let mut t_21: i64 = 0i64;
let mut x_22: i64 = 0i64;
let mut t_23: i64 = 0i64;
let mut t_24: i64 = 0i64;
let mut t_25: i64 = 0i64;
t_0 = (((a1) <= ((2u64 as i64))) as u8);
if (t_0) != 0 {
t_1 = (a0).wrapping_sub((1u64 as i64));
if ((((((((a0) ^ ((1u64 as i64)))) & (((a0) ^ (t_1))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_2 = t_1;
} else {
r_2 = a0;
}
x_3 = r_2;
x_4 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_3, (400u64 as i64));
t_5 = (x_4).wrapping_mul((400u64 as i64));
if ((((((x_4) == ((18446744073709551615u64 as i64))) as u8)) & (((((400u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_5) / (x_4))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_6 = (x_3).wrapping_sub(t_5);
if ((((((((x_3) ^ (t_5))) & (((x_3) ^ (t_6))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_7 = t_6;
t_8 = (a1).wrapping_add((9u64 as i64));
if ((((((((a1) ^ (t_8))) & ((((9u64 as i64)) ^ (t_8))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((12u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((12u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_9 = ((t_8) % ((12u64 as i64)));
t_10 = ((153u64 as i64)).wrapping_mul(x_9);
if (((((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_9) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if (((((153u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_10) / ((153u64 as i64)))) != (x_9)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_11 = (t_10).wrapping_add((2u64 as i64));
if ((((((((t_10) ^ (t_11))) & ((((2u64 as i64)) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((5u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_12 = ((t_11) / ((5u64 as i64)));
t_13 = (t_12).wrapping_add(a2);
if ((((((((t_12) ^ (t_13))) & (((a2) ^ (t_13))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_14 = (t_13).wrapping_sub((1u64 as i64));
if ((((((((t_13) ^ ((1u64 as i64)))) & (((t_13) ^ (t_14))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_15 = t_14;
t_16 = (x_7).wrapping_mul((365u64 as i64));
if ((((((x_7) == ((18446744073709551615u64 as i64))) as u8)) & (((((365u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_7) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_16) / (x_7))) != ((365u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_17 = ((x_7) / ((4u64 as i64)));
t_18 = (t_16).wrapping_add(t_17);
if ((((((((t_16) ^ (t_18))) & (((t_17) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_19 = ((x_7) / ((100u64 as i64)));
t_20 = (t_18).wrapping_sub(t_19);
if ((((((((t_18) ^ (t_19))) & (((t_18) ^ (t_20))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_21 = (t_20).wrapping_add(x_15);
if ((((((((t_20) ^ (t_21))) & (((x_15) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_22 = t_21;
t_23 = (x_4).wrapping_mul((146097u64 as i64));
if ((((((x_4) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_23) / (x_4))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
} else {
}
}
t_24 = (t_23).wrapping_add(x_22);
if ((((((((t_23) ^ (t_24))) & (((x_22) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_25 = (t_24).wrapping_sub((719468u64 as i64));
if ((((((((t_24) ^ ((719468u64 as i64)))) & (((t_24) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*(Arc::<str>::from("i64 overflow")));
} else {
}
return t_25;
}

pub fn k_strata_kernel_summary_declared_36903441(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_e838bb02 {
let mut t_0: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_3: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_4: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_9: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_11: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_17: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_18: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_19: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_20: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_25: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut r_26: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut r_27: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
t_0 = a0.f_8.clone();
t_1 = k_std_map_entries_0d6dd72b(t_0);
t_2 = k_std_map_empty_5253eb1d();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.summary.declared");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_1.clone();
t_9 = t_8.f_6.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_27 = t_3;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_10 = __f0.clone();
t_11 = t_3;
t_13 = 0u64;
t_14 = (v_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.summary.declared");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10[__nm_ix(t_13)].clone();
t_16 = t_12.f_9.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_26 = t_11;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_4.f_0.clone();
t_19 = t_12.f_0.clone();
t_20 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_21 = t_18.f_0.clone();
t_22 = t_19.f_0.clone();
t_23 = k_strata_kernel_summary_key_fbce29db_u(t_21, t_22);
t_24 = t_4.f_1.clone();
t_25 = Tstrata_kernel_summary_Declared { f_0: t_24, f_1: t_12, f_2: v_17 };
r_26 = k_std_map_insert_72ef31d5_u(t_20, t_11, t_23, t_25);
}
_ => {
__nm_trap();
}
}
}
t_11 = r_26;
t_13 = (t_13).wrapping_add(1u64);
}
r_27 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_27;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_2: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_11: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_12: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_13: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut r_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_44: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_57: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut r_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut r_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_68: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut r_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_77: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut r_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_85: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut r_93: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut v_94: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_97: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: u64 = 0u64;
let mut t_100: u64 = 0u64;
let mut v_102: u8 = 0u8;
let mut t_103: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_106: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_107: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_108: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_110: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_117: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_118: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_119: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_120: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_123: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_124: u8 = 0u8;
let mut t_125: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_128: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_129: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_132: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_134: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_135: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_136: u8 = 0u8;
let mut t_137: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_138: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_143: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_144: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_145: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_146: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_148: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_150: u64 = 0u64;
let mut t_151: u64 = 0u64;
let mut v_153: u8 = 0u8;
let mut t_154: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_155: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_156: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_157: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_158: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut r_162: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_163: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_164: Arc<str> = Arc::<str>::from("");
let mut r_165: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_166: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_167: u8 = 0u8;
let mut t_168: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: u8 = 0u8;
let mut t_172: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_173: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_174: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_175: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_176: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_177: u64 = 0u64;
let mut t_178: u64 = 0u64;
let mut v_180: u8 = 0u8;
let mut t_181: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_182: u8 = 0u8;
let mut t_183: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_184: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_185: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_186: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_187: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_188: u8 = 0u8;
let mut x_189: u8 = 0u8;
let mut t_190: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_191: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_193: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_194: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_195: u64 = 0u64;
let mut t_196: u64 = 0u64;
let mut v_198: u8 = 0u8;
let mut t_199: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_200: u8 = 0u8;
let mut t_201: u8 = 0u8;
let mut t_202: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_203: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_204: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_205: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_206: u8 = 0u8;
let mut t_207: u8 = 0u8;
let mut t_208: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_209: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_210: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_211: u8 = 0u8;
let mut t_212: u8 = 0u8;
let mut t_213: u8 = 0u8;
let mut t_214: u8 = 0u8;
let mut t_215: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_217: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut r_224: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut r_225: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_226: Arc<str> = Arc::<str>::from("");
let mut r_227: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_228: u8 = 0u8;
let mut t_229: u8 = 0u8;
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut r_236: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_237: Arc<str> = Arc::<str>::from("");
let mut r_238: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_239: Arc<str> = Arc::<str>::from("");
let mut r_240: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_241: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut r_243: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_244: Arc<str> = Arc::<str>::from("");
let mut r_245: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_246: Arc<str> = Arc::<str>::from("");
let mut r_247: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_248: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_249: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_250: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = a1.f_2.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = a0.f_1.clone();
t_5 = t_0.f_1.clone();
t_6 = k_std_map_get_72d7be2b_u(t_3, t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_7 = t_0.f_1.clone();
t_8 = t_7.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_8));
r_250 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_9)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_10 = __f0.clone();
x_11 = v_10.f_2.clone();
t_12 = t_1.f_1.clone();
t_13 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) };
t_14 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_12, t_13);
if (t_14) != 0 {
r_249 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::<str>::from("a top list is not maintained"))) };
} else {
t_15 = t_0.f_3.clone();
t_16 = k_std_set_size_09cafd70(t_15);
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
t_20 = t_0.f_0.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" takes parameters")));
r_248 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_23)) };
} else {
t_24 = t_0.f_2.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = t_1.f_2.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_30 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_27 = __f0.clone();
t_28 = Arc::new(Vec::<Arc<str>>::new());
t_29 = v_27.f_0.clone();
r_30 = { let mut __t = t_28; let __v = t_29; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_31 = t_1.f_3.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_35 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_32 = __f0.clone();
t_33 = Arc::new(Vec::<Arc<str>>::new());
t_34 = v_32.f_0.clone();
r_35 = { let mut __t = t_33; let __v = t_34; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_36 = k_std_array_concat_2da9cacc_u(r_30, r_35);
t_37 = t_1.f_4.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_41 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_38 = __f0.clone();
t_39 = Arc::new(Vec::<Arc<str>>::new());
t_40 = v_38.f_0.clone();
r_41 = { let mut __t = t_39; let __v = t_40; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_42 = k_std_array_concat_2da9cacc_u(t_36, r_41);
t_43 = t_0.f_7.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_51 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_44 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_45(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_47 = Arc::new(Vec::<Arc<str>>::new());
t_48 = 0u64;
t_49 = (v_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
{ let __v = (&*(t_46.clone()))(v_44[__nm_ix(t_48)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_47, __v); }
t_48 = (t_48).wrapping_add(1u64);
}
r_51 = t_47;
}
_ => {
__nm_trap();
}
}
}
t_52 = k_std_array_concat_2da9cacc_u(t_42, r_51);
t_53 = k_std_set_of_array_7ceb5b19_u(t_25, t_52);
r_93 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_53)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_54 = __f0.clone();
t_55 = k_strata_kernel_summary_non_local_28e81b01(v_54.clone());
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_56 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_57 = t_1.f_2.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_61 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_58 = __f0.clone();
t_59 = Arc::new(Vec::<Arc<str>>::new());
t_60 = v_58.f_0.clone();
r_61 = { let mut __t = t_59; let __v = t_60; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_62 = t_1.f_3.clone();
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_66 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_63 = __f0.clone();
t_64 = Arc::new(Vec::<Arc<str>>::new());
t_65 = v_63.f_0.clone();
r_66 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_67 = k_std_array_concat_2da9cacc_u(r_61, r_66);
t_68 = t_1.f_4.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_72 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_69 = __f0.clone();
t_70 = Arc::new(Vec::<Arc<str>>::new());
t_71 = v_69.f_0.clone();
r_72 = { let mut __t = t_70; let __v = t_71; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_73 = k_std_array_concat_2da9cacc_u(t_67, r_72);
t_74 = t_0.f_7.clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_82 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_75 = __f0.clone();
t_77 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_76(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_78 = Arc::new(Vec::<Arc<str>>::new());
t_79 = 0u64;
t_80 = (v_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
{ let __v = (&*(t_77.clone()))(v_75[__nm_ix(t_79)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_78, __v); }
t_79 = (t_79).wrapping_add(1u64);
}
r_82 = t_78;
}
_ => {
__nm_trap();
}
}
}
t_83 = k_std_array_concat_2da9cacc_u(t_73, r_82);
t_84 = k_std_set_of_array_7ceb5b19_u(t_56, t_83);
t_85 = k_strata_kernel_summary_fields_read_70f95827_u(v_54, t_84);
r_92 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_85)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_86 = __f0.clone();
t_87 = t_0.f_0.clone();
t_88 = t_87.f_0.clone();
t_89 = __nm_cat(&*(Arc::<str>::from("the filter of query ")), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" ")));
t_91 = __nm_cat(&*(t_90), &*(v_86));
r_92 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_91)) };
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
{ let __nm_s = r_93;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
v_94 = __f0.clone();
t_95 = k_std_set_elements_d9bfcab4(v_94);
t_96 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_97 = t_96;
t_99 = 0u64;
t_100 = (t_95.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = t_95[__nm_ix(t_99)].clone();
{ let __nm_s = t_97.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_102 = __f0.clone();
t_103 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_98.clone());
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_104 = __f0.clone();
t_105 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_106 = k_std_map_get_57f6cd71_u(t_105, x_11.clone(), v_104);
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_118 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_107 = __f0.clone();
t_108 = v_107.f_6.clone();
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_117 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_109 = __f0.clone();
t_110 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_111 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_110)) };
t_112 = k_strata_types_Expr_eq_d8adcf0d_u(v_109, t_111);
t_113 = ((t_112) ^ (1u8));
if (t_113) != 0 {
t_114 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_98));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" has a read rule, so readers of the class may see different records")));
r_116 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_115)) };
} else {
r_116 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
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
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_121 = __f0.clone();
r_122 = t_97;
}
_ => {
__nm_trap();
}
}
}
t_97 = r_122;
t_99 = (t_99).wrapping_add(1u64);
}
x_123 = t_97;
{ let __nm_s = x_123.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_124 = __f0.clone();
t_125 = t_1.f_3.clone();
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_128 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_126 = __f0.clone();
t_127 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_128 = { let mut __t = t_127; let __v = v_126; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_129 = t_1.f_4.clone();
{ let __nm_s = t_129;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_132 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_130 = __f0.clone();
t_131 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_132 = { let mut __t = t_131; let __v = v_130; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_133 = k_std_array_concat_02eb6597_u(r_128, r_132);
t_134 = t_1.f_1.clone();
t_135 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) };
t_136 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_134, t_135);
t_137 = t_1.f_1.clone();
t_138 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) };
t_139 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_137, t_138);
t_140 = ((t_136) | (t_139));
if (t_140) != 0 {
t_141 = t_1.f_2.clone();
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_144 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_142 = __f0.clone();
t_143 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
r_144 = { let mut __t = t_143; let __v = v_142; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
} else {
r_145 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
t_146 = k_std_array_concat_02eb6597_u(t_133, r_145);
t_147 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_148 = t_147;
t_150 = 0u64;
t_151 = (t_146.len() as u64);
'l_L_152: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_150) >= (t_151)) as u8)) != 0 {
break 'l_L_152;
} else {
}
t_149 = t_146[__nm_ix(t_150)].clone();
{ let __nm_s = t_148.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_153 = __f0.clone();
t_154 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_155 = k_std_map_get_57f6cd71_u(t_154, x_11.clone(), t_149.clone());
{ let __nm_s = t_155;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_163 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_156 = __f0.clone();
t_157 = v_156.f_7.clone();
{ let __nm_s = t_157;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_162 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_158 = __f0.clone();
t_159 = t_149.f_0.clone();
t_160 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_159));
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" is personal, and a summary keeps its group keys and its minimum or maximum as plain values that cannot be sealed to one subject")));
r_162 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_161)) };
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
r_165 = r_163;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_164 = __f0.clone();
r_165 = t_148;
}
_ => {
__nm_trap();
}
}
}
t_148 = r_165;
t_150 = (t_150).wrapping_add(1u64);
}
x_166 = t_148;
{ let __nm_s = x_166.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_167 = __f0.clone();
t_168 = t_2.f_0.clone();
t_169 = k_std_set_size_906a4d9b(t_168);
t_170 = Big::S(0i64);
t_171 = __nm_beq(t_169, t_170);
if (t_171) != 0 {
r_241 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::<str>::from("the audience names no role"))) };
} else {
t_172 = t_2.f_0.clone();
t_173 = k_std_set_elements_7ed4fff1(t_172);
t_174 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_175 = t_174;
t_177 = 0u64;
t_178 = (t_173.len() as u64);
'l_L_179: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_177) >= (t_178)) as u8)) != 0 {
break 'l_L_179;
} else {
}
t_176 = t_173[__nm_ix(t_177)].clone();
{ let __nm_s = t_175.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_180 = __f0.clone();
t_181 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_182 = k_strata_types_RoleId_eq_72a603d0_u(t_176.clone(), t_181);
t_183 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_184 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0.clone(), t_176.clone());
t_185 = t_0.f_1.clone();
t_186 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
t_187 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_185, t_186)) };
t_188 = k_std_set_has_81408bc7_u(t_183, t_184, t_187);
x_189 = ((t_182) | (t_188));
t_190 = a0.f_6.clone();
t_191 = k_std_map_values_8f64977d(t_190);
t_192 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(x_189)) };
t_193 = t_192;
t_195 = 0u64;
t_196 = (t_191.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
t_194 = t_191[__nm_ix(t_195)].clone();
{ let __nm_s = t_193.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_198 = __f0.clone();
t_199 = t_194.f_1.clone();
t_200 = k_strata_types_RoleId_eq_72a603d0_u(t_199, t_176.clone());
t_201 = ((t_200) ^ (1u8));
t_202 = t_194.f_2.clone();
{ let __nm_s = t_202;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_203 = __f0.clone();
t_204 = t_0.f_1.clone();
r_206 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_203, t_204);
}
__nm_Tstrata_types_Resource::C1 => {
r_206 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_206 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_206 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_205 = __f0.clone();
r_206 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_207 = ((r_206) ^ (1u8));
t_208 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_209 = t_194.f_3.clone();
t_210 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_211 = k_std_set_has_996aac9e_u(t_208, t_209, t_210);
t_212 = ((t_211) ^ (1u8));
t_213 = ((t_207) | (t_212));
t_214 = ((t_201) | (t_213));
if (t_214) != 0 {
r_225 = t_193;
} else {
t_215 = t_194.f_4.clone();
{ let __nm_s = t_215;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_224 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(1u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_216 = __f0.clone();
t_217 = t_194.f_0.clone();
t_218 = t_217.f_0.clone();
t_219 = __nm_cat(&*(Arc::<str>::from("read policy ")), &*(t_218));
t_220 = __nm_cat(&*(t_219), &*(Arc::<str>::from(" of role ")));
t_221 = t_176.f_0.clone();
t_222 = __nm_cat(&*(t_220), &*(t_221));
t_223 = __nm_cat(&*(t_222), &*(Arc::<str>::from(" has a condition")));
r_224 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_223)) };
}
_ => {
__nm_trap();
}
}
}
r_225 = r_224;
}
r_227 = r_225;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_226 = __f0.clone();
r_227 = t_193;
}
_ => {
__nm_trap();
}
}
}
t_193 = r_227;
t_195 = (t_195).wrapping_add(1u64);
}
{ let __nm_s = t_193;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_228 = __f0.clone();
t_229 = ((v_228) ^ (1u8));
if (t_229) != 0 {
t_230 = t_176.f_0.clone();
t_231 = __nm_cat(&*(Arc::<str>::from("role ")), &*(t_230));
t_232 = __nm_cat(&*(t_231), &*(Arc::<str>::from(" may not read every record of ")));
t_233 = t_0.f_1.clone();
t_234 = t_233.f_0.clone();
t_235 = __nm_cat(&*(t_232), &*(t_234));
r_236 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_235)) };
} else {
r_236 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_238 = r_236;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
v_237 = __f0.clone();
r_238 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_237)) };
}
_ => {
__nm_trap();
}
}
}
r_240 = r_238;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_239 = __f0.clone();
r_240 = t_175;
}
_ => {
__nm_trap();
}
}
}
t_175 = r_240;
t_177 = (t_177).wrapping_add(1u64);
}
r_241 = t_175;
}
r_243 = r_241;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_242 = __f0.clone();
r_243 = x_166;
}
_ => {
__nm_trap();
}
}
}
r_245 = r_243;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_244 = __f0.clone();
r_245 = x_123;
}
_ => {
__nm_trap();
}
}
}
r_247 = r_245;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
v_246 = __f0.clone();
r_247 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_246)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_247;
}
r_249 = r_248;
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
return r_250;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_45(mut a0: Tstrata_types_FieldId) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_76(mut a0: Tstrata_types_FieldId) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut t_49: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
t_49 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_summary_fields_read_70f95827_u_l_0(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
return k_strata_kernel_aggregates_walk_312ba010_u(a0, t_49, a1);
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_0(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_summary_fields_read_70f95827_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_1(mut cp_3: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut v_38: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_2 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_6, cp_3, v_5);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_10, cp_3, v_8);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_11 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C4 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C5 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_12 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_13 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_14 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_15 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_22 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_23 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_28 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_29 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_30 = __f0.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
v_34 = __f3.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_47 = __f0.clone();
r_48 = cp_3;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_floor_div_dc1e7331_u(mut a0: i64, mut a1: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut r_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut r_7: i64 = 0i64;
let mut r_8: i64 = 0i64;
let mut r_9: i64 = 0i64;
t_0 = (((a1) == ((0u64 as i64))) as u8);
if (t_0) != 0 {
__nm_fail("strata.kernel.summary.floor_div", &*(Arc::<str>::from("attempt to divide by zero")));
r_9 = r_1;
} else {
t_2 = __nm_bofs(((a0) as i128));
t_3 = __nm_bofs(((a1) as i128));
x_4 = k_std_int_div_euclid_e279a2e8_u(t_2, t_3);
t_5 = Big::S(9223372036854775807i64);
t_6 = __nm_ble(x_4.clone(), t_5);
if (t_6) != 0 {
if (((__nm_blt(x_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.floor_div", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_8 = ((__nm_btos(x_4)) as i64);
} else {
__nm_fail("strata.kernel.summary.floor_div", &*(Arc::<str>::from("attempt to divide with overflow")));
r_8 = r_7;
}
r_9 = r_8;
}
return r_9;
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29) -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> {
let mut t_0: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_4: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut x_9: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_10: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_11: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_16: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_21: u8 = 0u8;
let mut t_22: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_23: i64 = 0i64;
let mut t_24: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_27: i64 = 0i64;
let mut t_28: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut t_37: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_40: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_47: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_48: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_49: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut x_50: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_56: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_57: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_73: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut r_77: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
t_0 = Arc::new(Vec::<Tstd_Option_e67dac91>::new());
t_1 = a1.f_3.clone();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
t_3 = a1.f_4.clone();
x_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
t_5 = Big::S(0i64);
t_6 = Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
t_7 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_9 = Tstd_Tuple2_4c82d59a { f_0: t_5, f_1: t_8 };
t_10 = x_9;
t_12 = 0u64;
t_13 = (x_4.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = x_4[__nm_ix(t_12)].clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_77 = t_10;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_15 = __f0.clone();
x_16 = k_strata_kernel_summary_admitted_626bdf3f_u(a0.clone(), v_15, a2.clone());
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_17 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_18 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_58 = { let mut __t = t_17; let __v = t_18; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = v_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_20 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_20; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_22; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_23 = __f0.clone();
t_24 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_24; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
t_26 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_26; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_27 = __f0.clone();
t_28 = a1.f_8.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
t_29 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_40 = { let mut __t = t_29; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_30 = __f0.clone();
t_31 = t_10.f_0.clone();
t_32 = Big::S(0i64);
t_33 = __nm_beq(t_31, t_32);
if (t_33) != 0 {
t_34 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_35 = k_strata_kernel_summary_keyed_time_500fbdd5(v_27);
t_36 = k_strata_kernel_summary_bucket_start_55f19d9c_u(v_30, t_35);
t_37 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_36)) };
r_39 = { let mut __t = t_34; let __v = t_37; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
} else {
t_38 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_39 = { let mut __t = t_38; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_57 = r_40;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_41 = __f0.clone();
t_42 = Arc::new(Vec::<Tstrata_types_Value>::new());
r_57 = { let mut __t = t_42; let __v = v_19; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_43 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_summary_group_keys_9c9ebc17_u_l_44(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_47 = k_std_array_filter_f017a75d_u(t_46, v_43);
t_48 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_49 = k_std_set_of_array_d383da05_u(t_48, x_47);
x_50 = k_std_set_elements_3363022d(x_49);
t_51 = __nm_bofu((((x_50.len() as u64)) as u128));
t_52 = Big::S(0i64);
t_53 = __nm_beq(t_51, t_52);
if (t_53) != 0 {
t_54 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_55 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_56 = { let mut __t = t_54; let __v = t_55; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
} else {
r_56 = x_50;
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
x_59 = r_58;
t_60 = t_10.f_1.clone();
t_61 = Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
t_62 = t_61;
t_64 = 0u64;
t_65 = (t_60.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = t_60[__nm_ix(t_64)].clone();
t_67 = t_62;
t_69 = 0u64;
t_70 = (x_59.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.summary.group_keys");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = x_59[__nm_ix(t_69)].clone();
t_72 = { let mut __t = t_63.clone(); let __v = t_68; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
{ let __v = t_72; __nm_push("strata.kernel.summary.group_keys", &mut t_67, __v); }
t_69 = (t_69).wrapping_add(1u64);
}
t_62 = t_67;
t_64 = (t_64).wrapping_add(1u64);
}
x_73 = t_62;
t_74 = t_10.f_0.clone();
t_75 = Big::S(1i64);
t_76 = __nm_badd(t_74, t_75);
r_77 = Tstd_Tuple2_4c82d59a { f_0: t_76, f_1: x_73 };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_77;
t_12 = (t_12).wrapping_add(1u64);
}
return t_10.f_1.clone();
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_l_44(mut a0: Tstrata_types_Value) -> u8 {
let mut t_45: u8 = 0u8;
t_45 = k_strata_kernel_types_Value_is_null_1f043704(a0);
return ((t_45) ^ (1u8));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SummaryDecl, mut a2: Tstrata_types_Principal) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_1: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_3: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_8: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_10: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a2);
x_1 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_3 = k_std_set_has_4580e789_u(t_2, x_0.clone(), x_1);
t_7 = { let __c0 = x_0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_8 = a1.f_0.clone();
t_9 = k_std_set_elements_7ed4fff1(t_8);
t_10 = k_std_array_any_223d1bcd_u(t_7, t_9);
return ((t_3) | (t_10));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_u_l_4(mut cp_6: Tstd_Set_a4e5261e, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
return k_std_set_has_4580e789_u(t_5, cp_6, a0);
}

pub fn k_strata_kernel_summary_key_fbce29db_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = __nm_cat(&*(a0), &*(Arc::<str>::from(".")));
return __nm_cat(&*(t_0), &*(a1));
}

pub fn k_strata_kernel_summary_keyed_time_500fbdd5(mut a0: i64) -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
t_0 = Big::S(9223372036854775807i64);
t_1 = __nm_bofs(((a0) as i128));
t_2 = k_strata_kernel_summary_DAY_MS_f8ff4cff(0u8);
t_3 = __nm_bofs(((t_2) as i128));
t_4 = __nm_badd(t_1, t_3);
t_5 = k_std_int_min_dc475d91_u(t_0, t_4);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.summary.keyed_time", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(t_5)) as i64);
}

pub fn k_strata_kernel_summary_non_local_28e81b01(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut t_49: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>);
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_49 = { (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { k_strata_kernel_summary_non_local_28e81b01_l_0(_a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>) };
t_50 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return k_strata_kernel_aggregates_walk_712a9519_u(a0, t_49, t_50);
}

pub fn k_strata_kernel_summary_non_local_28e81b01_l_0(mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_non_local_28e81b01_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_l_1(mut cp_2: Tstd_Option_ac72a09a, mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_13: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_14: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut v_36: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = cp_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_3 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it follows a reference"))) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it names a parameter"))) };
}
__nm_Tstrata_types_Expr::C4 => {
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it names the clock"))) };
}
__nm_Tstrata_types_Expr::C5 => {
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it names the principal"))) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_10 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it tests a role of the reader"))) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_11 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_12 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_13 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_19 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_20 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_21 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_26 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_27 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_28 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it follows a reference"))) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_45 = __f0.clone();
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_47 = __f0.clone();
r_48 = cp_2;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstrata_types_SummaryState, mut a3: Tstrata_types_StateRevision) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_2: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_4: u8 = 0u8;
let mut x_5: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>);
let mut t_9: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_98e48396 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396>);
let mut t_24: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut x_28: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_98e48396| -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>>);
let mut x_39: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_49: Tstd_Tuple2_98e48396 = Tstd_Tuple2_98e48396::__nm_zero();
let mut r_50: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_54: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_55: Tstd_Tuple2_98e48396 = Tstd_Tuple2_98e48396::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut v_59: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_60: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_61: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_62: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_63: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut v_64: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_67: Big = Big::default();
let mut t_68: u8 = 0u8;
let mut t_69: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_76: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_77: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_78: Big = Big::default();
let mut t_79: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut t_82: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_89: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_90: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut t_93: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_97: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut x_98: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_99: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: u8 = 0u8;
let mut t_103: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Big = Big::default();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Big = Big::default();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_121: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_122: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_123: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_124: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_125: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
let mut v_126: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_127: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_128: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_129: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_130: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_131: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_132: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_133: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = t_1.f_3.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_8 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> u8 { k_strata_kernel_summary_result_of_5ae99368_u_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>) };
t_9 = a2.f_2.clone();
t_10 = k_std_map_values_bf56fe93(t_9);
x_11 = k_std_array_filter_453d3912_u(t_8, t_10);
t_23 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_98e48396 { k_strata_kernel_summary_result_of_5ae99368_u_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396>) };
t_24 = Arc::new(Vec::<Tstd_Tuple2_98e48396>::new());
t_25 = 0u64;
t_26 = (x_11.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
{ let __v = (&*(t_23.clone()))(x_11[__nm_ix(t_25)].clone()); __nm_push("strata.kernel.summary.result_of", &mut t_24, __v); }
t_25 = (t_25).wrapping_add(1u64);
}
x_28 = t_24;
t_38 = { (Arc::new(move |_a0: Tstd_Tuple2_98e48396| -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> { k_strata_kernel_summary_result_of_5ae99368_u_l_29(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>>) };
x_39 = k_std_array_sort_4a718dd9_u(t_38, x_28);
t_40 = __nm_bofu((((x_39.len() as u64)) as u128));
t_41 = Big::S(0i64);
t_42 = __nm_beq(t_40, t_41);
t_43 = ((x_5) & (t_42));
if (t_43) != 0 {
t_44 = Arc::new(Vec::<Tstd_Tuple2_98e48396>::new());
t_45 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_46 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_47 = Arc::new(Vec::<Tstrata_types_SummaryCount>::new());
t_48 = Tstrata_types_SummaryGroup { f_0: t_46, f_1: (0u64 as i64), f_2: (0u64 as i64), f_3: Arc::<str>::from("0"), f_4: t_47 };
t_49 = Tstd_Tuple2_98e48396 { f_0: t_45, f_1: t_48 };
r_50 = { let mut __t = t_44; let __v = t_49; __nm_push("strata.kernel.summary.result_of", &mut __t, __v); __t };
} else {
r_50 = x_39;
}
x_51 = r_50;
t_52 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
t_53 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_52)) };
t_54 = t_53;
t_56 = 0u64;
t_57 = (x_51.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = x_51[__nm_ix(t_56)].clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_59 = __f0.clone();
t_60 = t_1.f_1.clone();
t_61 = t_55.f_1.clone();
t_62 = k_strata_kernel_summary_Acc_of_e3839de6(t_61);
t_63 = k_strata_kernel_summary_value_of_923bfef4_u(t_60, t_62);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ca7b3d99::C0(__f0) => {
v_64 = __f0.clone();
t_65 = Big::S(0i64);
t_66 = t_55.f_0.clone();
t_67 = __nm_bofu((((t_66.len() as u64)) as u128));
t_68 = __nm_blt(t_65, t_67);
if (t_68) != 0 {
t_69 = t_55.f_0.clone();
t_70 = Big::S(0i64);
t_71 = __nm_bofu((((t_69.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.summary.result_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_72 = t_69[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
t_73 = t_72.f_0.clone();
t_74 = (((t_73) == (0u8)) as u8);
if (t_74) != 0 {
t_75 = t_72.f_1.clone();
r_76 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_75)) };
} else {
r_76 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_77 = r_76;
} else {
r_77 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
t_78 = Big::S(1i64);
t_79 = t_55.f_0.clone();
t_80 = __nm_bofu((((t_79.len() as u64)) as u128));
t_81 = __nm_blt(t_78, t_80);
if (t_81) != 0 {
t_82 = t_55.f_0.clone();
t_83 = Big::S(1i64);
t_84 = __nm_bofu((((t_82.len() as u64)) as u128));
if (((__nm_blt(t_83.clone(), Big::S(0i64))) | (__nm_ble(t_84, t_83.clone())))) != 0 {
__nm_fail("strata.kernel.summary.result_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_85 = t_82[__nm_ix(((__nm_btos(t_83)) as u64))].clone();
t_86 = t_85.f_0.clone();
t_87 = (((t_86) == (0u8)) as u8);
if (t_87) != 0 {
t_88 = t_85.f_1.clone();
r_89 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_88)) };
} else {
r_89 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_90 = r_89;
} else {
r_90 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
t_91 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_92 = Tstrata_types_AggregateGroup { f_0: r_77, f_1: r_90, f_2: v_64, f_3: t_91 };
t_93 = { let mut __t = v_59; let __v = t_92; __nm_push("strata.kernel.summary.result_of", &mut __t, __v); __t };
r_95 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_93)) };
}
__nm_Tstrata_types_Result_ca7b3d99::C1(__f0) => {
v_94 = __f0.clone();
r_95 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_96 = __f0.clone();
r_97 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
t_54 = r_97;
t_56 = (t_56).wrapping_add(1u64);
}
x_98 = t_54;
{ let __nm_s = x_98;
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_99 = __f0.clone();
t_100 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_101 = __nm_bofu((((v_99.len() as u64)) as u128));
t_102 = __nm_blt(t_100, t_101);
if (t_102) != 0 {
t_103 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_104 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_105 = t_1.f_0.clone();
t_106 = t_105.f_0.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("aggregate ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(" of query ")));
t_109 = t_0.f_0.clone();
t_110 = t_109.f_0.clone();
t_111 = __nm_cat(&*(t_108), &*(t_110));
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(" has ")));
t_113 = __nm_bofu((((v_99.len() as u64)) as u128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(&*(t_112), &*(t_114));
t_116 = __nm_cat(&*(t_115), &*(Arc::<str>::from(" groups, more than the maximum of ")));
t_117 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_118 = __nm_bdec(t_117);
t_119 = __nm_cat(&*(t_116), &*(t_118));
t_120 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_103, t_104, t_119);
r_131 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_120)) };
} else {
t_121 = t_0.f_0.clone();
t_122 = t_1.f_0.clone();
t_123 = t_0.f_0.clone();
t_124 = t_1.f_0.clone();
t_125 = k_strata_kernel_aggregates_dependencies_15d4c558_u(a0.clone(), t_123, t_124);
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_0035ef32::C0 => {
r_127 = k_std_set_empty_a40026b3();
}
__nm_Tstd_Option_0035ef32::C1(__f0) => {
v_126 = __f0.clone();
r_127 = v_126;
}
_ => {
__nm_trap();
}
}
}
t_128 = a0.f_0.clone();
t_129 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_130 = Tstrata_types_AggregateResult { f_0: t_121, f_1: t_122, f_2: v_99, f_3: 0u32, f_4: r_127, f_5: a3, f_6: t_128, f_7: t_129 };
r_131 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_130)) };
}
r_133 = r_131;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_132 = __f0.clone();
r_133 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
return r_133;
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_12(mut a0: Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396 {
let mut t_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>);
let mut t_19: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
t_13 = a0.f_0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { k_strata_kernel_summary_result_of_5ae99368_u_l_14(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>) };
t_19 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_20 = 0u64;
t_21 = (t_13.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
{ let __v = (&*(t_18.clone()))(t_13[__nm_ix(t_20)].clone()); __nm_push("strata.kernel.summary.result_of", &mut t_19, __v); }
t_20 = (t_20).wrapping_add(1u64);
}
return Tstd_Tuple2_98e48396 { f_0: t_19, f_1: a0 };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_14(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_07de8b64 {
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_17: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
t_15 = k_strata_kernel_types_Value_is_null_1f043704(a0.clone());
if (t_15) != 0 {
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_17 = Tstd_Tuple2_07de8b64 { f_0: 1u8, f_1: t_16 };
} else {
r_17 = Tstd_Tuple2_07de8b64 { f_0: 0u8, f_1: a0 };
}
return r_17;
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_29(mut a0: Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_98e48396| -> Tstd_Ordering { k_strata_kernel_summary_result_of_5ae99368_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_30(mut cp_31: Tstd_Tuple2_98e48396, mut a0: Tstd_Tuple2_98e48396) -> Tstd_Ordering {
let mut t_32: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_34: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_36: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
t_32 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_33 = k_std_Tuple2_cmp_0fb8e521(t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_35 = (&*(t_33))(t_34);
t_36 = cp_31.f_0.clone();
t_37 = a0.f_0.clone();
return k_std_cmp_array_408a4842_u(t_35, t_36, t_37);
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_6(mut a0: Tstrata_types_SummaryGroup) -> u8 {
let mut t_7: i64 = 0i64;
t_7 = a0.f_1.clone();
return ((((0u64 as i64)) < (t_7)) as u8);
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_3: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_4: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_5: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_8: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_9: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_14: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_17: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_18: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_19: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_20: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_21: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_22: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_23: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_24: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_25: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_40: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_41: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = a0.f_8.clone();
t_2 = a1.f_0.clone();
x_3 = k_std_map_get_44a7418e_u(t_0, t_1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_41 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_6.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_40 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (v_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.summary.served_key");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_13 = t_9.f_0.clone();
t_14 = a1.f_1.clone();
t_15 = k_strata_types_AggregateId_eq_ff20ac64_u(t_13, t_14);
if (t_15) != 0 {
r_16 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_9)) };
} else {
r_16 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_18 = r_16;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_17 = __f0.clone();
r_18 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_18;
t_10 = (t_10).wrapping_add(1u64);
}
x_19 = t_8;
{ let __nm_s = x_19;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_20 = __f0.clone();
t_21 = v_20.f_9.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_22 = __f0.clone();
t_23 = a1.f_0.clone();
t_24 = a1.f_1.clone();
t_25 = a1.f_2.clone();
t_26 = k_std_map_size_233cef1c(t_25);
t_27 = Big::S(0i64);
t_28 = __nm_beq(t_26, t_27);
t_29 = a1.f_3.clone();
t_30 = k_std_map_size_eae46d86(t_29);
t_31 = Big::S(0i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_28) & (t_32));
if (t_33) != 0 {
t_34 = t_23.f_0.clone();
t_35 = t_24.f_0.clone();
t_36 = k_strata_kernel_summary_key_fbce29db_u(t_34, t_35);
r_37 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_36)) };
} else {
r_37 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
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
return r_41;
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u(mut a0: Tstrata_types_AggregateKind, mut a1: Tstrata_kernel_summary_Acc) -> Tstrata_types_Result_ca7b3d99 {
let mut t_0: i128 = 0i128;
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: i64 = 0i64;
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_15: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_16: i128 = 0i128;
let mut x_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: i64 = 0i64;
let mut t_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_30: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_31: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_32: i128 = 0i128;
let mut t_33: Big = Big::default();
let mut t_34: i128 = 0i128;
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_37: i128 = 0i128;
let mut t_38: i128 = 0i128;
let mut t_39: i128 = 0i128;
let mut x_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_51: i64 = 0i64;
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_54: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut r_55: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_56: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_57: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_65: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_66: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_67: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_68: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: u8 = 0u8;
let mut t_72: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_78: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_79: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_80: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_81: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
t_0 = a1.f_0.clone();
x_1 = __nm_bofs(((t_0) as i128));
t_2 = __nm_blit("9223372036854775808");
t_3 = __nm_bneg(t_2);
t_4 = __nm_blt(x_1.clone(), t_3);
t_5 = Big::S(9223372036854775807i64);
t_6 = __nm_blt(t_5, x_1.clone());
t_7 = ((t_4) | (t_6));
if (t_7) != 0 {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_9 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_10 = __nm_cat(&*(Arc::<str>::from("a count")), &*(Arc::<str>::from(" does not fit the type of its field")));
t_11 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_8, t_9, t_10);
r_15 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_11)) };
} else {
if (((__nm_blt(x_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_1.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_12 = ((__nm_btos(x_1)) as i64);
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_12)) };
t_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_13)) };
r_15 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_14)) };
}
r_81 = r_15;
}
__nm_Tstrata_types_AggregateKind::C1 => {
t_16 = a1.f_2.clone();
x_17 = __nm_bofs(((t_16) as i128));
t_18 = __nm_blit("9223372036854775808");
t_19 = __nm_bneg(t_18);
t_20 = __nm_blt(x_17.clone(), t_19);
t_21 = Big::S(9223372036854775807i64);
t_22 = __nm_blt(t_21, x_17.clone());
t_23 = ((t_20) | (t_22));
if (t_23) != 0 {
t_24 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_25 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_26 = __nm_cat(&*(Arc::<str>::from("a sum")), &*(Arc::<str>::from(" does not fit the type of its field")));
t_27 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_24, t_25, t_26);
r_31 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_27)) };
} else {
if (((__nm_blt(x_17.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_28 = ((__nm_btos(x_17)) as i64);
t_29 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_28)) };
t_30 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_29)) };
r_31 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_30)) };
}
r_81 = r_31;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_32 = a1.f_1.clone();
t_33 = Big::S(0i64);
if (((__nm_blt(t_33.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_34 = ((__nm_btos(t_33)) as i128);
t_35 = (((t_32) == (t_34)) as u8);
if (t_35) != 0 {
t_36 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_55 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_36)) };
} else {
t_37 = a1.f_2.clone();
t_38 = a1.f_1.clone();
if ((((t_38) == ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_37) == ((170141183460469231731687303715884105728u128 as i128))) as u8)) & ((((t_38) == ((340282366920938463463374607431768211455u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_39 = ((t_37) / (t_38));
x_40 = __nm_bofs(((t_39) as i128));
t_41 = __nm_blit("9223372036854775808");
t_42 = __nm_bneg(t_41);
t_43 = __nm_blt(x_40.clone(), t_42);
t_44 = Big::S(9223372036854775807i64);
t_45 = __nm_blt(t_44, x_40.clone());
t_46 = ((t_43) | (t_45));
if (t_46) != 0 {
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_48 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_49 = __nm_cat(&*(Arc::<str>::from("an average")), &*(Arc::<str>::from(" does not fit the type of its field")));
t_50 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_47, t_48, t_49);
r_54 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_50)) };
} else {
if (((__nm_blt(x_40.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_40.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_51 = ((__nm_btos(x_40)) as i64);
t_52 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_51)) };
t_53 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_52)) };
r_54 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_53)) };
}
r_55 = r_54;
}
r_81 = r_55;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_56 = a1.f_3.clone();
x_57 = k_std_map_keys_1fd3cafd(t_56);
t_58 = __nm_bofu((((x_57.len() as u64)) as u128));
t_59 = Big::S(0i64);
t_60 = __nm_beq(t_58, t_59);
if (t_60) != 0 {
t_61 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_66 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_61)) };
} else {
t_62 = Big::S(0i64);
t_63 = __nm_bofu((((x_57.len() as u64)) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_64 = x_57[__nm_ix(((__nm_btos(t_62)) as u64))].clone();
t_65 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_64)) };
r_66 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_65)) };
}
r_81 = r_66;
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_67 = a1.f_3.clone();
x_68 = k_std_map_keys_1fd3cafd(t_67);
t_69 = __nm_bofu((((x_68.len() as u64)) as u128));
t_70 = Big::S(0i64);
t_71 = __nm_beq(t_69, t_70);
if (t_71) != 0 {
t_72 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_79 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_72)) };
} else {
t_73 = __nm_bofu((((x_68.len() as u64)) as u128));
t_74 = Big::S(1i64);
t_75 = __nm_bsub(t_73, t_74);
t_76 = __nm_bofu((((x_68.len() as u64)) as u128));
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (__nm_ble(t_76, t_75.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_77 = x_68[__nm_ix(((__nm_btos(t_75)) as u64))].clone();
t_78 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_77)) };
r_79 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_78)) };
}
r_81 = r_79;
}
__nm_Tstrata_types_AggregateKind::C5 => {
t_80 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
r_81 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_80)) };
}
_ => {
__nm_trap();
}
}
}
return r_81;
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

