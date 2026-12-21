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
use nmk_strata_fn::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_86853304 {
pub f_0: Arc<Vec<Tstd_Tuple2_8bd67f02>>,
}

impl Tstd_Map_86853304 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_86853304 { f_0: Arc::new(Vec::new()) } }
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
pub enum __nm_Tstd_Option_796ac884 {
C0,
C1(Tstrata_kernel_settings_PlatformLevel),
}
#[derive(Clone)]
pub struct Tstd_Option_796ac884 { pub v: Arc<__nm_Tstd_Option_796ac884> }

impl Tstd_Option_796ac884 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5c75fa23 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_operations_Run,
}

impl Tstd_Tuple2_5c75fa23 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5c75fa23 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_4: Arc::new(String::new()), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6c0bfeaa {
pub f_0: Tstrata_kernel_operations_Run,
pub f_1: Tstd_Map_53439446,
}

impl Tstd_Tuple2_6c0bfeaa {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6c0bfeaa { f_0: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_4: Arc::new(String::new()), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) }, f_1: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_800c42c3 {
pub f_0: Tstrata_kernel_computed_Recomputed,
pub f_1: u64,
}

impl Tstd_Tuple2_800c42c3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_800c42c3 { f_0: Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: 0u64 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8bd67f02 {
pub f_0: Tstrata_types_SettingId,
pub f_1: Tstrata_kernel_settings_PlatformLevel,
}

impl Tstd_Tuple2_8bd67f02 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8bd67f02 { f_0: Tstrata_types_SettingId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_settings_PlatformLevel { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_c0967632 {
pub f_0: Tstrata_types_Result_6e16587e,
pub f_1: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstd_Tuple2_c0967632 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_c0967632 { f_0: Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(Tstrata_kernel_operations_Invoker { f_0: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } })) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_7bf338f9 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_operations_Run,
pub f_2: Tstrata_types_Record,
}

impl Tstd_Tuple3_7bf338f9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_7bf338f9 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_4: Arc::new(String::new()), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) }, f_2: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_7cba03d2 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_operations_Run,
pub f_2: Tstd_Map_398dc52b,
}

impl Tstd_Tuple3_7cba03d2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_7cba03d2 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_4: Arc::new(String::new()), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) }, f_2: Tstd_Map_398dc52b { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstrata_kernel_operations_Invoker {
pub f_0: Tstrata_types_PrincipalId,
pub f_1: Tstd_Set_a4e5261e,
}

impl Tstrata_kernel_operations_Invoker {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_operations_Invoker { f_0: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_operations_Run {
pub f_0: Tstrata_types_Context,
pub f_1: Tstrata_types_TenantOperationDef,
pub f_2: Tstrata_types_TenantOperationId,
pub f_3: Tstrata_types_PrincipalId,
pub f_4: Arc<String>,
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
pub fn __nm_zero() -> Self { Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_4: Arc::new(String::new()), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_settings_PlatformLevel {
pub f_0: Tstd_Option_c822ccc5,
pub f_1: u64,
}

impl Tstrata_kernel_settings_PlatformLevel {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_PlatformLevel { f_0: Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) }, f_1: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_1a555407 {
C0(Tstd_Tuple2_800c42c3),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_1a555407 { pub v: Arc<__nm_Tstrata_types_Result_1a555407> }

impl Tstrata_types_Result_1a555407 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(Tstd_Tuple2_800c42c3 { f_0: Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: 0u64 })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(Tstrata_kernel_operations_Invoker { f_0: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_4: Arc::new(String::new()), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) })) } }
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

pub fn k_std_array_bsearch_be78482c_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>, mut a3: Tstrata_types_SettingId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_cbd8acdc_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_cbd8acdc_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>, mut a3: Tstrata_types_SettingId, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_8bd67f02;
let mut t_8: Tstrata_types_SettingId;
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
let mut tcp_a3: Tstrata_types_SettingId;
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

pub fn k_std_fst_330401c4(mut a0: Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId {
return a0.f_0;
}

fn k_std_map_empty_5c451277__nm_init() -> Tstd_Map_86853304 {
return k_std_map_empty_5c451277_k001ae533();
}

pub fn k_std_map_empty_5c451277() -> Tstd_Map_86853304 { __nm_konst(8201789530646084026u64, "k_std_map_empty_5c451277", k_std_map_empty_5c451277__nm_init) }

fn k_std_map_empty_5c451277_k001ae533__nm_init() -> Tstd_Map_86853304 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_8bd67f02>::new());
return Tstd_Map_86853304 { f_0: t_0 };
}

pub fn k_std_map_empty_5c451277_k001ae533() -> Tstd_Map_86853304 { __nm_konst(14275490430436258067u64, "k_std_map_empty_5c451277_k001ae533", k_std_map_empty_5c451277_k001ae533__nm_init) }

pub fn k_std_map_entries_6b513e65(mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstd_Tuple2_8bd67f02>> {
return a0.f_0;
}

pub fn k_std_map_get_c51762f0_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Tstd_Option_796ac884 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_796ac884;
x_0 = k_std_map_search_7c291d80_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_8bd67f02;
t_3 = k_std_map_entries_6b513e65(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_c51762f0_u_k486b7266();
}
return r_6;
}

fn k_std_map_get_c51762f0_u_k486b7266__nm_init() -> Tstd_Option_796ac884 {
return Tstd_Option_796ac884 { v: Arc::new(__nm_Tstd_Option_796ac884::C0) };
}

pub fn k_std_map_get_c51762f0_u_k486b7266() -> Tstd_Option_796ac884 { __nm_konst(6343602747868873330u64, "k_std_map_get_c51762f0_u_k486b7266", k_std_map_get_c51762f0_u_k486b7266__nm_init) }

pub fn k_std_map_search_7c291d80_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { k_std_fst_330401c4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>) };
t_1 = k_std_map_entries_6b513e65(a1);
return k_std_array_bsearch_be78482c_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Context, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstd_Option_9c2dd50d) -> Tstrata_types_Result_c341a8c7 {
let mut r_123: Tstrata_types_Result_c341a8c7;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_123 = k_strata_kernel_computed_decide_refresh_04657cd8_u_o0(a1, a3, a0, a2, a4);
}
_ => {
r_123 = k_strata_kernel_computed_decide_refresh_04657cd8_u_o1(a2, a3);
}
}
}
return r_123;
}

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k04b38888__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k04b38888() -> Tstrata_types_ErrorKind { __nm_konst(13120288653524363637u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k04b38888", k_strata_kernel_computed_decide_refresh_04657cd8_u_k04b38888__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a689bc0__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no computed field that reads now"));
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a689bc0() -> Arc<String> { __nm_konst(996275049099379689u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a689bc0", k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a689bc0__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a958084__nm_init() -> Arc<String> {
return Arc::new(String::from("only the system refreshes computed fields"));
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a958084() -> Arc<String> { __nm_konst(18113248137180095022u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a958084", k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a958084__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k11f3b7d9__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k11f3b7d9() -> Tstrata_types_ErrorKind { __nm_konst(10602145477644647191u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k11f3b7d9", k_strata_kernel_computed_decide_refresh_04657cd8_u_k11f3b7d9__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k12a9ef1f__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no time-dependent computed field"));
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k12a9ef1f() -> Arc<String> { __nm_konst(17308413145466335347u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k12a9ef1f", k_strata_kernel_computed_decide_refresh_04657cd8_u_k12a9ef1f__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k1a892e9e__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k1a892e9e() -> Tstd_Option_ccceeea5 { __nm_konst(13230559926929024109u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k1a892e9e", k_strata_kernel_computed_decide_refresh_04657cd8_u_k1a892e9e__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k4157a459__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k4157a459() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17299265138556892011u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k4157a459", k_strata_kernel_computed_decide_refresh_04657cd8_u_k4157a459__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k65e2cae9__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_k65e2cae9() -> Tstrata_types_ErrorKind { __nm_konst(14152906767852490634u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_k65e2cae9", k_strata_kernel_computed_decide_refresh_04657cd8_u_k65e2cae9__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kbd11f52d__nm_init() -> Tstrata_types_Result_1a555407 {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
let mut t_3: Tstrata_kernel_computed_Recomputed;
let mut t_4: Tstd_Tuple2_800c42c3;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_3 = Tstrata_kernel_computed_Recomputed { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = Tstd_Tuple2_800c42c3 { f_0: t_3, f_1: 0u64 };
return Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(t_4)) };
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kbd11f52d() -> Tstrata_types_Result_1a555407 { __nm_konst(15139710737753483125u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_kbd11f52d", k_strata_kernel_computed_decide_refresh_04657cd8_u_kbd11f52d__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kc84f6889__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kc84f6889() -> Tstd_Option_9c2dd50d { __nm_konst(5638135909676435280u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_kc84f6889", k_strata_kernel_computed_decide_refresh_04657cd8_u_kc84f6889__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kd2217615__nm_init() -> Arc<String> {
return Arc::new(String::from("computed:time_dependent"));
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kd2217615() -> Arc<String> { __nm_konst(3441278284292898843u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_kd2217615", k_strata_kernel_computed_decide_refresh_04657cd8_u_kd2217615__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kde3e93e6__nm_init() -> Arc<String> {
return Arc::new(String::from(" may not refresh "));
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kde3e93e6() -> Arc<String> { __nm_konst(3150289651402345339u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_kde3e93e6", k_strata_kernel_computed_decide_refresh_04657cd8_u_kde3e93e6__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_ke33edb83__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_ke33edb83() -> Arc<String> { __nm_konst(3460872474165783731u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_ke33edb83", k_strata_kernel_computed_decide_refresh_04657cd8_u_ke33edb83__nm_init) }

fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kedbd4f56__nm_init() -> Arc<String> {
return Arc::new(String::from("computed:refresh_by_system"));
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_kedbd4f56() -> Arc<String> { __nm_konst(6508252526849286821u64, "k_strata_kernel_computed_decide_refresh_04657cd8_u_kedbd4f56", k_strata_kernel_computed_decide_refresh_04657cd8_u_kedbd4f56__nm_init) }

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_l_53(mut cp_54: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_55: Tstrata_types_Value;
t_55 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_54, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_55, a0.f_1);
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_l_7(mut a0: Tstrata_types_FieldDef) -> u8 {
let mut r_9: u8;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_8: Tstrata_types_Expr;
v_8 = __f0;
r_9 = k_strata_kernel_computed_reads_now_5ee80c17(v_8);
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_o0(mut a1: Tstrata_types_TenantSchema, mut a3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a4: Tstd_Option_9c2dd50d) -> Tstrata_types_Result_c341a8c7 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_97: Tstrata_types_Result_c341a8c7;
let mut r_123: Tstrata_types_Result_c341a8c7;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a1.f_1.clone(), a3.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_DomainError;
t_2 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k11f3b7d9();
t_3 = k_strata_kernel_computed_decide_refresh_04657cd8_u_ke33edb83();
t_4 = __nm_cat(t_3, &*{a3.f_0});
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_2, t_4);
r_97 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_6: Tstrata_types_ObjectTypeDef;
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>;
let mut t_11: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_12: u8;
let mut t_13: u8;
let mut r_96: Tstrata_types_Result_c341a8c7;
v_6 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_computed_decide_refresh_04657cd8_u_l_7(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_11 = k_std_map_values_e3472a93(v_6.f_2.clone());
t_12 = k_std_array_any_8517e7e8_u(t_10, t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
let mut t_14: Tstrata_types_ErrorKind;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_DomainError;
let mut t_18: Arc<Vec<Tstrata_types_Check>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_Check;
let mut t_23: Arc<Vec<Tstrata_types_Check>>;
let mut t_24: Tstrata_types_DomainError;
t_14 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k04b38888();
t_15 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k12a9ef1f();
t_16 = __nm_cat(a3.f_0.clone(), &*{t_15});
t_17 = k_strata_kernel_intent_DomainError_new_996df661_u(t_14, t_16);
t_18 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k4157a459();
t_19 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kd2217615();
t_20 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a689bc0();
t_21 = __nm_cat(a3.f_0, &*{t_20});
t_22 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_19, t_21);
t_23 = { let mut __t = t_18; let __v = t_22; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_24 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_17, t_23);
r_96 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_24)) };
} else {
let mut x_25: Tstd_Set_a4e5261e;
let mut t_26: Big;
let mut t_27: u32;
let mut t_28: Tstrata_types_Result_ead41353;
let mut r_95: Tstrata_types_Result_c341a8c7;
x_25 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), a2.f_1.clone());
t_26 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_26.clone())))) != 0 {
__nm_fail("strata.kernel.computed.decide_refresh", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_27 = ((__nm_btos(t_26)) as u32);
t_28 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0.clone(), a3, a4, t_27);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_29: Arc<Vec<Tstrata_types_Record>>;
let mut t_30: Big;
let mut t_31: Big;
let mut x_32: u8;
let mut r_42: Tstd_Option_9c2dd50d;
let mut x_43: Tstd_Option_9c2dd50d;
let mut t_44: Tstrata_types_Result_1a555407;
let mut t_45: Tstrata_types_Result_1a555407;
let mut t_47: u64;
let mut t_48: u64;
let mut x_88: Tstrata_types_Result_1a555407;
let mut r_93: Tstrata_types_Result_c341a8c7;
v_29 = __f0;
t_30 = __nm_bofu((((v_29.len() as u64)) as u128));
t_31 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_32 = __nm_beq(t_30, t_31);
if (x_32) != 0 {
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_41: Tstd_Option_9c2dd50d;
t_33 = __nm_bofu((((v_29.len() as u64)) as u128));
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
r_41 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kc84f6889();
} else {
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Tstrata_types_Record;
t_36 = __nm_bofu((((v_29.len() as u64)) as u128));
t_37 = Big::S(1i64);
t_38 = __nm_bsub(t_36, t_37);
t_39 = __nm_bofu((((v_29.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.computed.decide_refresh", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = v_29[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_40.f_0)) };
}
r_42 = r_41;
} else {
r_42 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kc84f6889();
}
x_43 = r_42;
t_44 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kbd11f52d();
t_45 = t_44;
t_47 = 0u64;
t_48 = (v_29.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.computed.decide_refresh");
let mut t_46: Tstrata_types_Record;
let mut r_87: Tstrata_types_Result_1a555407;
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = v_29[__nm_ix(t_47)].clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a555407::C0(__f0) => {
let mut v_50: Tstd_Tuple2_800c42c3;
let mut t_51: Tstrata_types_Result_9baf6166;
let mut r_85: Tstrata_types_Result_1a555407;
v_50 = __f0;
t_51 = k_strata_kernel_computed_values_d7eb0ede_u(a0.clone(), v_6.clone(), t_46.clone(), a2.f_1.clone(), x_25.clone(), a2.f_3.clone());
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_52: Tstd_Map_53439446;
let mut t_56: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>;
let mut t_57: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_58: u8;
let mut r_83: Tstrata_types_Result_1a555407;
v_52 = __f0;
t_56 = { let __c0 = t_46.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_computed_decide_refresh_04657cd8_u_l_53(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_57 = k_std_map_entries_53c3aff2(v_52.clone());
t_58 = k_std_array_all_ed145705_u(t_56, t_57);
if (t_58) != 0 {
let mut t_59: Tstd_Tuple2_800c42c3;
t_59 = Tstd_Tuple2_800c42c3 { f_0: v_50.f_0, f_1: v_50.f_1 };
r_83 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(t_59)) };
} else {
let mut x_60: Tstrata_types_Record;
let mut t_61: u64;
let mut x_62: Tstrata_types_Record;
let mut t_63: Tstd_Option_f8e46209;
let mut t_64: Tstrata_types_Result_bdeb424f;
let mut r_82: Tstrata_types_Result_1a555407;
x_60 = k_strata_kernel_computed_store_9b29c6db_u(t_46.clone(), v_52);
t_61 = (t_46.f_2.clone()).wrapping_add(1u64);
x_62 = Tstrata_types_Record { f_0: x_60.f_0, f_1: x_60.f_1, f_2: t_61, f_3: x_60.f_3, f_4: x_60.f_4, f_5: a2.f_3.clone(), f_6: x_60.f_6 };
t_63 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_46.clone())) };
t_64 = k_strata_kernel_rules_validate_record_0aafab07_u(a0.clone(), a1.clone(), v_6.clone(), x_62.clone(), t_63, a2.f_1.clone(), a2.f_3.clone());
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_65: Tstrata_kernel_rules_Validation;
let mut t_66: Arc<Vec<Tstrata_types_Check>>;
let mut t_67: Tstd_Tuple2_4e3a805f;
let mut r_80: Tstrata_types_Result_1a555407;
v_65 = __f0;
t_66 = v_50.f_0.f_2.clone();
t_67 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_65, t_66);
{ let __nm_s = t_67.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_69: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_70: Tstrata_types_DeltaOp;
let mut t_71: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_72: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_73: Tstd_Option_ccceeea5;
let mut t_74: Tstrata_types_EventBody;
let mut t_75: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_76: Tstrata_kernel_computed_Recomputed;
let mut t_77: u64;
let mut t_78: Tstd_Tuple2_800c42c3;
t_69 = v_50.f_0.f_0.clone();
t_70 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_62.clone())) };
t_71 = { let mut __t = t_69; let __v = t_70; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_72 = v_50.f_0.f_1;
t_73 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k1a892e9e();
t_74 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_46, x_62, t_73)) };
t_75 = { let mut __t = t_72; let __v = t_74; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_76 = Tstrata_kernel_computed_Recomputed { f_0: t_71, f_1: t_75, f_2: t_67.f_1 };
t_77 = (v_50.f_1).wrapping_add(1u64);
t_78 = Tstd_Tuple2_800c42c3 { f_0: t_76, f_1: t_77 };
r_80 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(t_78)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_79: Tstrata_types_DomainError;
v_79 = __f0;
r_80 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_81: Tstrata_types_DomainError;
v_81 = __f0;
r_82 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
let mut v_84: Tstrata_types_DomainError;
v_84 = __f0;
r_85 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_1a555407::C1(__f0) => {
let mut v_86: Tstrata_types_DomainError;
v_86 = __f0;
r_87 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
t_45 = r_87;
t_47 = (t_47).wrapping_add(1u64);
}
x_88 = t_45;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a555407::C0(__f0) => {
let mut v_89: Tstd_Tuple2_800c42c3;
let mut t_90: Tstrata_types_Output;
let mut t_91: Tstrata_kernel_computed_Refresh;
v_89 = __f0;
t_90 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C6(v_89.f_1, x_32, x_43)) };
t_91 = Tstrata_kernel_computed_Refresh { f_0: v_89.f_0, f_1: t_90 };
r_93 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C0(t_91)) };
}
__nm_Tstrata_types_Result_1a555407::C1(__f0) => {
let mut v_92: Tstrata_types_DomainError;
v_92 = __f0;
r_93 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(v_92)) };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_93;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_94: Tstrata_types_DomainError;
v_94 = __f0;
r_95 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
r_123 = r_97;
return r_123;
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_o1(mut a2: Tstrata_types_Context, mut a3: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_c341a8c7 {
let mut t_98: Tstrata_types_ErrorKind;
let mut t_99: Arc<String>;
let mut t_100: Tstrata_types_DomainError;
let mut t_101: Arc<Vec<Tstrata_types_Check>>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_types_Check;
let mut t_108: Arc<Vec<Tstrata_types_Check>>;
let mut t_109: Tstrata_types_DomainError;
let mut r_123: Tstrata_types_Result_c341a8c7;
t_98 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k65e2cae9();
t_99 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a958084();
t_100 = k_strata_kernel_intent_DomainError_new_996df661_u(t_98, t_99);
t_101 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k4157a459();
t_102 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kedbd4f56();
t_103 = k_strata_kernel_debug_types_Principal_e782b42d(a2.f_1);
t_104 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kde3e93e6();
t_105 = __nm_cat(t_104, &*{a3.f_0});
t_106 = __nm_cat(t_103, &*{t_105});
t_107 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_102, t_106);
t_108 = { let mut __t = t_101; let __v = t_107; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_109 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_100, t_108);
r_123 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_109)) };
return r_123;
}

pub fn k_strata_kernel_computed_reads_now_5ee80c17(mut a0: Tstrata_types_Expr) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_3: Arc<Vec<Tstrata_types_Expr>>;
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_computed_reads_now_5ee80c17_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_3 = k_strata_kernel_computed_nodes_bcc8bc0d(a0);
return k_std_array_any_69022441_u(t_2, t_3);
}

fn k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
}

pub fn k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa() -> Tstrata_types_Expr { __nm_konst(3993123628073819760u64, "k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa", k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa__nm_init) }

pub fn k_strata_kernel_computed_reads_now_5ee80c17_l_0(mut a0: Tstrata_types_Expr) -> u8 {
let mut t_1: Tstrata_types_Expr;
t_1 = k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa();
return k_strata_types_Expr_eq_d8adcf0d_u(a0, t_1);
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

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(11377149880291223901u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122", k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122__nm_init) }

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

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b() -> Tstd_Option_9c2dd50d { __nm_konst(16086702463219142784u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b", k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b__nm_init) }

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

pub fn k_strata_kernel_json_types_LedgerAccountId_d0f590bd(mut a0: Tstrata_types_LedgerAccountId) -> Tstrata_types_Json {
return k_strata_kernel_json_types_Uuid_5d938ad9(a0.f_0);
}

pub fn k_strata_kernel_json_types_LedgerAmount_1efd98bb(mut a0: Tstrata_types_LedgerAmount) -> Tstrata_types_Json {
return k_strata_kernel_json_i64_7274323c(a0.f_0);
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83(mut a0: Tstrata_types_LedgerLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut r_17: Tstd_Map_3e2222ea;
let mut x_18: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8();
t_3 = k_strata_kernel_json_types_LedgerOwner_9fcaea3f(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5();
t_7 = k_strata_kernel_json_types_LedgerUnit_249374ef(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb();
t_11 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_13: Tstrata_types_LedgerScope;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96();
t_16 = k_strata_kernel_json_types_LedgerScope_03c7b463(v_13);
r_17 = k_std_map_insert_a965dc39_u(t_14, x_12, t_15, t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb() -> Arc<String> { __nm_konst(4056535407943883331u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k1500d1cb__nm_init) }

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8() -> Arc<String> { __nm_konst(313589295799652376u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k38adb3d8__nm_init) }

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5() -> Arc<String> { __nm_konst(1212961102905573434u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_k693193d5__nm_init) }

fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96() -> Arc<String> { __nm_konst(7262044876147265711u64, "k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96", k_strata_kernel_json_types_LedgerLeg_ef2c6e83_kb2a88d96__nm_init) }

pub fn k_strata_kernel_json_types_LedgerScope_03c7b463(mut a0: Tstrata_types_LedgerScope) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_Timestamp_85bf3549(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Json {
return k_strata_kernel_json_i64_7274323c(a0.f_0);
}

pub fn k_strata_kernel_json_types_Uuid_5d938ad9(mut a0: Tstrata_types_Uuid) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
}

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

pub fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u(mut a0: Tstrata_types_LedgerEntry, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_Json;
let mut t_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_4: Tstrata_types_Json;
let mut t_5: Arc<Vec<Tstrata_types_Json>>;
let mut t_6: Tstrata_types_Json;
let mut t_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Json;
let mut t_9: Arc<Vec<Tstrata_types_Json>>;
let mut t_10: Tstrata_types_Json;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut t_12: Tstrata_types_Json;
let mut t_13: Arc<Vec<Tstrata_types_Json>>;
let mut t_14: Tstrata_types_Json;
let mut t_15: Arc<Vec<Tstrata_types_Json>>;
let mut t_16: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
let mut t_17: Tstrata_types_Json;
let mut t_18: Arc<Vec<Tstrata_types_Json>>;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_20: Tstrata_types_Json;
let mut t_21: Arc<Vec<Tstrata_types_Json>>;
let mut t_22: Tstrata_types_Json;
let mut t_23: Arc<Vec<Tstrata_types_Json>>;
let mut t_24: Tstrata_types_Json;
t_0 = k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545();
t_1 = k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c();
t_2 = k_strata_kernel_json_str_a5e0b490(t_1);
t_3 = { let mut __t = t_0; let __v = t_2; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_4 = k_strata_kernel_json_types_LedgerAccountId_d0f590bd(a0.f_0);
t_5 = { let mut __t = t_3; let __v = t_4; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_6 = k_strata_kernel_json_u64_08c95e84(a0.f_1);
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_8 = k_strata_kernel_json_types_LedgerAmount_1efd98bb(a0.f_2);
t_9 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_10 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_12 = k_strata_kernel_json_str_a5e0b490(a0.f_4);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_14 = k_strata_kernel_json_types_Timestamp_85bf3549(a0.f_6);
t_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_16 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_17 = k_strata_kernel_json_option_9f9e26de_u(t_16, a0.f_7);
t_18 = { let mut __t = t_15; let __v = t_17; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_20 = k_strata_kernel_json_option_55ae1679_u(t_19, a0.f_8);
t_21 = { let mut __t = t_18; let __v = t_20; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_22 = k_strata_kernel_json_str_a5e0b490(a1);
t_23 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.kernel.ledger_chain.entry_hash", &mut __t, __v); __t };
t_24 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_23)) };
return k_strata_kernel_canon_hash_of_d98d0076(t_24);
}

fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(12482451345118988769u64, "k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545", k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k810e5545__nm_init) }

fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-ledger-entry"));
}

pub fn k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c() -> Arc<String> { __nm_konst(15294585332224914473u64, "k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c", k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u_k96b2846c__nm_init) }

pub fn k_strata_kernel_ledger_chain_genesis_6cc281d7(mut a0: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json>;
let mut t_2: Arc<String>;
let mut t_3: Tstd_Tuple2_d27bc0a9;
let mut t_4: Tstrata_types_Json;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerAccountId_d0f590bd(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5();
t_3 = Tstd_Tuple2_d27bc0a9 { f_0: t_2, f_1: a0 };
t_4 = k_strata_kernel_json_tuple2_2e263a6f_u(t_0, t_1, t_3);
return k_strata_kernel_canon_hash_of_d98d0076(t_4);
}

fn k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-ledger-genesis"));
}

pub fn k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5() -> Arc<String> { __nm_konst(5710410194542044586u64, "k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5", k_strata_kernel_ledger_chain_genesis_6cc281d7_k47f713a5__nm_init) }

pub fn k_strata_kernel_ledger_chain_previous_of_a6667eca_u(mut a0: Tstd_Option_ddb9eb7d, mut a1: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut r_3: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_3 = k_strata_kernel_ledger_chain_genesis_6cc281d7(a1);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerAccount;
let mut r_2: Arc<String>;
v_0 = __f0;
{ let __nm_s = v_0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_2 = k_strata_kernel_ledger_chain_genesis_6cc281d7(a1);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1: Arc<String>;
v_1 = __f0;
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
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

pub fn k_strata_kernel_ledger_chain_seal_d53f28e4_u(mut a0: Tstrata_types_LedgerEntry, mut a1: Arc<String>) -> Tstrata_types_LedgerEntry {
let mut t_0: Tstd_Option_ac72a09a;
let mut t_1: Tstd_Option_ac72a09a;
let mut x_2: Tstrata_types_LedgerEntry;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_4: Arc<String>;
let mut t_5: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a1.clone())) };
t_1 = k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8();
x_2 = Tstrata_types_LedgerEntry { f_0: a0.f_0.clone(), f_1: a0.f_1.clone(), f_2: a0.f_2.clone(), f_3: a0.f_3.clone(), f_4: a0.f_4.clone(), f_5: a0.f_5.clone(), f_6: a0.f_6.clone(), f_7: a0.f_7.clone(), f_8: a0.f_8.clone(), f_9: t_0, f_10: t_1 };
t_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a1.clone())) };
t_4 = k_strata_kernel_ledger_chain_entry_hash_77c2bb50_u(x_2, a1);
t_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
return Tstrata_types_LedgerEntry { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: t_3, f_10: t_5 };
}

fn k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8() -> Tstd_Option_ac72a09a { __nm_konst(9855162357150099868u64, "k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8", k_strata_kernel_ledger_chain_seal_d53f28e4_u_k0ea07ab8__nm_init) }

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

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_LedgerPostingRequest>>, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_79: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kdbf2fcc0();
t_1 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_ke5fcc0de();
t_2 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k68110684();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_79 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut x_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_78: Tstrata_types_Result_cbcfbeac;
v_4 = __f0.clone();
t_5 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kaa2a25aa();
t_6 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
x_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_9 = k_strata_kernel_ledger_holds_d112e576_u(v_4, a2.f_1.clone(), t_8);
if (t_9) != 0 {
let mut t_10: Arc<Vec<Tstrata_types_Check>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_Check;
let mut x_15: Arc<Vec<Tstrata_types_Check>>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut r_65: Tstrata_types_Result_cbcfbeac;
t_10 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8637861a();
t_11 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k0516d074();
t_12 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_7, t_13);
x_15 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.kernel.ledger.decide_intent", &mut __t, __v); __t };
t_16 = __nm_bofu((((a1.len() as u64)) as u128));
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
t_19 = k_strata_kernel_limits_MAX_LEDGER_POSTINGS_8a61abba(0u8);
t_20 = __nm_bofu((((a1.len() as u64)) as u128));
t_21 = __nm_blt(t_19, t_20);
t_22 = ((t_18) | (t_21));
if (t_22) != 0 {
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Big;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Big;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Tstrata_types_DomainError;
t_23 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kc6aed452();
t_24 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kedcee692();
t_25 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8a01d472();
t_26 = k_strata_kernel_limits_MAX_LEDGER_POSTINGS_8a61abba(0u8);
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(t_25, &*{t_27});
t_29 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kb58e374d();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = __nm_bofu(((({a1}.len() as u64)) as u128));
t_32 = __nm_bdec(t_31);
t_33 = __nm_cat(t_30, &*{t_32});
t_34 = k_strata_kernel_ledger_refused_831dfb7b_u(x_15, t_23, t_24, t_33);
r_65 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_34)) };
} else {
let mut t_35: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_36: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_37: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
let mut t_38: Tstd_Tuple4_fa92821b;
let mut t_39: Tstrata_types_Result_4e089ef6;
let mut t_40: Tstrata_types_Result_4e089ef6;
let mut t_42: u64;
let mut t_43: u64;
let mut x_59: Tstrata_types_Result_4e089ef6;
let mut r_64: Tstrata_types_Result_cbcfbeac;
t_35 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k88ea59b1();
t_36 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k70ab55cc();
t_37 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k76066acb();
t_38 = Tstd_Tuple4_fa92821b { f_0: t_35, f_1: t_36, f_2: x_15, f_3: t_37 };
t_39 = Tstrata_types_Result_4e089ef6 { v: Arc::new(__nm_Tstrata_types_Result_4e089ef6::C0(t_38)) };
t_40 = t_39;
t_42 = 0u64;
t_43 = (a1.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.ledger.decide_intent");
let mut t_41: Tstrata_types_LedgerPostingRequest;
let mut r_58: Tstrata_types_Result_4e089ef6;
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = a1[__nm_ix(t_42)].clone();
{ let __nm_s = t_40.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_4e089ef6::C0(__f0) => {
let mut v_45: Tstd_Tuple4_fa92821b;
let mut t_46: Tstrata_types_Result_e2eba7b7;
let mut r_56: Tstrata_types_Result_4e089ef6;
v_45 = __f0.clone();
t_46 = k_strata_kernel_ledger_post_after_999b81e7_u(a0.clone(), v_45.f_0.clone(), t_41, a2.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
let mut v_47: Tstrata_kernel_ledger_Posted;
let mut t_48: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_49: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_50: Arc<Vec<Tstrata_types_Check>>;
let mut t_51: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
let mut t_52: Tstd_Tuple4_fa92821b;
v_47 = __f0;
t_48 = k_std_array_concat_a6e108f0_u(v_45.f_0, v_47.f_0);
t_49 = k_std_array_concat_9aadabf5_u(v_45.f_1, v_47.f_1);
t_50 = k_std_array_concat_a022c4f7_u(v_45.f_2, v_47.f_3);
t_51 = { let mut __t = v_45.f_3; let __v = v_47.f_2; __nm_push("strata.kernel.ledger.decide_intent", &mut __t, __v); __t };
t_52 = Tstd_Tuple4_fa92821b { f_0: t_48, f_1: t_49, f_2: t_50, f_3: t_51 };
r_56 = Tstrata_types_Result_4e089ef6 { v: Arc::new(__nm_Tstrata_types_Result_4e089ef6::C0(t_52)) };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
let mut v_53: Tstrata_types_DomainError;
let mut t_54: Arc<Vec<Tstrata_types_Check>>;
let mut t_55: Tstrata_types_DomainError;
v_53 = __f0;
t_54 = k_std_array_concat_a022c4f7_u(v_45.f_2, v_53.f_2);
t_55 = Tstrata_types_DomainError { f_0: v_53.f_0, f_1: v_53.f_1, f_2: t_54, f_3: v_53.f_3 };
r_56 = Tstrata_types_Result_4e089ef6 { v: Arc::new(__nm_Tstrata_types_Result_4e089ef6::C1(t_55)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_4e089ef6::C1(__f0) => {
r_58 = t_40;
}
_ => {
__nm_trap();
}
}
}
t_40 = r_58;
t_42 = (t_42).wrapping_add(1u64);
}
x_59 = t_40;
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4e089ef6::C0(__f0) => {
let mut v_60: Tstd_Tuple4_fa92821b;
let mut t_61: Tstrata_types_Output;
let mut t_62: Tstrata_kernel_ledger_Decided;
v_60 = __f0;
t_61 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C9(v_60.f_3)) };
t_62 = Tstrata_kernel_ledger_Decided { f_0: v_60.f_0, f_1: v_60.f_1, f_2: v_60.f_2, f_3: t_61 };
r_64 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_62)) };
}
__nm_Tstrata_types_Result_4e089ef6::C1(__f0) => {
let mut v_63: Tstrata_types_DomainError;
v_63 = __f0;
r_64 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
r_78 = r_65;
} else {
let mut t_66: Tstrata_types_ErrorKind;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<Vec<Tstrata_types_Check>>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Tstrata_types_Check;
let mut t_75: Arc<Vec<Tstrata_types_Check>>;
let mut t_76: Tstd_Option_d7d56b19;
let mut t_77: Tstrata_types_DomainError;
t_66 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k4eb29876();
t_67 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kbd4573c2();
t_68 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8637861a();
t_71 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k22a6500f();
t_72 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_7, t_73);
t_75 = { let mut __t = t_70; let __v = t_74; __nm_push("strata.kernel.ledger.decide_intent", &mut __t, __v); __t };
t_76 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k3fdccc02();
t_77 = Tstrata_types_DomainError { f_0: t_66, f_1: t_69, f_2: t_75, f_3: t_76 };
r_78 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_77)) };
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
return r_79;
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

pub fn k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5();
}

fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5__nm_init() -> Arc<String> {
return Arc::new(String::from("expiry:"));
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5() -> Arc<String> { __nm_konst(18123326773856063182u64, "k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5", k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5__nm_init) }

pub fn k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7_k80bd8c49();
}

fn k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7_k80bd8c49__nm_init() -> Arc<String> {
return Arc::new(String::from("expiry"));
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7_k80bd8c49() -> Arc<String> { __nm_konst(14455385463104927378u64, "k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7_k80bd8c49", k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7_k80bd8c49__nm_init) }

pub fn k_strata_kernel_ledger_expiry_HOUR_MS_77d697b1(mut a0: u8) -> i64 {
return (3600000u64 as i64);
}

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

pub fn k_strata_kernel_ledger_expiry_cutoff_598e452d_u(mut a0: Tstrata_types_LedgerExpiry, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Tstrata_types_Timestamp;
let mut t_1: i64;
let mut t_2: i64;
t_0 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a0.f_0.clone(), a1);
t_1 = ((a0.f_1) as i64);
t_2 = ((0u64 as i64)).wrapping_sub(t_1);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(a0.f_0, t_0, t_2);
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_159: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k614ec020();
t_1 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k206cf379();
t_2 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k13ebe046();
t_3 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u(t_0, t_1, t_2);
r_159 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
v_4 = __f0.clone();
r_159 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_o0(v_4, a3, a1, a2, a0);
}
_ => {
__nm_trap();
}
}
}
return r_159;
}

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k03891537__nm_init() -> Tstd_Tuple3_801ba4cc {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_2: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = Arc::new(Vec::<Tstrata_types_LedgerPostingResult>::new());
return Tstd_Tuple3_801ba4cc { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k03891537() -> Tstd_Tuple3_801ba4cc { __nm_konst(11532569403251372787u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k03891537", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k03891537__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k04656f12__nm_init() -> Arc<String> {
return Arc::new(String::from(" has not ended its life; the latest that has starts at "));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k04656f12() -> Arc<String> { __nm_konst(10819807941705150226u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k04656f12", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k04656f12__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k13ebe046__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k13ebe046() -> Arc<String> { __nm_konst(10645293734047732520u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k13ebe046", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k13ebe046__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k206cf379__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k206cf379() -> Arc<String> { __nm_konst(15785885499958814927u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k206cf379", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k206cf379__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2519ecd5__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2519ecd5() -> Tstd_Option_1e1b3699 { __nm_konst(17682472653283599837u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2519ecd5", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2519ecd5__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k297bcac4__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k297bcac4() -> Tstrata_types_ErrorKind { __nm_konst(6158744600555364394u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k297bcac4", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k297bcac4__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2f17d595__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2f17d595() -> Tstrata_types_ErrorKind { __nm_konst(499755927607516820u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2f17d595", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2f17d595__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k3f6aec25__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:bucket-alive"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k3f6aec25() -> Arc<String> { __nm_konst(15589481001418070286u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k3f6aec25", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k3f6aec25__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k44525367__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:expiry"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k44525367() -> Arc<String> { __nm_konst(3304845313457779512u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k44525367", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k44525367__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k4a1707a7__nm_init() -> Arc<Vec<Tstrata_types_LedgerAccount>> {
return Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k4a1707a7() -> Arc<Vec<Tstrata_types_LedgerAccount>> { __nm_konst(1825286933178442157u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k4a1707a7", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k4a1707a7__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k614ec020__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k614ec020() -> Tstrata_types_ErrorKind { __nm_konst(12950189481348562065u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k614ec020", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k614ec020__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k6ebb9606__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no expiry"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k6ebb9606() -> Arc<String> { __nm_konst(5293558959645634908u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k6ebb9606", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k6ebb9606__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k76c77089__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k76c77089() -> Tstd_Option_dc91a3d8 { __nm_konst(8550663046617021845u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k76c77089", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k76c77089__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k7984c184__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:no-expiry"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k7984c184() -> Arc<String> { __nm_konst(175414514224936112u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k7984c184", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k7984c184__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k94b06e7d__nm_init() -> Arc<String> {
return Arc::new(String::from(" account(s) hold credit in buckets that started at or before "));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k94b06e7d() -> Arc<String> { __nm_konst(13897125187986358403u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k94b06e7d", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k94b06e7d__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k95703ca1__nm_init() -> Arc<Vec<Tstrata_types_LedgerBucket>> {
return Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k95703ca1() -> Arc<Vec<Tstrata_types_LedgerBucket>> { __nm_konst(18358456128369285344u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_k95703ca1", k_strata_kernel_ledger_expiry_decide_3899c10b_u_k95703ca1__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_ka5b59954__nm_init() -> Arc<String> {
return Arc::new(String::from(" entr(ies) of expiry"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_ka5b59954() -> Arc<String> { __nm_konst(16254257805423895188u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_ka5b59954", k_strata_kernel_ledger_expiry_decide_3899c10b_u_ka5b59954__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kb7a02c89__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kb7a02c89() -> Arc<String> { __nm_konst(9277101907820747607u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kb7a02c89", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kb7a02c89__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kbac85e4d__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kbac85e4d() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(6694714307885999728u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kbac85e4d", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kbac85e4d__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd0392996__nm_init() -> Arc<String> {
return Arc::new(String::from("the expiry of credits needs the system or "));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd0392996() -> Arc<String> { __nm_konst(10180012502047248322u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd0392996", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd0392996__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd8637988__nm_init() -> Arc<String> {
return Arc::new(String::from("the unit "));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd8637988() -> Arc<String> { __nm_konst(1935902722780917684u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd8637988", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd8637988__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kdb2f80ca__nm_init() -> Arc<String> {
return Arc::new(String::from("does not hold "));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kdb2f80ca() -> Arc<String> { __nm_konst(1665285064202546016u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kdb2f80ca", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kdb2f80ca__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9687ab7__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9687ab7() -> Tstd_Option_ac72a09a { __nm_konst(10133823777285446812u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9687ab7", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9687ab7__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9e42d10__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:expired"));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9e42d10() -> Arc<String> { __nm_konst(13411633098075013322u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9e42d10", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9e42d10__nm_init) }

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kfebd2d5f__nm_init() -> Arc<String> {
return Arc::new(String::from("the bucket that starts at "));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_kfebd2d5f() -> Arc<String> { __nm_konst(13414164692528126249u64, "k_strata_kernel_ledger_expiry_decide_3899c10b_u_kfebd2d5f", k_strata_kernel_ledger_expiry_decide_3899c10b_u_kfebd2d5f__nm_init) }

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_l_57(mut cp_59: i64, mut a0: Tstrata_types_LedgerBucket) -> u8 {
let mut t_58: i64;
let mut t_60: u8;
let mut t_61: u8;
t_58 = a0.f_0.f_0;
t_60 = (((t_58) <= (cp_59)) as u8);
t_61 = (((0u64) < (a0.f_1)) as u8);
return ((t_60) & (t_61));
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_o0(mut v_4: Tstrata_types_TenantState, mut a3: Tstrata_types_Context, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a0: Tstrata_types_State) -> Tstrata_types_Result_cbcfbeac {
let mut t_5: u8;
let mut r_158: Tstrata_types_Result_cbcfbeac;
let mut r_159: Tstrata_types_Result_cbcfbeac;
t_5 = k_strata_kernel_ledger_expiry_may_expire_f039dac1_u(v_4.clone(), a3.f_1.clone());
if (t_5) != 0 {
r_158 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_o1(v_4, a1, a3, a2, a0);
} else {
let mut t_143: Tstrata_types_ErrorKind;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Tstrata_types_DomainError;
let mut t_148: Arc<Vec<Tstrata_types_Check>>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Tstrata_types_Check;
let mut t_156: Arc<Vec<Tstrata_types_Check>>;
let mut t_157: Tstrata_types_DomainError;
t_143 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2f17d595();
t_144 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd0392996();
t_145 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_146 = __nm_cat(t_144, &*{t_145});
t_147 = k_strata_kernel_intent_DomainError_new_996df661_u(t_143, t_146);
t_148 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kbac85e4d();
t_149 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kb7a02c89();
t_150 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kdb2f80ca();
t_153 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_151, t_154);
t_156 = { let mut __t = t_148; let __v = t_155; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_157 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_147, t_156);
r_158 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_157)) };
}
r_159 = r_158;
return r_159;
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_o1(mut v_4: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerUnit, mut a3: Tstrata_types_Context, mut a2: Tstrata_types_Timestamp, mut a0: Tstrata_types_State) -> Tstrata_types_Result_cbcfbeac {
let mut t_6: Tstd_Option_28ed1865;
let mut r_142: Tstrata_types_Result_cbcfbeac;
let mut r_158: Tstrata_types_Result_cbcfbeac;
t_6 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u(v_4.f_5.clone(), a1.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
let mut t_7: Tstrata_types_ErrorKind;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_DomainError;
t_7 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k297bcac4();
t_8 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k7984c184();
t_9 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kd8637988();
t_10 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k6ebb9606();
t_11 = __nm_cat(a1.f_0, &*{t_10});
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u(t_7, t_8, t_12);
r_142 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_13)) };
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
let mut v_14: Tstrata_types_LedgerExpiry;
v_14 = __f0;
r_142 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_o2(v_14, a3, a2, a1, a0, v_4);
}
_ => {
__nm_trap();
}
}
}
r_158 = r_142;
return r_158;
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_o2(mut v_14: Tstrata_types_LedgerExpiry, mut a3: Tstrata_types_Context, mut a2: Tstrata_types_Timestamp, mut a1: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState) -> Tstrata_types_Result_cbcfbeac {
let mut x_15: Tstrata_types_Timestamp;
let mut x_16: i64;
let mut x_17: i64;
let mut t_18: u8;
let mut r_141: Tstrata_types_Result_cbcfbeac;
let mut r_142: Tstrata_types_Result_cbcfbeac;
x_15 = k_strata_kernel_ledger_expiry_cutoff_598e452d_u(v_14.clone(), a3.f_3.clone());
x_16 = x_15.f_0;
x_17 = a2.f_0.clone();
t_18 = (((x_16) < (x_17)) as u8);
if (t_18) != 0 {
r_141 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_o3(x_17, x_16);
} else {
r_141 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_o4(a1, x_17, a0, v_4, a2, a3, v_14);
}
r_142 = r_141;
return r_142;
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_o3(mut x_17: i64, mut x_16: i64) -> Tstrata_types_Result_cbcfbeac {
let mut t_19: Tstrata_types_ErrorKind;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Big;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Big;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_DomainError;
let mut r_141: Tstrata_types_Result_cbcfbeac;
t_19 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k297bcac4();
t_20 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k3f6aec25();
t_21 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kfebd2d5f();
t_22 = __nm_bofs(((x_17) as i128));
t_23 = __nm_bdec(t_22);
t_24 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k04656f12();
t_25 = __nm_bofs(((x_16) as i128));
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = __nm_cat(t_23, &*{t_27});
t_29 = __nm_cat(t_21, &*{t_28});
t_30 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u(t_19, t_20, t_29);
r_141 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_30)) };
return r_141;
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_o4(mut a1: Tstrata_types_LedgerUnit, mut x_17: i64, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_Context, mut v_14: Tstrata_types_LedgerExpiry) -> Tstrata_types_Result_cbcfbeac {
let mut t_31: u32;
let mut x_32: Tstrata_types_LedgerNeed;
let mut t_33: Tstrata_types_StateNeed;
let mut t_34: u8;
let mut r_140: Tstrata_types_Result_cbcfbeac;
let mut r_141: Tstrata_types_Result_cbcfbeac;
t_31 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
x_32 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C8(a1.clone(), x_17, t_31)) };
t_33 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(x_32.clone())) };
t_34 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_33);
if (t_34) != 0 {
r_140 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_o5(v_4, a1, a2, x_17, a3, v_14);
} else {
let mut t_138: Tstrata_types_StateNeed;
let mut t_139: Tstrata_types_DomainError;
t_138 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(x_32)) };
t_139 = k_strata_kernel_rules_insufficient_f1fa08ec(t_138);
r_140 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_139)) };
}
r_141 = r_140;
return r_141;
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_o5(mut v_4: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut x_17: i64, mut a3: Tstrata_types_Context, mut v_14: Tstrata_types_LedgerExpiry) -> Tstrata_types_Result_cbcfbeac {
let mut r_36: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut x_37: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_38: u32;
let mut t_39: Big;
let mut x_40: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_41: Arc<String>;
let mut t_42: Big;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut x_49: Tstrata_types_Check;
let mut t_50: Tstd_Tuple3_801ba4cc;
let mut t_51: Tstd_Tuple3_801ba4cc;
let mut t_53: u64;
let mut t_54: u64;
let mut x_126: Tstd_Tuple3_801ba4cc;
let mut t_127: Arc<String>;
let mut t_128: Big;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut x_132: Tstrata_types_Check;
let mut t_133: Arc<Vec<Tstrata_types_Check>>;
let mut t_134: Arc<Vec<Tstrata_types_Check>>;
let mut x_135: Arc<Vec<Tstrata_types_Check>>;
let mut t_136: Tstrata_types_Output;
let mut t_137: Tstrata_kernel_ledger_Decided;
let mut r_140: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = v_4.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_36 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k4a1707a7();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
let mut v_35: Tstrata_types_LedgerState;
v_35 = __f0;
r_36 = k_std_map_values_0d00efc3(v_35.f_0);
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
t_38 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
t_39 = __nm_bofu(((t_38) as u128));
x_40 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(x_37, a1.clone(), a2, t_39);
t_41 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k44525367();
t_42 = __nm_bofu((((x_40.len() as u64)) as u128));
t_43 = __nm_bdec(t_42);
t_44 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k94b06e7d();
t_45 = __nm_bofs(((x_17) as i128));
t_46 = __nm_bdec(t_45);
t_47 = __nm_cat(t_44, &*{t_46});
t_48 = __nm_cat(t_43, &*{t_47});
x_49 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_41, t_48);
t_50 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k03891537();
t_51 = t_50;
t_53 = 0u64;
t_54 = (x_40.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.ledger_expiry.decide");
let mut t_52: Tstrata_types_LedgerAccount;
let mut r_63: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut x_64: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_65: Tstd_Tuple4_e7ca5142;
let mut t_66: Tstd_Tuple4_e7ca5142;
let mut t_68: u64;
let mut t_69: u64;
let mut x_125: Tstd_Tuple4_e7ca5142;
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = x_40[__nm_ix(t_53)].clone();
{ let __nm_s = t_52.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_63 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k95703ca1();
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
let mut v_56: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerBucket) -> u8>;
v_56 = __f0.clone();
t_62 = { let __c0 = x_17; (Arc::new(move |_a0: Tstrata_types_LedgerBucket| -> u8 { k_strata_kernel_ledger_expiry_decide_3899c10b_u_l_57(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> u8>) };
r_63 = k_std_array_filter_1af93640_u(t_62, v_56);
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = Tstd_Tuple4_e7ca5142 { f_0: t_52, f_1: t_51.f_0, f_2: t_51.f_1, f_3: t_51.f_2 };
t_66 = t_65;
t_68 = 0u64;
t_69 = (x_64.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.ledger_expiry.decide");
let mut t_67: Tstrata_types_LedgerBucket;
let mut t_71: i64;
let mut x_72: i64;
let mut t_73: Tstrata_types_LedgerAmount;
let mut x_74: i64;
let mut x_75: i64;
let mut t_76: Tstd_Option_3b775134;
let mut r_78: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut x_79: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut x_80: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_81: Tstd_Option_ddb9eb7d;
let mut t_82: Tstrata_types_LedgerAccountId;
let mut x_83: Arc<String>;
let mut t_84: u64;
let mut x_85: u64;
let mut x_86: Tstrata_types_LedgerAmount;
let mut x_87: Tstrata_types_LedgerAmount;
let mut x_88: Tstrata_types_LedgerAmount;
let mut x_89: Tstd_Option_3b775134;
let mut t_90: Tstrata_types_LedgerAccountId;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstd_Option_1e1b3699;
let mut t_94: Tstd_Option_dc91a3d8;
let mut t_95: Tstd_Option_ac72a09a;
let mut t_96: Tstd_Option_ac72a09a;
let mut t_97: Tstd_Option_ac72a09a;
let mut x_98: Tstrata_types_LedgerEntry;
let mut x_99: Tstrata_types_LedgerEntry;
let mut x_100: Tstd_Option_ac72a09a;
let mut t_101: Tstrata_types_LedgerAccountId;
let mut t_102: Tstd_Option_fa0a2375;
let mut t_103: Tstrata_types_LedgerUnit;
let mut t_104: Tstrata_types_LedgerScope;
let mut t_105: Tstrata_types_Timestamp;
let mut t_106: Arc<Vec<Tstrata_types_LedgerPeriodTotal>>;
let mut x_107: Tstrata_types_LedgerAccount;
let mut t_108: Tstd_Option_fa0a2375;
let mut r_114: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_115: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_116: Tstrata_types_LedgerBalance;
let mut t_117: Tstrata_types_LedgerPostingResult;
let mut x_118: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
let mut t_119: Tstrata_types_LedgerDelta;
let mut t_120: Tstrata_types_DeltaOp;
let mut t_121: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_122: Tstrata_types_LedgerDelta;
let mut t_123: Tstrata_types_DeltaOp;
let mut x_124: Arc<Vec<Tstrata_types_DeltaOp>>;
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_64[__nm_ix(t_68)].clone();
t_71 = ((t_67.f_1) as i64);
x_72 = ((0u64 as i64)).wrapping_sub(t_71);
t_73 = t_66.f_0.f_4.clone();
x_74 = t_73.f_0;
x_75 = (x_74).wrapping_add(x_72);
t_76 = t_66.f_0.f_8.clone();
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b775134::C0 => {
r_78 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k95703ca1();
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
let mut v_77: Arc<Vec<Tstrata_types_LedgerBucket>>;
v_77 = __f0;
r_78 = v_77;
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
x_80 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(x_79, x_74, x_72, a3.f_3.clone(), v_14.clone());
t_81 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_66.f_0.clone())) };
t_82 = t_66.f_0.f_0.clone();
x_83 = k_strata_kernel_ledger_chain_previous_of_a6667eca_u(t_81, t_82);
t_84 = t_66.f_0.f_5.clone();
x_85 = (t_84).wrapping_add(1u64);
x_86 = Tstrata_types_LedgerAmount { f_0: x_72 };
x_87 = Tstrata_types_LedgerAmount { f_0: x_74 };
x_88 = Tstrata_types_LedgerAmount { f_0: x_75 };
x_89 = k_strata_kernel_ledger_expiry_header_bucke_48b95898(x_80);
t_90 = t_66.f_0.f_0.clone();
t_91 = k_strata_kernel_ledger_expiry_expiry_key_823a0633(t_67.f_0);
t_92 = k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7(0u8);
t_93 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k2519ecd5();
t_94 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k76c77089();
t_95 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9687ab7();
t_96 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9687ab7();
t_97 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9687ab7();
x_98 = Tstrata_types_LedgerEntry { f_0: t_90, f_1: x_85, f_2: x_86.clone(), f_3: t_91, f_4: t_92, f_5: t_93, f_6: a3.f_3.clone(), f_7: t_94, f_8: t_95, f_9: t_96, f_10: t_97 };
x_99 = k_strata_kernel_ledger_chain_seal_d53f28e4_u(x_98, x_83);
x_100 = x_99.f_10.clone();
t_101 = t_66.f_0.f_0.clone();
t_102 = t_66.f_0.f_1.clone();
t_103 = t_66.f_0.f_2.clone();
t_104 = t_66.f_0.f_3.clone();
t_105 = t_66.f_0.f_6.clone();
t_106 = t_66.f_0.f_7.clone();
x_107 = Tstrata_types_LedgerAccount { f_0: t_101, f_1: t_102, f_2: t_103, f_3: t_104, f_4: x_88.clone(), f_5: x_85, f_6: t_105, f_7: t_106, f_8: x_89, f_9: x_100 };
t_108 = t_66.f_0.f_1.clone();
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_114 = t_66.f_2;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_109: Tstrata_types_LedgerOwner;
let mut t_110: Tstrata_types_LedgerAccountId;
let mut t_111: Tstrata_types_LedgerScope;
let mut t_112: Arc<String>;
let mut t_113: Tstrata_types_EventBody;
v_109 = __f0;
t_110 = t_66.f_0.f_0.clone();
t_111 = t_66.f_0.f_3;
t_112 = k_strata_kernel_ledger_expiry_EXPIRY_REASO_2a77ffd7(0u8);
t_113 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C8(t_110, v_109, a1.clone(), t_111, x_86, x_88, x_87, x_85, t_112)) };
r_114 = { let mut __t = t_66.f_2; let __v = t_113; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_115 = r_114;
t_116 = k_strata_kernel_ledger_balance_of_39f03729(x_107.clone());
t_117 = Tstrata_types_LedgerPostingResult { f_0: x_99.clone(), f_1: t_116, f_2: 0u8 };
x_118 = { let mut __t = t_66.f_3; let __v = t_117; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_119 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C0(x_107.clone())) };
t_120 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_119)) };
t_121 = { let mut __t = t_66.f_1; let __v = t_120; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_122 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C1(x_99)) };
t_123 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_122)) };
x_124 = { let mut __t = t_121; let __v = t_123; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_66 = Tstd_Tuple4_e7ca5142 { f_0: x_107, f_1: x_124, f_2: x_115, f_3: x_118 };
t_68 = (t_68).wrapping_add(1u64);
}
x_125 = t_66;
t_51 = Tstd_Tuple3_801ba4cc { f_0: x_125.f_1, f_1: x_125.f_2, f_2: x_125.f_3 };
t_53 = (t_53).wrapping_add(1u64);
}
x_126 = t_51;
t_127 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kf9e42d10();
t_128 = __nm_bofu((((x_126.f_2.len() as u64)) as u128));
t_129 = __nm_bdec(t_128);
t_130 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_ka5b59954();
t_131 = __nm_cat(t_129, &*{t_130});
x_132 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_127, t_131);
t_133 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_kbac85e4d();
t_134 = { let mut __t = t_133; let __v = x_49; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
x_135 = { let mut __t = t_134; let __v = x_132; __nm_push("strata.kernel.ledger_expiry.decide", &mut __t, __v); __t };
t_136 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C9(x_126.f_2)) };
t_137 = Tstrata_kernel_ledger_Decided { f_0: x_126.f_0, f_1: x_126.f_1, f_2: x_135, f_3: t_136 };
r_140 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_137)) };
return r_140;
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(mut a0: Arc<Vec<Tstrata_types_LedgerAccount>>, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
let mut t_3: u64;
let mut t_4: u64;
let mut x_14: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
let mut t_15: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
let mut t_16: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
let mut t_18: u64;
let mut t_19: u64;
let mut x_40: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
let mut t_41: Big;
let mut t_42: u8;
let mut r_43: Big;
let mut x_44: Big;
let mut t_45: Big;
let mut t_46: Big;
let mut x_47: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
let mut t_49: Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>;
let mut t_50: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_51: u64;
let mut t_52: u64;
t_0 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_k39d57fc5();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
let mut t_2: Tstrata_types_LedgerAccount;
let mut t_6: u8;
let mut r_13: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_2.f_2.clone(), a1.clone());
if (t_6) != 0 {
let mut t_7: Tstd_Option_b2614e51;
let mut r_12: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
t_7 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(t_2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_12 = t_1;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_8: Tstrata_types_Timestamp;
let mut t_9: u8;
let mut r_11: Arc<Vec<Tstd_Tuple2_4b7f28fd>>;
v_8 = __f0;
t_9 = (((v_8.f_0.clone()) <= (a2.f_0.clone())) as u8);
if (t_9) != 0 {
let mut t_10: Tstd_Tuple2_4b7f28fd;
t_10 = Tstd_Tuple2_4b7f28fd { f_0: t_2, f_1: v_8 };
r_11 = { let mut __t = t_1; let __v = t_10; __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut __t, __v); __t };
} else {
r_11 = t_1;
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
} else {
r_13 = t_1;
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
x_14 = t_1;
t_15 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_k39d57fc5();
t_16 = t_15;
t_18 = 0u64;
t_19 = (x_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
let mut t_17: Tstd_Tuple2_4b7f28fd;
let mut t_21: Big;
let mut t_22: Big;
let mut t_24: u64;
let mut t_25: u64;
let mut x_39: Big;
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = x_14[__nm_ix(t_18)].clone();
t_21 = Big::S(0i64);
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_16.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
let mut t_23: Tstd_Tuple2_4b7f28fd;
let mut x_27: i64;
let mut x_28: i64;
let mut x_29: Tstrata_types_LedgerAccountId;
let mut x_30: Tstrata_types_LedgerAccountId;
let mut t_31: u8;
let mut r_36: u8;
let mut r_38: Big;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_16[__nm_ix(t_24)].clone();
x_27 = t_23.f_1.f_0;
x_28 = t_17.f_1.f_0.clone();
x_29 = t_23.f_0.f_0;
x_30 = t_17.f_0.f_0.clone();
t_31 = (((x_27) < (x_28)) as u8);
if (t_31) != 0 {
r_36 = 1u8;
} else {
let mut t_32: u8;
let mut r_35: u8;
t_32 = (((x_28) < (x_27)) as u8);
if (t_32) != 0 {
r_35 = 0u8;
} else {
let mut t_33: Tstd_Ordering;
let mut r_34: u8;
t_33 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(x_29, x_30);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_34 = 0u8;
}
_ => {
r_34 = 1u8;
}
}
}
r_35 = r_34;
}
r_36 = r_35;
}
if (r_36) != 0 {
let mut t_37: Big;
t_37 = Big::S(1i64);
r_38 = __nm_badd(t_22, t_37);
} else {
r_38 = t_22;
}
t_22 = r_38;
t_24 = (t_24).wrapping_add(1u64);
}
x_39 = t_22;
t_16 = k_std_array_insert_at_b818da3b_u(t_16, x_39, t_17);
t_18 = (t_18).wrapping_add(1u64);
}
x_40 = t_16;
t_41 = __nm_bofu((((x_40.len() as u64)) as u128));
t_42 = __nm_blt(a3.clone(), t_41);
if (t_42) != 0 {
r_43 = a3;
} else {
r_43 = __nm_bofu((((x_40.len() as u64)) as u128));
}
x_44 = r_43;
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((x_40.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (((__nm_blt(x_44.clone(), Big::S(0i64))) | (((__nm_blt(t_46.clone(), t_45.clone())) | (__nm_blt(__nm_bsub(t_46.clone(), t_45.clone()), x_44.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.due_accounts", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_47 = __nm_arr_slice("strata.kernel.ledger_expiry.due_accounts", x_40, ((__nm_btos(t_45)) as u64), ((__nm_btos(x_44)) as u64));
t_49 = { (Arc::new(move |_a0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_48(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>) };
t_50 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_51 = 0u64;
t_52 = (x_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
{ let __v = (&*(t_49.clone()))(x_47[__nm_ix(t_51)].clone()); __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut t_50, __v); }
t_51 = (t_51).wrapping_add(1u64);
}
return t_50;
}

fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_k39d57fc5__nm_init() -> Arc<Vec<Tstd_Tuple2_4b7f28fd>> {
return Arc::new(Vec::<Tstd_Tuple2_4b7f28fd>::new());
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_k39d57fc5() -> Arc<Vec<Tstd_Tuple2_4b7f28fd>> { __nm_konst(14043412880236500320u64, "k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_k39d57fc5", k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_k39d57fc5__nm_init) }

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_48(mut a0: Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount {
return a0.f_0;
}

pub fn k_strata_kernel_ledger_expiry_expiry_key_823a0633(mut a0: Tstrata_types_Timestamp) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Arc<String>;
t_0 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_1 = __nm_bofs(((a0.f_0) as i128));
t_2 = __nm_bdec(t_1);
return __nm_cat(t_0, &*{t_2});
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

pub fn k_strata_kernel_ledger_expiry_may_expire_f039dac1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut t_0: Arc<String>;
let mut t_1: Tstrata_types_Grant;
let mut t_2: Tstd_Set_1aa56dfa;
let mut x_3: u8;
let mut r_5: u8;
t_0 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_1 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_0)) };
t_2 = k_std_set_singleton_448112f6(t_1);
x_3 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1.clone(), t_2);
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_5 = 1u8;
}
_ => {
r_5 = x_3;
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_b2614e51 {
let mut r_8: Tstd_Option_b2614e51;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b775134::C0 => {
r_8 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d();
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_7: Tstd_Option_b2614e51;
v_0 = __f0;
t_1 = __nm_bofu((((v_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_7 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d();
} else {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Tstrata_types_LedgerBucket;
t_4 = Big::S(0i64);
t_5 = __nm_bofu((((v_0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_5, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.oldest_bucket", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_6 = {v_0}[__nm_ix(((__nm_btos(t_4)) as u64))].clone();
r_7 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_6.f_0)) };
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

fn k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d__nm_init() -> Tstd_Option_b2614e51 {
return Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}

pub fn k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d() -> Tstd_Option_b2614e51 { __nm_konst(18351661889021365127u64, "k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d", k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d__nm_init) }

pub fn k_strata_kernel_ledger_expiry_refuse_with_db919004_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
let mut t_4: Arc<Vec<Tstrata_types_Check>>;
let mut t_5: Tstrata_types_Check;
let mut t_6: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k5f929ead();
t_1 = __nm_cat(a1.clone(), &*{t_0});
t_2 = __nm_cat(t_1, &*{a2.clone()});
t_3 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, t_2);
t_4 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k085cf882();
t_5 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.ledger_expiry.refuse_with", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_3, t_6);
}

fn k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k085cf882__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k085cf882() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(7389477202456466374u64, "k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k085cf882", k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k085cf882__nm_init) }

fn k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k5f929ead__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k5f929ead() -> Arc<String> { __nm_konst(6601047979709233191u64, "k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k5f929ead", k_strata_kernel_ledger_expiry_refuse_with_db919004_u_k5f929ead__nm_init) }

pub fn k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(mut a0: Tstrata_types_LedgerPeriod, mut a1: Tstrata_types_Timestamp, mut a2: i64) -> Tstrata_types_Timestamp {
let mut r_32: Tstrata_types_Timestamp;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
let mut t_0: i64;
let mut t_1: i64;
let mut t_2: i64;
t_0 = k_strata_kernel_ledger_expiry_HOUR_MS_77d697b1(0u8);
t_1 = (a2).wrapping_mul(t_0);
t_2 = (a1.f_0).wrapping_add(t_1);
r_32 = Tstrata_types_Timestamp { f_0: t_2 };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
let mut t_3: i64;
let mut t_4: i64;
let mut t_5: i64;
t_3 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_4 = (a2).wrapping_mul(t_3);
t_5 = (a1.f_0).wrapping_add(t_4);
r_32 = Tstrata_types_Timestamp { f_0: t_5 };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
let mut t_6: i64;
let mut t_7: i64;
let mut t_8: i64;
let mut t_9: i64;
t_6 = (a2).wrapping_mul((7u64 as i64));
t_7 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_8 = (t_6).wrapping_mul(t_7);
t_9 = (a1.f_0).wrapping_add(t_8);
r_32 = Tstrata_types_Timestamp { f_0: t_9 };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
let mut t_10: Big;
let mut t_11: i64;
let mut t_12: Big;
let mut t_13: Big;
let mut x_14: i64;
let mut x_15: Tstd_Tuple2_ebe226a8;
let mut t_16: i64;
let mut t_17: i64;
let mut t_18: i64;
let mut x_19: i64;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut x_23: i64;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: i64;
let mut x_28: i64;
let mut t_29: i64;
let mut t_30: i64;
let mut t_31: i64;
t_10 = __nm_bofs(((a1.f_0) as i128));
t_11 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_12 = __nm_bofs(((t_11) as i128));
t_13 = k_std_int_div_euclid_e279a2e8_u(t_10, t_12);
if (((__nm_blt(t_13.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_14 = ((__nm_btos(t_13)) as i64);
x_15 = k_strata_kernel_ledger_civil_month_40a95737(x_14);
t_16 = (x_15.f_0).wrapping_mul((12u64 as i64));
t_17 = (x_15.f_1).wrapping_sub((1u64 as i64));
t_18 = (t_16).wrapping_add(t_17);
x_19 = (t_18).wrapping_add(a2);
t_20 = __nm_bofs(((x_19) as i128));
t_21 = Big::S(12i64);
t_22 = k_std_int_div_euclid_e279a2e8_u(t_20, t_21);
if (((__nm_blt(t_22.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_22.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_23 = ((__nm_btos(t_22)) as i64);
t_24 = __nm_bofs(((x_19) as i128));
t_25 = Big::S(12i64);
t_26 = k_std_int_rem_euclid_cb15806e_u(t_24, t_25);
if (((__nm_blt(t_26.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_26.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_27 = ((__nm_btos(t_26)) as i64);
x_28 = (t_27).wrapping_add((1u64 as i64));
t_29 = k_strata_kernel_ledger_days_from_civil_6236a38d_u(x_23, x_28, (1u64 as i64));
t_30 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_31 = (t_29).wrapping_mul(t_30);
r_32 = Tstrata_types_Timestamp { f_0: t_31 };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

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

pub fn k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040();
}

fn k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger_max_transaction_legs"));
}

pub fn k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040() -> Arc<String> { __nm_konst(525229090378082263u64, "k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040", k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040__nm_init) }

pub fn k_strata_kernel_ledger_transaction_MAX_OPE_3c224c4a(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f();
}

fn k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f__nm_init() -> Arc<String> {
return Arc::new(String::from("transfer"));
}

pub fn k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f() -> Arc<String> { __nm_konst(1712377295300515633u64, "k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f", k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f__nm_init) }

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerTransaction, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_37: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k4af353d3();
t_1 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k41e3e29e();
t_2 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kd2b89649();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_37 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut x_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut t_10: u8;
let mut r_36: Tstrata_types_Result_cbcfbeac;
v_4 = __f0.clone();
t_5 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kc215f79e();
t_6 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
x_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_9 = k_strata_kernel_ledger_holds_d112e576_u(v_4, a2.f_1.clone(), t_8);
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_DomainError;
let mut t_16: Arc<Vec<Tstrata_types_Check>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_types_Check;
let mut t_21: Arc<Vec<Tstrata_types_Check>>;
let mut t_22: Tstrata_types_DomainError;
t_11 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k0fca1783();
t_12 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kef0f2dc4();
t_13 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, t_14);
t_16 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kea96fe66();
t_17 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kbc96d59a();
t_18 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_7, t_19);
t_21 = { let mut __t = t_16; let __v = t_20; __nm_push("strata.kernel.ledger_transaction.decide", &mut __t, __v); __t };
t_22 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_15, t_21);
r_36 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_22)) };
} else {
let mut t_23: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_24: Tstrata_types_Result_cbcfbeac;
let mut r_35: Tstrata_types_Result_cbcfbeac;
t_23 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k9386a8f5();
x_24 = k_strata_kernel_ledger_transaction_post_9fd77b34_u(a0, t_23, a1, a2);
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_25: Tstrata_kernel_ledger_Decided;
let mut t_26: Arc<Vec<Tstrata_types_Check>>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_Check;
let mut t_31: Arc<Vec<Tstrata_types_Check>>;
let mut t_32: Arc<Vec<Tstrata_types_Check>>;
let mut t_33: Tstrata_kernel_ledger_Decided;
v_25 = __f0;
t_26 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kea96fe66();
t_27 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k2fd1adae();
t_28 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_7, t_29);
t_31 = { let mut __t = t_26; let __v = t_30; __nm_push("strata.kernel.ledger_transaction.decide", &mut __t, __v); __t };
t_32 = k_std_array_concat_a022c4f7_u(t_31, v_25.f_2);
t_33 = Tstrata_kernel_ledger_Decided { f_0: v_25.f_0, f_1: v_25.f_1, f_2: t_32, f_3: v_25.f_3 };
r_35 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_33)) };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_34: Tstrata_types_DomainError;
v_34 = __f0;
r_35 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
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

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k0fca1783__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k0fca1783() -> Tstrata_types_ErrorKind { __nm_konst(3725448141816397075u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k0fca1783", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k0fca1783__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k2fd1adae__nm_init() -> Arc<String> {
return Arc::new(String::from("holds "));
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k2fd1adae() -> Arc<String> { __nm_konst(612195190024830292u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k2fd1adae", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k2fd1adae__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k41e3e29e__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k41e3e29e() -> Arc<String> { __nm_konst(4568055588307881035u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k41e3e29e", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k41e3e29e__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k4af353d3__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k4af353d3() -> Tstrata_types_ErrorKind { __nm_konst(8523356394567985542u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k4af353d3", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k4af353d3__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k9386a8f5__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k9386a8f5() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(6356867209280304668u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k9386a8f5", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k9386a8f5__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kbc96d59a__nm_init() -> Arc<String> {
return Arc::new(String::from("does not hold "));
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kbc96d59a() -> Arc<String> { __nm_konst(1299756659702386543u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kbc96d59a", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kbc96d59a__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kc215f79e__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kc215f79e() -> Arc<String> { __nm_konst(8309888688730535782u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kc215f79e", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kc215f79e__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kd2b89649__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kd2b89649() -> Arc<String> { __nm_konst(5676902148635500900u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kd2b89649", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kd2b89649__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kea96fe66__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kea96fe66() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(9387643412576490372u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kea96fe66", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kea96fe66__nm_init) }

fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kef0f2dc4__nm_init() -> Arc<String> {
return Arc::new(String::from("a posting needs the capability "));
}

pub fn k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kef0f2dc4() -> Arc<String> { __nm_konst(15827433050427372822u64, "k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kef0f2dc4", k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kef0f2dc4__nm_init) }

pub fn k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u(mut a0: Arc<String>, mut a1: Big) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_0 = k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u_k70e4692b();
t_1 = __nm_bdec(a1);
t_2 = __nm_cat(t_0, &*{t_1});
return __nm_cat(a0, &*{t_2});
}

fn k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u_k70e4692b__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u_k70e4692b() -> Arc<String> { __nm_konst(8353840689487120239u64, "k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u_k70e4692b", k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u_k70e4692b__nm_init) }

pub fn k_strata_kernel_ledger_transaction_leg_req_5228a446_u(mut a0: Tstrata_types_LedgerTransaction, mut a1: Big) -> Tstrata_types_LedgerPostingRequest {
let mut x_0: Big;
let mut t_1: u8;
let mut r_7: Tstrata_types_LedgerPostingRequest;
x_0 = __nm_bofu((((a0.f_4.len() as u64)) as u128));
t_1 = __nm_ble(x_0, a1.clone());
if (t_1) != 0 {
let mut r_2: Tstrata_types_LedgerPostingRequest;
__nm_fail("strata.kernel.ledger_transaction.leg_request", &*{Arc::new(String::from("index out of bounds"))});
r_7 = r_2;
} else {
let mut t_3: Big;
let mut x_4: Tstrata_types_LedgerLeg;
let mut t_5: Arc<String>;
let mut t_6: Tstd_Option_dc91a3d8;
t_3 = __nm_bofu((((a0.f_4.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.leg_request", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = {a0.f_4}[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_kernel_ledger_transaction_leg_key_a8ff8339_u(a0.f_1, a1);
t_6 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u_kfaaeb5d7();
r_7 = Tstrata_types_LedgerPostingRequest { f_0: x_4.f_0, f_1: x_4.f_1, f_2: x_4.f_2, f_3: t_5, f_4: a0.f_2, f_5: t_6, f_6: x_4.f_3 };
}
return r_7;
}

fn k_strata_kernel_ledger_transaction_leg_req_5228a446_u_kfaaeb5d7__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_ledger_transaction_leg_req_5228a446_u_kfaaeb5d7() -> Tstd_Option_dc91a3d8 { __nm_konst(812070524543283825u64, "k_strata_kernel_ledger_transaction_leg_req_5228a446_u_kfaaeb5d7", k_strata_kernel_ledger_transaction_leg_req_5228a446_u_kfaaeb5d7__nm_init) }

pub fn k_strata_kernel_ledger_transaction_max_leg_0f091deb(mut a0: Tstrata_types_TenantState) -> Big {
let mut x_0: Big;
let mut t_1: Arc<String>;
let mut x_2: Tstrata_types_SettingId;
let mut t_3: Tstrata_types_Principal;
let mut x_4: Tstrata_types_Result_f4719800;
let mut r_17: Big;
x_0 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_1 = k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4(0u8);
x_2 = Tstrata_types_SettingId { f_0: t_1 };
t_3 = k_strata_kernel_ledger_transaction_max_leg_0f091deb_ka7620fdd();
x_4 = k_strata_kernel_settings_resolve_93b8e592_u(a0, t_3, x_2);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
let mut v_5: Tstrata_types_SettingResolution;
let mut r_15: Big;
v_5 = __f0;
{ let __nm_s = v_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_7: i64;
let mut t_8: u8;
let mut r_10: Big;
v_7 = __f0;
t_8 = ((((2u64 as i64)) <= (v_7)) as u8);
if (t_8) != 0 {
let mut t_9: Big;
t_9 = __nm_bofs(((v_7) as i128));
r_10 = k_std_int_min_dc475d91_u(t_9, x_0);
} else {
r_10 = x_0;
}
r_15 = r_10;
}
_ => {
r_15 = x_0;
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
r_17 = x_0;
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_ledger_transaction_max_leg_0f091deb_ka7620fdd__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_ledger_transaction_max_leg_0f091deb_ka7620fdd() -> Tstrata_types_Principal { __nm_konst(5963544261807236330u64, "k_strata_kernel_ledger_transaction_max_leg_0f091deb_ka7620fdd", k_strata_kernel_ledger_transaction_max_leg_0f091deb_ka7620fdd__nm_init) }

pub fn k_strata_kernel_ledger_transaction_post_9fd77b34_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Arc<Vec<Tstd_Option_dc91a3d8>>;
t_0 = k_strata_kernel_ledger_transaction_post_9fd77b34_u_k660c0a9a();
return k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(a0, a1, a2, t_0, a3);
}

fn k_strata_kernel_ledger_transaction_post_9fd77b34_u_k660c0a9a__nm_init() -> Arc<Vec<Tstd_Option_dc91a3d8>> {
return Arc::new(Vec::<Tstd_Option_dc91a3d8>::new());
}

pub fn k_strata_kernel_ledger_transaction_post_9fd77b34_u_k660c0a9a() -> Arc<Vec<Tstd_Option_dc91a3d8>> { __nm_konst(14199548349588442676u64, "k_strata_kernel_ledger_transaction_post_9fd77b34_u_k660c0a9a", k_strata_kernel_ledger_transaction_post_9fd77b34_u_k660c0a9a__nm_init) }

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_180: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kae11c0bd();
t_1 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k7793f98b();
t_2 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd13a4699();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_180 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
v_4 = __f0.clone();
r_180 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_o0(a4, a2, v_4, a3, a1, a0);
}
_ => {
__nm_trap();
}
}
}
return r_180;
}

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k00395eb4__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:header-incomplete"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k00395eb4() -> Arc<String> { __nm_konst(9184545618725206998u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k00395eb4", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k00395eb4__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k09a6703f__nm_init() -> Arc<Vec<Tstd_Tuple2_df812b3d>> {
return Arc::new(Vec::<Tstd_Tuple2_df812b3d>::new());
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k09a6703f() -> Arc<Vec<Tstd_Tuple2_df812b3d>> { __nm_konst(6983120712972360889u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k09a6703f", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k09a6703f__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k0e07ec8d__nm_init() -> Tstd_Option_1f3dced6 {
return Tstd_Option_1f3dced6 { v: Arc::new(__nm_Tstd_Option_1f3dced6::C0) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k0e07ec8d() -> Tstd_Option_1f3dced6 { __nm_konst(16908671550338650759u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k0e07ec8d", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k0e07ec8d__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k190cbc65__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k190cbc65() -> Arc<String> { __nm_konst(3114558316176178801u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k190cbc65", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k190cbc65__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k2eb7d490__nm_init() -> Arc<String> {
return Arc::new(String::from("a transaction names at most "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k2eb7d490() -> Arc<String> { __nm_konst(13559650083296501750u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k2eb7d490", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k2eb7d490__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k363dda34__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k363dda34() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17850256148044716899u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k363dda34", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k363dda34__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k38693182__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k38693182() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(15898635465396650725u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k38693182", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k38693182__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3bfe3085__nm_init() -> Arc<String> {
return Arc::new(String::from(", key "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3bfe3085() -> Arc<String> { __nm_konst(5517221712294428832u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3bfe3085", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3bfe3085__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3fb9164b__nm_init() -> Arc<String> {
return Arc::new(String::from("a transaction has at least two entries, not "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3fb9164b() -> Arc<String> { __nm_konst(3798309707292809392u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3fb9164b", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3fb9164b__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k44f2ed64__nm_init() -> Arc<String> {
return Arc::new(String::from(" entries net to zero in "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k44f2ed64() -> Arc<String> { __nm_konst(3948604201921122465u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k44f2ed64", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k44f2ed64__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4c6dc356__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:too-many-legs"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4c6dc356() -> Arc<String> { __nm_konst(1807034389904007268u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4c6dc356", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4c6dc356__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4cdbf3df__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4cdbf3df() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(5071988300642285590u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4cdbf3df", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4cdbf3df__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4df5468c__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4df5468c() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(8619324085268202837u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4df5468c", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4df5468c__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k5c77ae39__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:header"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k5c77ae39() -> Arc<String> { __nm_konst(4842877189172999025u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k5c77ae39", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k5c77ae39__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k60dc6e04__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:balanced"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k60dc6e04() -> Arc<String> { __nm_konst(14065452719522756737u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k60dc6e04", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k60dc6e04__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k639fe1f7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k639fe1f7() -> Tstrata_types_ErrorKind { __nm_konst(8938573285895033980u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k639fe1f7", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k639fe1f7__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645() -> Tstrata_types_ErrorKind { __nm_konst(7198431887455971898u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k6bab3885__nm_init() -> Arc<String> {
return Arc::new(String::from("the amounts of unit "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k6bab3885() -> Arc<String> { __nm_konst(5992442562864630905u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k6bab3885", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k6bab3885__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k747e3993__nm_init() -> Arc<String> {
return Arc::new(String::from("the idempotency key"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k747e3993() -> Arc<String> { __nm_konst(14479538052830735804u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k747e3993", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k747e3993__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k7793f98b__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k7793f98b() -> Arc<String> { __nm_konst(8885542255308435415u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k7793f98b", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k7793f98b__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k79f88584__nm_init() -> Arc<String> {
return Arc::new(String::from("the operation"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k79f88584() -> Arc<String> { __nm_konst(12534852931084136970u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k79f88584", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k79f88584__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k815621f5__nm_init() -> Arc<String> {
return Arc::new(String::from(" unit(s)"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k815621f5() -> Arc<String> { __nm_konst(15249906892424984315u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k815621f5", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k815621f5__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k923dc2be__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unbalanced-transaction"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k923dc2be() -> Arc<String> { __nm_konst(5127343598633097372u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k923dc2be", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k923dc2be__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k9d0a1464__nm_init() -> Arc<String> {
return Arc::new(String::from("the actor"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k9d0a1464() -> Arc<String> { __nm_konst(11009509693647381650u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k9d0a1464", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k9d0a1464__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ka1ae19af__nm_init() -> Arc<Vec<Tstrata_types_LedgerPostingResult>> {
return Arc::new(Vec::<Tstrata_types_LedgerPostingResult>::new());
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ka1ae19af() -> Arc<Vec<Tstrata_types_LedgerPostingResult>> { __nm_konst(7343196610023308818u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ka1ae19af", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ka1ae19af__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kae11c0bd__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kae11c0bd() -> Tstrata_types_ErrorKind { __nm_konst(7089511866759214846u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kae11c0bd", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kae11c0bd__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kbb0e6c6a__nm_init() -> Arc<String> {
return Arc::new(String::from(", not to zero"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kbb0e6c6a() -> Arc<String> { __nm_konst(3309581116755128424u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kbb0e6c6a", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kbb0e6c6a__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kc06430b8__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kc06430b8() -> Arc<Vec<Arc<String>>> { __nm_konst(11823235950765802762u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kc06430b8", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kc06430b8__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kcd39b0fd__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kcd39b0fd() -> Arc<String> { __nm_konst(7025463495989755561u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kcd39b0fd", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kcd39b0fd__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd13a4699__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd13a4699() -> Arc<String> { __nm_konst(5429936967683011667u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd13a4699", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd13a4699__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd1492448__nm_init() -> Arc<String> {
return Arc::new(String::from("a transaction header records "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd1492448() -> Arc<String> { __nm_konst(12613344799378021079u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd1492448", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd1492448__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kdd89bbc8__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kdd89bbc8() -> Tstd_Option_ac72a09a { __nm_konst(13627262754757286885u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kdd89bbc8", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kdd89bbc8__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ke2cfffec__nm_init() -> Arc<String> {
return Arc::new(String::from(" entries, not "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ke2cfffec() -> Arc<String> { __nm_konst(14149526679194712160u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ke2cfffec", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ke2cfffec__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9() -> Arc<String> { __nm_konst(1380004586811429483u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfad7b408__nm_init() -> Arc<String> {
return Arc::new(String::from(" sum to "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfad7b408() -> Arc<String> { __nm_konst(15426973021892185065u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfad7b408", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfad7b408__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfec0a8fb__nm_init() -> Arc<String> {
return Arc::new(String::from("the correlation identifier"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfec0a8fb() -> Arc<String> { __nm_konst(14987413507095115623u64, "k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfec0a8fb", k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfec0a8fb__nm_init) }

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_o0(mut a4: Tstrata_types_Context, mut a2: Tstrata_types_LedgerTransaction, mut v_4: Tstrata_types_TenantState, mut a3: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State) -> Tstrata_types_Result_cbcfbeac {
let mut x_5: Tstrata_types_Principal;
let mut r_7: u8;
let mut x_8: u8;
let mut x_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut x_16: u8;
let mut x_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: u8;
let mut t_20: u8;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut x_26: u8;
let mut x_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: u8;
let mut x_30: u8;
let mut t_31: Arc<Vec<Tstd_Tuple2_df812b3d>>;
let mut t_32: Arc<String>;
let mut t_33: Tstd_Tuple2_df812b3d;
let mut t_34: Arc<Vec<Tstd_Tuple2_df812b3d>>;
let mut t_35: Arc<String>;
let mut t_36: Tstd_Tuple2_df812b3d;
let mut t_37: Arc<Vec<Tstd_Tuple2_df812b3d>>;
let mut t_38: Arc<String>;
let mut t_39: Tstd_Tuple2_df812b3d;
let mut t_40: Arc<Vec<Tstd_Tuple2_df812b3d>>;
let mut t_41: Arc<String>;
let mut t_42: Tstd_Tuple2_df812b3d;
let mut x_43: Arc<Vec<Tstd_Tuple2_df812b3d>>;
let mut t_44: Arc<Vec<Arc<String>>>;
let mut t_45: Arc<Vec<Arc<String>>>;
let mut t_47: u64;
let mut t_48: u64;
let mut x_51: Arc<Vec<Arc<String>>>;
let mut t_52: Tstd_Option_ac72a09a;
let mut t_53: Tstd_Option_ac72a09a;
let mut t_55: u64;
let mut t_56: u64;
let mut x_63: Tstd_Option_ac72a09a;
let mut x_64: Arc<Vec<Tstrata_types_Check>>;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: u8;
let mut r_179: Tstrata_types_Result_cbcfbeac;
let mut r_180: Tstrata_types_Result_cbcfbeac;
x_5 = a4.f_1.clone();
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
r_7 = 1u8;
}
_ => {
r_7 = 0u8;
}
}
}
x_8 = r_7;
x_9 = a2.f_0.clone();
t_10 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9();
t_11 = __nm_seq(&*{x_9.clone()}, &*{t_10});
t_12 = ((t_11) ^ (1u8));
t_13 = __nm_bofu(((__nm_sblen(&*{x_9.clone()})) as u128));
t_14 = k_strata_kernel_ledger_transaction_MAX_OPE_3c224c4a(0u8);
t_15 = __nm_ble(t_13, t_14);
x_16 = ((t_12) & (t_15));
x_17 = a2.f_1.clone();
t_18 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9();
t_19 = __nm_seq(&*{x_17.clone()}, &*{t_18});
t_20 = ((t_19) ^ (1u8));
t_21 = __nm_bofu(((__nm_sblen(&*{x_17.clone()})) as u128));
t_22 = Big::S(8i64);
t_23 = __nm_badd(t_21, t_22);
t_24 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_25 = __nm_ble(t_23, t_24);
x_26 = ((t_20) & (t_25));
x_27 = a4.f_4.clone();
t_28 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9();
t_29 = __nm_seq(&*{x_27}, &*{t_28});
x_30 = ((t_29) ^ (1u8));
t_31 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k09a6703f();
t_32 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k9d0a1464();
t_33 = Tstd_Tuple2_df812b3d { f_0: t_32, f_1: x_8 };
t_34 = { let mut __t = t_31; let __v = t_33; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_35 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k79f88584();
t_36 = Tstd_Tuple2_df812b3d { f_0: t_35, f_1: x_16 };
t_37 = { let mut __t = t_34; let __v = t_36; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_38 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k747e3993();
t_39 = Tstd_Tuple2_df812b3d { f_0: t_38, f_1: x_26 };
t_40 = { let mut __t = t_37; let __v = t_39; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_41 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfec0a8fb();
t_42 = Tstd_Tuple2_df812b3d { f_0: t_41, f_1: x_30 };
x_43 = { let mut __t = t_40; let __v = t_42; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
t_44 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kc06430b8();
t_45 = t_44;
t_47 = 0u64;
t_48 = (x_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
let mut t_46: Tstd_Tuple2_df812b3d;
let mut r_50: Arc<Vec<Arc<String>>>;
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = x_43[__nm_ix(t_47)].clone();
if (t_46.f_1) != 0 {
r_50 = t_45;
} else {
r_50 = { let mut __t = t_45; let __v = t_46.f_0; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
}
t_45 = r_50;
t_47 = (t_47).wrapping_add(1u64);
}
x_51 = t_45;
t_52 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kdd89bbc8();
t_53 = t_52;
t_55 = 0u64;
t_56 = (x_51.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
let mut t_54: Arc<String>;
let mut r_62: Tstd_Option_ac72a09a;
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = x_51[__nm_ix(t_55)].clone();
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_62 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_54)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
v_58 = __f0;
t_59 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kcd39b0fd();
t_60 = __nm_cat(v_58, &*{t_59});
t_61 = __nm_cat(t_60, &*{t_54});
r_62 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
t_53 = r_62;
t_55 = (t_55).wrapping_add(1u64);
}
x_63 = t_53;
x_64 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k363dda34();
t_65 = __nm_bofu(((({x_51}.len() as u64)) as u128));
t_66 = Big::S(0i64);
t_67 = __nm_beq(t_65, t_66);
if (t_67) != 0 {
r_179 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_o1(x_9, x_17, x_64, v_4, a2, a4, a3, a1, a0);
} else {
let mut t_172: Tstrata_types_ErrorKind;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut r_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Tstrata_types_DomainError;
t_172 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k639fe1f7();
t_173 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k00395eb4();
t_174 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd1492448();
{ let __nm_s = x_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_176 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_175: Arc<String>;
v_175 = __f0;
r_176 = v_175;
}
_ => {
__nm_trap();
}
}
}
t_177 = __nm_cat(t_174, &*{r_176});
t_178 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_64, t_172, t_173, t_177);
r_179 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_178)) };
}
r_180 = r_179;
return r_180;
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_o1(mut x_9: Arc<String>, mut x_17: Arc<String>, mut x_64: Arc<Vec<Tstrata_types_Check>>, mut v_4: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerTransaction, mut a4: Tstrata_types_Context, mut a3: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State) -> Tstrata_types_Result_cbcfbeac {
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Tstrata_types_Check;
let mut x_75: Arc<Vec<Tstrata_types_Check>>;
let mut x_76: Big;
let mut x_77: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut x_78: Big;
let mut t_79: u8;
let mut r_171: Tstrata_types_Result_cbcfbeac;
let mut r_179: Tstrata_types_Result_cbcfbeac;
t_68 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k5c77ae39();
t_69 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k190cbc65();
t_70 = __nm_cat(t_69, &*{x_9});
t_71 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3bfe3085();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = __nm_cat(t_72, &*{x_17.clone()});
t_74 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_68, t_73);
x_75 = { let mut __t = x_64; let __v = t_74; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
x_76 = k_strata_kernel_ledger_transaction_max_leg_0f091deb(v_4.clone());
x_77 = a2.f_4.clone();
x_78 = __nm_bofu((((x_77.len() as u64)) as u128));
t_79 = __nm_blt(x_76.clone(), x_78.clone());
if (t_79) != 0 {
let mut t_80: Tstrata_types_ErrorKind;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Tstrata_types_DomainError;
t_80 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645();
t_81 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4c6dc356();
t_82 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k2eb7d490();
t_83 = __nm_bdec(x_76);
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ke2cfffec();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = __nm_bdec(x_78);
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_75, t_80, t_81, t_88);
r_171 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_89)) };
} else {
r_171 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_o2(x_78, x_75, x_77, a2, v_4, x_17, a4, a3, a1, a0);
}
r_179 = r_171;
return r_179;
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_o2(mut x_78: Big, mut x_75: Arc<Vec<Tstrata_types_Check>>, mut x_77: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a2: Tstrata_types_LedgerTransaction, mut v_4: Tstrata_types_TenantState, mut x_17: Arc<String>, mut a4: Tstrata_types_Context, mut a3: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State) -> Tstrata_types_Result_cbcfbeac {
let mut t_90: Big;
let mut t_91: u8;
let mut r_170: Tstrata_types_Result_cbcfbeac;
let mut r_171: Tstrata_types_Result_cbcfbeac;
t_90 = Big::S(2i64);
t_91 = __nm_blt(x_78.clone(), t_90);
if (t_91) != 0 {
let mut t_92: Tstrata_types_ErrorKind;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_types_DomainError;
t_92 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645();
t_93 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k923dc2be();
t_94 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3fb9164b();
t_95 = __nm_bdec(x_78);
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_75, t_92, t_93, t_96);
r_170 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_97)) };
} else {
let mut t_98: Tstd_Map_3b03a0d5;
let mut t_99: Tstd_Map_3b03a0d5;
let mut t_101: u64;
let mut t_102: u64;
let mut x_114: Tstd_Map_3b03a0d5;
let mut t_115: Arc<Vec<Tstd_Tuple2_ac3356df>>;
let mut t_116: Tstd_Option_1f3dced6;
let mut t_117: Tstd_Option_1f3dced6;
let mut t_119: u64;
let mut t_120: u64;
let mut x_129: Tstd_Option_1f3dced6;
let mut r_169: Tstrata_types_Result_cbcfbeac;
t_98 = k_std_map_empty_b6f6ac35();
t_99 = t_98;
t_101 = 0u64;
t_102 = (x_77.len() as u64);
'l_L_103: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
let mut t_100: Tstrata_types_LedgerLeg;
let mut t_104: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_105: Tstd_Option_187c1f22;
let mut r_108: i128;
let mut x_109: i128;
let mut t_110: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_111: i64;
let mut t_112: i128;
let mut t_113: i128;
if ((((t_101) >= (t_102)) as u8)) != 0 {
break 'l_L_103;
} else {
}
t_100 = x_77[__nm_ix(t_101)].clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_105 = k_std_map_get_f73568d7_u(t_104, t_99.clone(), t_100.f_1.clone());
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
let mut t_106: Big;
t_106 = Big::S(0i64);
if (((__nm_blt(t_106.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_106.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.post_with", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_108 = ((__nm_btos(t_106)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
let mut v_107: i128;
v_107 = __f0;
r_108 = v_107;
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
t_110 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_111 = t_100.f_2.f_0;
t_112 = ((t_111) as i128);
t_113 = (x_109).wrapping_add(t_112);
t_99 = k_std_map_insert_4fa21d10_u(t_110, t_99, t_100.f_1, t_113);
t_101 = (t_101).wrapping_add(1u64);
}
x_114 = t_99;
t_115 = k_std_map_entries_a5fc55d9(x_114.clone());
t_116 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k0e07ec8d();
t_117 = t_116;
t_119 = 0u64;
t_120 = (t_115.len() as u64);
'l_L_121: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
let mut t_118: Tstd_Tuple2_ac3356df;
let mut r_128: Tstd_Option_1f3dced6;
if ((((t_119) >= (t_120)) as u8)) != 0 {
break 'l_L_121;
} else {
}
t_118 = t_115[__nm_ix(t_119)].clone();
{ let __nm_s = t_117.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1f3dced6::C0 => {
let mut t_122: Big;
let mut t_123: i128;
let mut t_124: u8;
let mut t_125: u8;
let mut r_126: Tstd_Option_1f3dced6;
t_122 = Big::S(0i64);
if (((__nm_blt(t_122.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_122.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.post_with", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_123 = ((__nm_btos(t_122)) as i128);
t_124 = (((t_118.f_1.clone()) == (t_123)) as u8);
t_125 = ((t_124) ^ (1u8));
if (t_125) != 0 {
r_126 = Tstd_Option_1f3dced6 { v: Arc::new(__nm_Tstd_Option_1f3dced6::C1(t_118)) };
} else {
r_126 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k0e07ec8d();
}
r_128 = r_126;
}
__nm_Tstd_Option_1f3dced6::C1(__f0) => {
r_128 = t_117;
}
_ => {
__nm_trap();
}
}
}
t_117 = r_128;
t_119 = (t_119).wrapping_add(1u64);
}
x_129 = t_117;
{ let __nm_s = x_129;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1f3dced6::C0 => {
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Big;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Tstrata_types_Check;
let mut x_140: Arc<Vec<Tstrata_types_Check>>;
let mut x_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: u8;
let mut r_145: Tstd_Tuple2_4e3a805f;
let mut x_146: Tstd_Tuple2_4e3a805f;
let mut r_154: Tstrata_types_Result_cbcfbeac;
t_130 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k60dc6e04();
t_131 = __nm_bdec(x_78.clone());
t_132 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k44f2ed64();
t_133 = __nm_cat(t_131, &*{t_132});
t_134 = k_std_map_size_4517b4c8(x_114);
t_135 = __nm_bdec(t_134);
t_136 = __nm_cat(t_133, &*{t_135});
t_137 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k815621f5();
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_130, t_138);
x_140 = { let mut __t = x_75; let __v = t_139; __nm_push("strata.kernel.ledger_transaction.post_with", &mut __t, __v); __t };
x_141 = a2.f_2.clone();
t_142 = k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0(0u8);
t_143 = __nm_seq(&*{x_141}, &*{t_142});
if (t_143) != 0 {
r_145 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u(v_4.clone(), a2.clone(), x_140);
} else {
let mut t_144: Tstrata_types_Result_bf6b37d9;
t_144 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4cdbf3df();
r_145 = Tstd_Tuple2_4e3a805f { f_0: t_144, f_1: x_140 };
}
x_146 = r_145;
{ let __nm_s = x_146.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut x_148: Arc<String>;
let mut t_149: Big;
let mut t_150: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_151: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_152: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
x_148 = k_strata_kernel_ledger_transaction_transac_cf4ff49c_u(v_4.f_0, a2.clone());
t_149 = Big::S(0i64);
t_150 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k38693182();
t_151 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4df5468c();
t_152 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ka1ae19af();
r_154 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u(x_148, x_78, x_17, a4, a3, a2, a1, a0, t_149, x_146.f_1, t_150, t_151, t_152);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_153: Tstrata_types_DomainError;
v_153 = __f0;
r_154 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_169 = r_154;
}
__nm_Tstd_Option_1f3dced6::C1(__f0) => {
let mut v_155: Tstd_Tuple2_ac3356df;
let mut t_156: Tstrata_types_ErrorKind;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Big;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Tstrata_types_DomainError;
v_155 = __f0;
t_156 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645();
t_157 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k923dc2be();
t_158 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k6bab3885();
t_159 = v_155.f_0.f_0;
t_160 = __nm_cat(t_158, &*{t_159});
t_161 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kfad7b408();
t_162 = __nm_cat(t_160, &*{t_161});
t_163 = __nm_bofs(((v_155.f_1) as i128));
t_164 = __nm_bdec(t_163);
t_165 = __nm_cat(t_162, &*{t_164});
t_166 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kbb0e6c6a();
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_75, t_156, t_157, t_167);
r_169 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_168)) };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
}
r_171 = r_170;
return r_171;
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u(mut a0: Arc<String>, mut a1: Big, mut a2: Arc<String>, mut a3: Tstrata_types_Context, mut a4: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a5: Tstrata_types_LedgerTransaction, mut a6: Arc<Vec<Tstrata_types_DeltaOp>>, mut a7: Tstrata_types_State, mut a8: Big, mut a9: Arc<Vec<Tstrata_types_Check>>, mut a10: Arc<Vec<Tstrata_types_DeltaOp>>, mut a11: Arc<Vec<Tstrata_types_EventBody>>, mut a12: Arc<Vec<Tstrata_types_LedgerPostingResult>>) -> Tstrata_types_Result_cbcfbeac {
'l_tail: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with/loop0");
let mut t_0: u8;
let mut r_48: Tstrata_types_Result_cbcfbeac;
t_0 = __nm_blt(a8.clone(), a1.clone());
if (t_0) != 0 {
let mut x_1: Tstrata_types_LedgerPostingRequest;
let mut t_2: Big;
let mut t_3: u8;
let mut r_5: Tstd_Option_dc91a3d8;
let mut x_6: Tstd_Option_dc91a3d8;
let mut x_7: Tstrata_types_LedgerPostingRequest;
let mut x_8: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_9: Tstd_Option_ac72a09a;
let mut x_10: Tstrata_types_Result_e2eba7b7;
let mut r_21: Tstrata_types_Result_cbcfbeac;
x_1 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a5.clone(), a8.clone());
t_2 = __nm_bofu((((a4.len() as u64)) as u128));
t_3 = __nm_blt(a8.clone(), t_2);
if (t_3) != 0 {
let mut t_4: Big;
t_4 = __nm_bofu((((a4.len() as u64)) as u128));
if (((__nm_blt(a8.clone(), Big::S(0i64))) | (__nm_ble(t_4, a8.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.post_with/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_5 = a4[__nm_ix(((__nm_btos(a8.clone())) as u64))].clone();
} else {
r_5 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k7f6f2a2c();
}
x_6 = r_5;
x_7 = Tstrata_types_LedgerPostingRequest { f_0: x_1.f_0, f_1: x_1.f_1, f_2: x_1.f_2, f_3: x_1.f_3, f_4: x_1.f_4, f_5: x_6, f_6: x_1.f_6 };
x_8 = k_std_array_concat_a6e108f0_u(a6.clone(), a10.clone());
t_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a0.clone())) };
x_10 = k_strata_kernel_ledger_post_in_4e9ada9d_u(a7.clone(), x_8, x_7, t_9, a3.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
let mut v_11: Tstrata_kernel_ledger_Posted;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Arc<Vec<Tstrata_types_Check>>;
let mut t_15: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_16: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_17: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Arc<String>;
let mut tcp_a3: Tstrata_types_Context;
let mut tcp_a4: Arc<Vec<Tstd_Option_dc91a3d8>>;
let mut tcp_a5: Tstrata_types_LedgerTransaction;
let mut tcp_a6: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut tcp_a7: Tstrata_types_State;
let mut tcp_a8: Big;
let mut tcp_a9: Arc<Vec<Tstrata_types_Check>>;
let mut tcp_a10: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut tcp_a11: Arc<Vec<Tstrata_types_EventBody>>;
let mut tcp_a12: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
v_11 = __f0;
t_12 = Big::S(1i64);
t_13 = __nm_badd(a8, t_12);
t_14 = k_std_array_concat_a022c4f7_u(a9, v_11.f_3);
t_15 = k_std_array_concat_a6e108f0_u(a10, v_11.f_0);
t_16 = k_std_array_concat_9aadabf5_u(a11, v_11.f_1);
t_17 = { let mut __t = a12; let __v = v_11.f_2; __nm_push("strata.kernel.ledger_transaction.post_with/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = t_13;
tcp_a9 = t_14;
tcp_a10 = t_15;
tcp_a11 = t_16;
tcp_a12 = t_17;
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
continue 'l_tail;
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
let mut v_18: Tstrata_types_DomainError;
let mut t_19: Arc<Vec<Tstrata_types_Check>>;
let mut t_20: Tstrata_types_DomainError;
v_18 = __f0;
t_19 = k_std_array_concat_a022c4f7_u(a9, v_18.f_2);
t_20 = Tstrata_types_DomainError { f_0: v_18.f_0, f_1: v_18.f_1, f_2: t_19, f_3: v_18.f_3 };
r_21 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_21;
} else {
let mut t_22: Big;
let mut t_23: Big;
let mut t_25: u64;
let mut t_26: u64;
let mut x_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: Big;
let mut t_35: u8;
let mut t_36: u8;
let mut x_37: u8;
let mut r_47: Tstrata_types_Result_cbcfbeac;
t_22 = Big::S(0i64);
t_23 = t_22;
t_25 = 0u64;
t_26 = (a12.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with/loop0");
let mut t_24: Tstrata_types_LedgerPostingResult;
let mut r_29: Big;
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = a12[__nm_ix(t_25)].clone();
if (t_24.f_2) != 0 {
let mut t_28: Big;
t_28 = Big::S(1i64);
r_29 = __nm_badd(t_23, t_28);
} else {
r_29 = t_23;
}
t_23 = r_29;
t_25 = (t_25).wrapping_add(1u64);
}
x_30 = t_23;
t_31 = Big::S(0i64);
t_32 = __nm_beq(x_30.clone(), t_31);
t_33 = ((t_32) ^ (1u8));
t_34 = __nm_bofu((((a12.len() as u64)) as u128));
t_35 = __nm_beq(x_30, t_34);
t_36 = ((t_35) ^ (1u8));
x_37 = ((t_33) & (t_36));
if (x_37) != 0 {
let mut t_38: Tstrata_types_ErrorKind;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Tstrata_types_DomainError;
t_38 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e7989d8();
t_39 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6ade4874();
t_40 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e9904e7();
t_41 = __nm_cat(t_40, &*{a2});
t_42 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_kd3c9f68e();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a9, t_38, t_39, t_43);
r_47 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_44)) };
} else {
let mut t_45: Tstrata_types_Output;
let mut t_46: Tstrata_kernel_ledger_Decided;
t_45 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C9(a12)) };
t_46 = Tstrata_kernel_ledger_Decided { f_0: a10, f_1: a11, f_2: a9, f_3: t_45 };
r_47 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_46)) };
}
r_48 = r_47;
}
return r_48;
}
}

fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6ade4874__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:idempotency-mismatch"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6ade4874() -> Arc<String> { __nm_konst(15223515817478760237u64, "k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6ade4874", k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6ade4874__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e7989d8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e7989d8() -> Tstrata_types_ErrorKind { __nm_konst(6917991571237821174u64, "k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e7989d8", k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e7989d8__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e9904e7__nm_init() -> Arc<String> {
return Arc::new(String::from("the key "));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e9904e7() -> Arc<String> { __nm_konst(2791297395115476815u64, "k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e9904e7", k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e9904e7__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k7f6f2a2c__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k7f6f2a2c() -> Tstd_Option_dc91a3d8 { __nm_konst(13567772399598886780u64, "k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k7f6f2a2c", k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k7f6f2a2c__nm_init) }

fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_kd3c9f68e__nm_init() -> Arc<String> {
return Arc::new(String::from(" was recorded for some entries of another transaction"));
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u_kd3c9f68e() -> Arc<String> { __nm_konst(13223740026433537150u64, "k_strata_kernel_ledger_transaction_post_wi_722a3995_u_kd3c9f68e", k_strata_kernel_ledger_transaction_post_wi_722a3995_u_kd3c9f68e__nm_init) }

pub fn k_strata_kernel_ledger_transaction_refuse__b25948e7_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
return k_strata_kernel_ledger_refused_831dfb7b_u(a0, a1, a2, a3);
}

pub fn k_strata_kernel_ledger_transaction_transac_cf4ff49c_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerTransaction) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_4: Arc<dyn Fn(Tstrata_types_LedgerLeg) -> Tstrata_types_Json>;
let mut t_5: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerLeg>>) -> Tstrata_types_Json>;
let mut t_6: Arc<String>;
let mut t_7: Tstd_Tuple5_ded3a8a7;
let mut t_8: Tstrata_types_Json;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantId_1c4d85bb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>) };
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Tstrata_types_LedgerLeg| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerLeg_ef2c6e83(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLeg) -> Tstrata_types_Json>) };
t_5 = k_strata_kernel_json_array_47fd6ce6(t_4);
t_6 = k_strata_kernel_ledger_transaction_transac_cf4ff49c_u_k4b912ef3();
t_7 = Tstd_Tuple5_ded3a8a7 { f_0: t_6, f_1: a0, f_2: a1.f_1, f_3: a1.f_2, f_4: a1.f_4 };
t_8 = k_strata_kernel_json_tuple5_67a168d8_u(t_0, t_1, t_2, t_3, t_5, t_7);
return k_strata_kernel_canon_hash_of_d98d0076(t_8);
}

fn k_strata_kernel_ledger_transaction_transac_cf4ff49c_u_k4b912ef3__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-ledger-transaction"));
}

pub fn k_strata_kernel_ledger_transaction_transac_cf4ff49c_u_k4b912ef3() -> Arc<String> { __nm_konst(8036934820160976332u64, "k_strata_kernel_ledger_transaction_transac_cf4ff49c_u_k4b912ef3", k_strata_kernel_ledger_transaction_transac_cf4ff49c_u_k4b912ef3__nm_init) }

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerTransaction, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_163: Tstd_Tuple2_4e3a805f;
t_0 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_1 = Big::S(2i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_163 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o0(a1, a2, a0);
} else {
let mut t_155: Tstrata_types_ErrorKind;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Big;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Tstrata_types_DomainError;
let mut t_162: Tstrata_types_Result_bf6b37d9;
t_155 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_156 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_157 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf0fa0b9c();
t_158 = __nm_bofu(((({a1.f_4}.len() as u64)) as u128));
t_159 = __nm_bdec(t_158);
t_160 = __nm_cat(t_157, &*{t_159});
t_161 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_155, t_156, t_160);
t_162 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_161)) };
r_163 = Tstd_Tuple2_4e3a805f { f_0: t_162, f_1: a2 };
}
return r_163;
}

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:transfer"));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6() -> Arc<String> { __nm_konst(16279386970319988838u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(10653461471996224741u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656__nm_init() -> Arc<String> {
return Arc::new(String::from(" between two principals within the declared limits"));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656() -> Arc<String> { __nm_konst(10926654681615936459u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318__nm_init() -> Arc<String> {
return Arc::new(String::from("a transfer of "));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318() -> Arc<String> { __nm_konst(13863444650028604440u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:transfer-not-permitted"));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445() -> Arc<String> { __nm_konst(15422821760761607948u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k7ccab8e9__nm_init() -> Arc<String> {
return Arc::new(String::from("a transfer debits its sender and credits its recipient"));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k7ccab8e9() -> Arc<String> { __nm_konst(14522316647746758720u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k7ccab8e9", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k7ccab8e9__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k83d72c09__nm_init() -> Arc<String> {
return Arc::new(String::from(" is above the maximum of "));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k83d72c09() -> Arc<String> { __nm_konst(14821776251071642092u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k83d72c09", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k83d72c09__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kc7d8aecc__nm_init() -> Arc<String> {
return Arc::new(String::from("the recipient of a transfer is an active principal of the tenant"));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kc7d8aecc() -> Arc<String> { __nm_konst(12243558809577795494u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kc7d8aecc", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kc7d8aecc__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5__nm_init() -> Tstd_Option_960e8fd3 {
return Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5() -> Tstd_Option_960e8fd3 { __nm_konst(16095597720450238256u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b__nm_init() -> Tstd_Option_eb0c804e {
return Tstd_Option_eb0c804e { v: Arc::new(__nm_Tstd_Option_eb0c804e::C0) };
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b() -> Tstd_Option_eb0c804e { __nm_konst(10576783435118258196u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf0fa0b9c__nm_init() -> Arc<String> {
return Arc::new(String::from("a transfer is two entries, a debit and a credit, not "));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf0fa0b9c() -> Arc<String> { __nm_konst(6131721177073613187u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf0fa0b9c", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf0fa0b9c__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf7031875__nm_init() -> Arc<String> {
return Arc::new(String::from(" is below the minimum of "));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf7031875() -> Arc<String> { __nm_konst(1924807921739746082u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf7031875", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf7031875__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf83b8423__nm_init() -> Arc<String> {
return Arc::new(String::from("the recipient of a transfer is not its sender"));
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf83b8423() -> Arc<String> { __nm_konst(2488431711761054278u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf83b8423", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf83b8423__nm_init) }

fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4() -> Tstrata_types_ErrorKind { __nm_konst(14200446407166310205u64, "k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4", k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4__nm_init) }

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o0(mut a1: Tstrata_types_LedgerTransaction, mut a2: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_types_TenantState) -> Tstd_Tuple2_4e3a805f {
let mut t_3: Big;
let mut t_4: Big;
let mut x_5: Tstrata_types_LedgerLeg;
let mut t_6: Big;
let mut t_7: Big;
let mut x_8: Tstrata_types_LedgerLeg;
let mut x_9: i64;
let mut x_10: u8;
let mut r_11: Tstrata_types_LedgerLeg;
let mut x_12: Tstrata_types_LedgerLeg;
let mut r_13: Tstrata_types_LedgerLeg;
let mut x_14: Tstrata_types_LedgerLeg;
let mut x_15: i64;
let mut x_16: i64;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut r_154: Tstd_Tuple2_4e3a805f;
let mut r_163: Tstd_Tuple2_4e3a805f;
t_3 = Big::S(0i64);
t_4 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.transfer_check", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_5 = a1.f_4[__nm_ix(((__nm_btos(t_3)) as u64))].clone();
t_6 = Big::S(1i64);
t_7 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_7, t_6.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.transfer_check", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_8 = {a1.f_4}[__nm_ix(((__nm_btos(t_6)) as u64))].clone();
x_9 = x_5.f_2.f_0.clone();
x_10 = (((x_9) < ((0u64 as i64))) as u8);
if (x_10) != 0 {
r_11 = x_5.clone();
} else {
r_11 = x_8.clone();
}
x_12 = r_11;
if (x_10) != 0 {
r_13 = x_8;
} else {
r_13 = x_5;
}
x_14 = r_13;
x_15 = x_12.f_2.f_0.clone();
x_16 = x_14.f_2.f_0.clone();
t_17 = ((((0u64 as i64)) <= (x_15)) as u8);
t_18 = (((x_16) <= ((0u64 as i64))) as u8);
t_19 = ((t_17) | (t_18));
if (t_19) != 0 {
let mut t_20: Tstrata_types_ErrorKind;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_DomainError;
let mut t_24: Tstrata_types_Result_bf6b37d9;
t_20 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_21 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_22 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k7ccab8e9();
t_23 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_20, t_21, t_22);
t_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_23)) };
r_154 = Tstd_Tuple2_4e3a805f { f_0: t_24, f_1: a2 };
} else {
r_154 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o1(x_12, x_14, a2, a0, x_16);
}
r_163 = r_154;
return r_163;
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o1(mut x_12: Tstrata_types_LedgerLeg, mut x_14: Tstrata_types_LedgerLeg, mut a2: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_types_TenantState, mut x_16: i64) -> Tstd_Tuple2_4e3a805f {
let mut t_25: u8;
let mut t_26: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>>;
let mut t_27: u8;
let mut t_28: u8;
let mut r_153: Tstd_Tuple2_4e3a805f;
let mut r_154: Tstd_Tuple2_4e3a805f;
t_25 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(x_12.f_0, x_14.f_0.clone());
t_26 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8> { k_strata_types_LedgerScope_eq_0e7e183a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>>) };
t_27 = k_std_Option_eq_bca0de28_u(t_26, x_12.f_3, x_14.f_3.clone());
t_28 = ((t_25) & (t_27));
if (t_28) != 0 {
let mut t_29: Tstrata_types_ErrorKind;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Tstrata_types_DomainError;
let mut t_33: Tstrata_types_Result_bf6b37d9;
t_29 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_30 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_31 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf83b8423();
t_32 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_29, t_30, t_31);
t_33 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_32)) };
r_153 = Tstd_Tuple2_4e3a805f { f_0: t_33, f_1: a2 };
} else {
r_153 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o2(x_14, a0, x_16, a2);
}
r_154 = r_153;
return r_154;
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o2(mut x_14: Tstrata_types_LedgerLeg, mut a0: Tstrata_types_TenantState, mut x_16: i64, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut r_37: u8;
let mut r_152: Tstd_Tuple2_4e3a805f;
let mut r_153: Tstd_Tuple2_4e3a805f;
{ let __nm_s = x_14.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_34: Tstrata_types_PrincipalId;
let mut t_35: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
v_34 = __f0.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_37 = k_std_map_has_364f4ccb_u(t_35, a0.f_6.clone(), v_34);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_37 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
r_152 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o3(a0, x_14, x_16, a2);
} else {
let mut t_147: Tstrata_types_ErrorKind;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Tstrata_types_DomainError;
let mut t_151: Tstrata_types_Result_bf6b37d9;
t_147 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_148 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_149 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kc7d8aecc();
t_150 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_147, t_148, t_149);
t_151 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_150)) };
r_152 = Tstd_Tuple2_4e3a805f { f_0: t_151, f_1: a2 };
}
r_153 = r_152;
return r_153;
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o3(mut a0: Tstrata_types_TenantState, mut x_14: Tstrata_types_LedgerLeg, mut x_16: i64, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_38: Tstd_Option_65b8b3a0;
let mut r_44: Tstd_Option_eb0c804e;
let mut x_45: Tstd_Option_eb0c804e;
let mut r_49: Tstd_Option_960e8fd3;
let mut x_50: Tstd_Option_960e8fd3;
let mut r_54: Tstd_Option_960e8fd3;
let mut x_55: Tstd_Option_960e8fd3;
let mut r_146: Tstd_Tuple2_4e3a805f;
let mut r_152: Tstd_Tuple2_4e3a805f;
t_38 = a0.f_5.f_15;
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_44 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b();
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_39: Tstrata_types_LedgerDeclarations;
let mut t_40: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_41: Tstd_Option_b2aeaf5b;
let mut r_43: Tstd_Option_eb0c804e;
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_41 = k_std_map_get_45faa19e_u(t_40, v_39.f_0, x_14.f_1);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2aeaf5b::C0 => {
r_43 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b();
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
let mut v_42: Tstrata_types_LedgerUnitDecl;
v_42 = __f0;
r_43 = v_42.f_3;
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
x_45 = r_44;
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb0c804e::C0 => {
r_49 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5();
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
let mut v_46: Tstrata_types_LedgerTransferLimits;
let mut r_48: Tstd_Option_960e8fd3;
v_46 = __f0.clone();
{ let __nm_s = v_46.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_48 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
let mut v_47: Tstrata_types_LedgerAmount;
v_47 = __f0;
r_48 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_47.f_0)) };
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
x_50 = r_49;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb0c804e::C0 => {
r_54 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5();
}
__nm_Tstd_Option_eb0c804e::C1(__f0) => {
let mut v_51: Tstrata_types_LedgerTransferLimits;
let mut r_53: Tstd_Option_960e8fd3;
v_51 = __f0;
{ let __nm_s = v_51.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_53 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
let mut v_52: Tstrata_types_LedgerAmount;
v_52 = __f0;
r_53 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_52.f_0)) };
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
x_55 = r_54;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_146 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o4(x_55, x_16, a2);
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_93: i64;
v_93 = __f0;
r_146 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o5(x_16, v_93, a2, x_55);
}
_ => {
__nm_trap();
}
}
}
r_152 = r_146;
return r_152;
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o4(mut x_55: Tstd_Option_960e8fd3, mut x_16: i64, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut r_92: Tstd_Tuple2_4e3a805f;
let mut r_146: Tstd_Tuple2_4e3a805f;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
let mut t_56: Tstrata_types_Result_bf6b37d9;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Big;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Tstrata_types_Check;
let mut t_65: Arc<Vec<Tstrata_types_Check>>;
t_56 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d();
t_57 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6();
t_58 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318();
t_59 = __nm_bofs(((x_16) as i128));
t_60 = __nm_bdec(t_59);
t_61 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_58, &*{t_62});
t_64 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_57, t_63);
t_65 = { let mut __t = a2; let __v = t_64; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_92 = Tstd_Tuple2_4e3a805f { f_0: t_56, f_1: t_65 };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_66: i64;
let mut t_67: u8;
let mut r_91: Tstd_Tuple2_4e3a805f;
v_66 = __f0;
t_67 = (((v_66) < (x_16)) as u8);
if (t_67) != 0 {
let mut t_68: Tstrata_types_ErrorKind;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Big;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Big;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_DomainError;
let mut t_80: Tstrata_types_Result_bf6b37d9;
t_68 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_69 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_70 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318();
t_71 = __nm_bofs(((x_16) as i128));
t_72 = __nm_bdec(t_71);
t_73 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k83d72c09();
t_74 = __nm_bofs(((v_66) as i128));
t_75 = __nm_bdec(t_74);
t_76 = __nm_cat(t_73, &*{t_75});
t_77 = __nm_cat(t_72, &*{t_76});
t_78 = __nm_cat(t_70, &*{t_77});
t_79 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_68, t_69, t_78);
t_80 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_79)) };
r_91 = Tstd_Tuple2_4e3a805f { f_0: t_80, f_1: a2 };
} else {
let mut t_81: Tstrata_types_Result_bf6b37d9;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Big;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Tstrata_types_Check;
let mut t_90: Arc<Vec<Tstrata_types_Check>>;
t_81 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d();
t_82 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6();
t_83 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318();
t_84 = __nm_bofs(((x_16) as i128));
t_85 = __nm_bdec(t_84);
t_86 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_83, &*{t_87});
t_89 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_82, t_88);
t_90 = { let mut __t = a2; let __v = t_89; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_91 = Tstd_Tuple2_4e3a805f { f_0: t_81, f_1: t_90 };
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
r_146 = r_92;
return r_146;
}

pub fn k_strata_kernel_ledger_transaction_transfe_95b95de9_u_o5(mut x_16: i64, mut v_93: i64, mut a2: Arc<Vec<Tstrata_types_Check>>, mut x_55: Tstd_Option_960e8fd3) -> Tstd_Tuple2_4e3a805f {
let mut t_94: u8;
let mut r_145: Tstd_Tuple2_4e3a805f;
let mut r_146: Tstd_Tuple2_4e3a805f;
t_94 = (((x_16) < (v_93)) as u8);
if (t_94) != 0 {
let mut t_95: Tstrata_types_ErrorKind;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Big;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Big;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Tstrata_types_DomainError;
let mut t_107: Tstrata_types_Result_bf6b37d9;
t_95 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_96 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_97 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318();
t_98 = __nm_bofs(((x_16) as i128));
t_99 = __nm_bdec(t_98);
t_100 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf7031875();
t_101 = __nm_bofs(((v_93) as i128));
t_102 = __nm_bdec(t_101);
t_103 = __nm_cat(t_100, &*{t_102});
t_104 = __nm_cat(t_99, &*{t_103});
t_105 = __nm_cat(t_97, &*{t_104});
t_106 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_95, t_96, t_105);
t_107 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_106)) };
r_145 = Tstd_Tuple2_4e3a805f { f_0: t_107, f_1: a2 };
} else {
let mut r_144: Tstd_Tuple2_4e3a805f;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
let mut t_108: Tstrata_types_Result_bf6b37d9;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Big;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Tstrata_types_Check;
let mut t_117: Arc<Vec<Tstrata_types_Check>>;
t_108 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d();
t_109 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6();
t_110 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318();
t_111 = __nm_bofs(((x_16) as i128));
t_112 = __nm_bdec(t_111);
t_113 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = __nm_cat(t_110, &*{t_114});
t_116 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_109, t_115);
t_117 = { let mut __t = a2; let __v = t_116; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_144 = Tstd_Tuple2_4e3a805f { f_0: t_108, f_1: t_117 };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_118: i64;
let mut t_119: u8;
let mut r_143: Tstd_Tuple2_4e3a805f;
v_118 = __f0;
t_119 = (((v_118) < (x_16)) as u8);
if (t_119) != 0 {
let mut t_120: Tstrata_types_ErrorKind;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Big;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Big;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Tstrata_types_DomainError;
let mut t_132: Tstrata_types_Result_bf6b37d9;
t_120 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_121 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_122 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318();
t_123 = __nm_bofs(((x_16) as i128));
t_124 = __nm_bdec(t_123);
t_125 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k83d72c09();
t_126 = __nm_bofs(((v_118) as i128));
t_127 = __nm_bdec(t_126);
t_128 = __nm_cat(t_125, &*{t_127});
t_129 = __nm_cat(t_124, &*{t_128});
t_130 = __nm_cat(t_122, &*{t_129});
t_131 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_120, t_121, t_130);
t_132 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_131)) };
r_143 = Tstd_Tuple2_4e3a805f { f_0: t_132, f_1: a2 };
} else {
let mut t_133: Tstrata_types_Result_bf6b37d9;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Big;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Tstrata_types_Check;
let mut t_142: Arc<Vec<Tstrata_types_Check>>;
t_133 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k16116e6d();
t_134 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k042d89f6();
t_135 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k48cd0318();
t_136 = __nm_bofs(((x_16) as i128));
t_137 = __nm_bdec(t_136);
t_138 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k1eda8656();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = __nm_cat(t_135, &*{t_139});
t_141 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_134, t_140);
t_142 = { let mut __t = a2; let __v = t_141; __nm_push("strata.kernel.ledger_transaction.transfer_check", &mut __t, __v); __t };
r_143 = Tstd_Tuple2_4e3a805f { f_0: t_133, f_1: t_142 };
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
}
r_146 = r_145;
return r_146;
}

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

pub fn k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_POSTINGS_8a61abba(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(mut a0: u8) -> Big {
return Big::S(100000i64);
}

pub fn k_strata_kernel_operations_MAX_KEY_BYTES_393c18f3(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_operations_Run_absorb_e6ffd4ab_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_kernel_ledger_Posted) -> Tstrata_kernel_operations_Run {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
let mut t_3: Tstrata_types_LedgerEntry;
let mut t_4: Arc<Vec<Tstrata_types_LedgerEntry>>;
t_0 = k_std_array_concat_a6e108f0_u(a0.f_10, a1.f_0);
t_1 = k_std_array_concat_9aadabf5_u(a0.f_11, a1.f_1);
t_2 = k_std_array_concat_a022c4f7_u(a0.f_12, a1.f_3);
t_3 = a1.f_2.f_0;
t_4 = { let mut __t = a0.f_16; let __v = t_3; __nm_push("strata.kernel.operations.Run.absorb", &mut __t, __v); __t };
return Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_0, f_11: t_1, f_12: t_2, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: t_4 };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_43abfc77) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstd_Tuple2_5c75fa23;
let mut r_233: Tstd_Tuple2_5c75fa23;
t_0 = k_strata_kernel_operations_Run_create_f82b0a67_u_k653b07da();
t_1 = k_strata_kernel_operations_Run_power_90ef96ec_u(a0, t_0, a2.clone());
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_233 = k_strata_kernel_operations_Run_create_f82b0a67_u_o0(t_1, a2, a1, a3);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_231: Tstrata_types_DomainError;
let mut t_232: Tstrata_types_Result_bf6b37d9;
v_231 = __f0.clone();
t_232 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_231)) };
r_233 = Tstd_Tuple2_5c75fa23 { f_0: t_232, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_233;
}

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k07a5f712__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k07a5f712() -> Arc<String> { __nm_konst(18178593820928532681u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k07a5f712", k_strata_kernel_operations_Run_create_f82b0a67_u_k07a5f712__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k30b370c1__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k30b370c1() -> Tstrata_types_ErrorKind { __nm_konst(9080014864007877817u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k30b370c1", k_strata_kernel_operations_Run_create_f82b0a67_u_k30b370c1__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k4a111093__nm_init() -> Arc<String> {
return Arc::new(String::from("starts in "));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k4a111093() -> Arc<String> { __nm_konst(5484041056585417108u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k4a111093", k_strata_kernel_operations_Run_create_f82b0a67_u_k4a111093__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k5252907d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k5252907d() -> Tstrata_types_ErrorKind { __nm_konst(10902931961251545323u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k5252907d", k_strata_kernel_operations_Run_create_f82b0a67_u_k5252907d__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k5c72e3a3__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k5c72e3a3() -> Arc<String> { __nm_konst(5819596777961685587u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k5c72e3a3", k_strata_kernel_operations_Run_create_f82b0a67_u_k5c72e3a3__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k653b07da__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k653b07da() -> Tstrata_types_Action { __nm_konst(12001801432988202082u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k653b07da", k_strata_kernel_operations_Run_create_f82b0a67_u_k653b07da__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k676b7296__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k676b7296() -> Arc<String> { __nm_konst(7073665677066767168u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k676b7296", k_strata_kernel_operations_Run_create_f82b0a67_u_k676b7296__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k9230d04a__nm_init() -> Arc<String> {
return Arc::new(String::from("default of "));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k9230d04a() -> Arc<String> { __nm_konst(9660676811577884752u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k9230d04a", k_strata_kernel_operations_Run_create_f82b0a67_u_k9230d04a__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k99c3940d__nm_init() -> Tstrata_types_Result_9baf6166 {
let mut t_0: Tstd_Map_53439446;
t_0 = k_std_map_empty_4af37d18();
return Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_0)) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k99c3940d() -> Tstrata_types_Result_9baf6166 { __nm_konst(13711363633893873735u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k99c3940d", k_strata_kernel_operations_Run_create_f82b0a67_u_k99c3940d__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_k9f9edc99__nm_init() -> Tstrata_types_Result_cb5d04d7 {
let mut t_0: Arc<Vec<Tstd_Tuple3_21e7ee0e>>;
t_0 = Arc::new(Vec::<Tstd_Tuple3_21e7ee0e>::new());
return Tstrata_types_Result_cb5d04d7 { v: Arc::new(__nm_Tstrata_types_Result_cb5d04d7::C0(t_0)) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_k9f9edc99() -> Tstrata_types_Result_cb5d04d7 { __nm_konst(14300840900892231462u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_k9f9edc99", k_strata_kernel_operations_Run_create_f82b0a67_u_k9f9edc99__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35() -> Tstd_Option_f8e46209 { __nm_konst(4943273633279578713u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35", k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_kb76dd021__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_kb76dd021() -> Tstrata_types_ErrorKind { __nm_konst(7270091537388354192u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_kb76dd021", k_strata_kernel_operations_Run_create_f82b0a67_u_kb76dd021__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_kc529488b__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow:"));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_kc529488b() -> Arc<String> { __nm_konst(7516964961221321259u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_kc529488b", k_strata_kernel_operations_Run_create_f82b0a67_u_kc529488b__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_kd8811d8e__nm_init() -> Arc<String> {
return Arc::new(String::from(":initial"));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_kd8811d8e() -> Arc<String> { __nm_konst(12358054014690691963u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_kd8811d8e", k_strata_kernel_operations_Run_create_f82b0a67_u_kd8811d8e__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_ke872b1ba__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_ke872b1ba() -> Arc<String> { __nm_konst(4520410445233934100u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_ke872b1ba", k_strata_kernel_operations_Run_create_f82b0a67_u_ke872b1ba__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_keb22e0a8__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_keb22e0a8() -> Arc<String> { __nm_konst(10149623208860871237u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_keb22e0a8", k_strata_kernel_operations_Run_create_f82b0a67_u_keb22e0a8__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_kee116fd1__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_kee116fd1() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(13835111288046159840u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_kee116fd1", k_strata_kernel_operations_Run_create_f82b0a67_u_kee116fd1__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_kf48d3cd3__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an initial state of "));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_kf48d3cd3() -> Arc<String> { __nm_konst(12365982168341371202u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_kf48d3cd3", k_strata_kernel_operations_Run_create_f82b0a67_u_kf48d3cd3__nm_init) }

fn k_strata_kernel_operations_Run_create_f82b0a67_u_kf9380edf__nm_init() -> Arc<String> {
return Arc::new(String::from("default:"));
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_kf9380edf() -> Arc<String> { __nm_konst(10154007130452803367u64, "k_strata_kernel_operations_Run_create_f82b0a67_u_kf9380edf", k_strata_kernel_operations_Run_create_f82b0a67_u_kf9380edf__nm_init) }

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o0(mut t_1: Tstd_Tuple2_5c75fa23, mut a2: Tstrata_types_ObjectTypeId, mut a1: Arc<String>, mut a3: Tstd_Map_43abfc77) -> Tstd_Tuple2_5c75fa23 {
let mut t_3: Tstrata_types_TenantState;
let mut x_4: Tstrata_types_TenantSchema;
let mut x_5: Tstd_Map_8000f1a8;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: Tstd_Option_c840c1c2;
let mut r_230: Tstd_Tuple2_5c75fa23;
let mut r_233: Tstd_Tuple2_5c75fa23;
t_3 = t_1.f_1.f_8.clone();
x_4 = t_3.f_5;
x_5 = x_4.f_1.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_72d7be2b_u(t_6, x_5, a2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_230 = k_strata_kernel_operations_Run_create_f82b0a67_u_o1(t_1, a1, a2);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_19: Tstrata_types_ObjectTypeDef;
v_19 = __f0;
r_230 = k_strata_kernel_operations_Run_create_f82b0a67_u_o2(a3, a1, t_1, v_19, a2, x_4);
}
_ => {
__nm_trap();
}
}
}
r_233 = r_230;
return r_233;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o1(mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_5c75fa23 {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_TenantOperationId;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_DomainError;
let mut t_18: Tstrata_types_Result_bf6b37d9;
let mut r_230: Tstd_Tuple2_5c75fa23;
t_8 = k_strata_kernel_operations_Run_create_f82b0a67_u_k5252907d();
t_9 = k_strata_kernel_operations_Run_create_f82b0a67_u_ke872b1ba();
t_10 = t_1.f_1.f_2.clone();
t_11 = __nm_cat(t_9, &*{t_10.f_0});
t_12 = k_strata_kernel_operations_Run_create_f82b0a67_u_k07a5f712();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{a1});
t_15 = k_strata_kernel_operations_Run_create_f82b0a67_u_k676b7296();
t_16 = __nm_cat(t_15, &*{a2.f_0});
t_17 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_1.f_1.clone(), t_8, t_14, t_16);
t_18 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_17)) };
r_230 = Tstd_Tuple2_5c75fa23 { f_0: t_18, f_1: t_1.f_1 };
return r_230;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o2(mut a3: Tstd_Map_43abfc77, mut a1: Arc<String>, mut t_1: Tstd_Tuple2_5c75fa23, mut v_19: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_ObjectTypeId, mut x_4: Tstrata_types_TenantSchema) -> Tstd_Tuple2_5c75fa23 {
let mut t_20: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_21: Tstrata_types_Result_9baf6166;
let mut t_22: Tstrata_types_Result_9baf6166;
let mut t_24: u64;
let mut t_25: u64;
let mut r_229: Tstd_Tuple2_5c75fa23;
let mut r_230: Tstd_Tuple2_5c75fa23;
t_20 = k_std_map_entries_72a575c4(a3.clone());
t_21 = k_strata_kernel_operations_Run_create_f82b0a67_u_k99c3940d();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.operations.Run.create");
let mut t_23: Tstd_Tuple2_a2ca5eaf;
let mut r_42: Tstrata_types_Result_9baf6166;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_27: Tstd_Map_53439446;
v_27 = __f0.clone();
r_42 = k_strata_kernel_operations_Run_create_f82b0a67_u_o3(a1.clone(), t_23, t_1.clone(), v_27);
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
r_42 = t_22;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_42;
t_24 = (t_24).wrapping_add(1u64);
}
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_43: Tstd_Map_53439446;
v_43 = __f0;
r_229 = k_strata_kernel_operations_Run_create_f82b0a67_u_o4(v_19, t_1, a3, a2, v_43, x_4, a1);
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
let mut v_227: Tstrata_types_DomainError;
let mut t_228: Tstrata_types_Result_bf6b37d9;
v_227 = __f0;
t_228 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_227)) };
r_229 = Tstd_Tuple2_5c75fa23 { f_0: t_228, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_229;
return r_230;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o3(mut a1: Arc<String>, mut t_23: Tstd_Tuple2_a2ca5eaf, mut t_1: Tstd_Tuple2_5c75fa23, mut v_27: Tstd_Map_53439446) -> Tstrata_types_Result_9baf6166 {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Tstrata_types_Result_bfc7cff4;
let mut r_40: Tstrata_types_Result_9baf6166;
let mut r_42: Tstrata_types_Result_9baf6166;
t_28 = k_strata_kernel_operations_Run_create_f82b0a67_u_keb22e0a8();
t_29 = __nm_cat(a1, &*{t_28});
t_30 = t_23.f_0.f_0.clone();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(t_1.f_1, t_31, t_23.f_1);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_33: Tstrata_types_Value;
let mut t_34: u8;
let mut t_35: u8;
let mut r_38: Tstrata_types_Result_9baf6166;
v_33 = __f0;
t_34 = k_strata_kernel_types_Value_is_null_1f043704(v_33.clone());
t_35 = ((t_34) ^ (1u8));
if (t_35) != 0 {
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_37: Tstd_Map_53439446;
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_37 = k_std_map_insert_a112722b_u(t_36, v_27, t_23.f_0, v_33);
r_38 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_37)) };
} else {
r_38 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_27)) };
}
r_40 = r_38;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_39: Tstrata_types_DomainError;
v_39 = __f0;
r_40 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_39)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_40;
return r_42;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o4(mut v_19: Tstrata_types_ObjectTypeDef, mut t_1: Tstd_Tuple2_5c75fa23, mut a3: Tstd_Map_43abfc77, mut a2: Tstrata_types_ObjectTypeId, mut v_43: Tstd_Map_53439446, mut x_4: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut x_44: Tstd_Map_32c06dab;
let mut t_45: Tstd_Option_f8e46209;
let mut t_46: Tstd_Option_f8e46209;
let mut t_47: Tstd_Option_f8e46209;
let mut t_48: Tstd_Map_7ba94ddd;
let mut t_49: Tstrata_types_Context;
let mut t_50: Tstrata_types_Context;
let mut t_51: Tstd_Set_a4e5261e;
let mut t_52: Tstrata_kernel_rules_Lookup;
let mut t_53: Tstd_Option_af2ab5ca;
let mut x_54: Tstrata_kernel_expr_Env;
let mut t_55: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_56: Tstrata_types_Result_cb5d04d7;
let mut t_57: Tstrata_types_Result_cb5d04d7;
let mut t_59: u64;
let mut t_60: u64;
let mut r_226: Tstd_Tuple2_5c75fa23;
let mut r_229: Tstd_Tuple2_5c75fa23;
x_44 = v_19.f_2.clone();
t_45 = k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35();
t_46 = k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35();
t_47 = k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35();
t_48 = k_std_map_empty_a5915e25();
t_49 = t_1.f_1.f_0.clone();
t_50 = t_1.f_1.f_0.clone();
t_51 = t_1.f_1.f_5.clone();
t_52 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_1.f_1.clone());
t_53 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_52)) };
x_54 = Tstrata_kernel_expr_Env { f_0: t_45, f_1: t_46, f_2: t_47, f_3: t_48, f_4: t_49.f_3, f_5: t_50.f_1, f_6: t_51, f_7: t_53 };
t_55 = k_std_map_values_e3472a93(x_44);
t_56 = k_strata_kernel_operations_Run_create_f82b0a67_u_k9f9edc99();
t_57 = t_56;
t_59 = 0u64;
t_60 = (t_55.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.operations.Run.create");
let mut t_58: Tstrata_types_FieldDef;
let mut x_62: Tstrata_types_FieldId;
let mut r_92: Tstrata_types_Result_cb5d04d7;
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = t_55[__nm_ix(t_59)].clone();
x_62 = t_58.f_0.clone();
{ let __nm_s = t_57.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_cb5d04d7::C0(__f0) => {
let mut v_63: Arc<Vec<Tstd_Tuple3_21e7ee0e>>;
v_63 = __f0.clone();
r_92 = k_strata_kernel_operations_Run_create_f82b0a67_u_o5(a3.clone(), x_62, t_57, t_58, x_54.clone(), v_63, a2.clone(), t_1.clone());
}
__nm_Tstrata_types_Result_cb5d04d7::C1(__f0) => {
r_92 = t_57;
}
_ => {
__nm_trap();
}
}
}
t_57 = r_92;
t_59 = (t_59).wrapping_add(1u64);
}
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb5d04d7::C0(__f0) => {
let mut v_93: Arc<Vec<Tstd_Tuple3_21e7ee0e>>;
v_93 = __f0;
r_226 = k_strata_kernel_operations_Run_create_f82b0a67_u_o6(t_1, v_43, v_93, a2, v_19, x_4, a1);
}
__nm_Tstrata_types_Result_cb5d04d7::C1(__f0) => {
let mut v_224: Tstrata_types_DomainError;
let mut t_225: Tstrata_types_Result_bf6b37d9;
v_224 = __f0;
t_225 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_224)) };
r_226 = Tstd_Tuple2_5c75fa23 { f_0: t_225, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_229 = r_226;
return r_229;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o5(mut a3: Tstd_Map_43abfc77, mut x_62: Tstrata_types_FieldId, mut t_57: Tstrata_types_Result_cb5d04d7, mut t_58: Tstrata_types_FieldDef, mut x_54: Tstrata_kernel_expr_Env, mut v_63: Arc<Vec<Tstd_Tuple3_21e7ee0e>>, mut a2: Tstrata_types_ObjectTypeId, mut t_1: Tstd_Tuple2_5c75fa23) -> Tstrata_types_Result_cb5d04d7 {
let mut t_64: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_65: u8;
let mut r_90: Tstrata_types_Result_cb5d04d7;
let mut r_92: Tstrata_types_Result_cb5d04d7;
t_64 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_65 = k_std_map_has_6146c0c7_u(t_64, a3, x_62.clone());
if (t_65) != 0 {
r_90 = t_57;
} else {
let mut r_89: Tstrata_types_Result_cb5d04d7;
{ let __nm_s = t_58.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_89 = t_57;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_66: Tstrata_types_Expr;
let mut t_67: Tstrata_types_Result_862bda5f;
let mut r_88: Tstrata_types_Result_cb5d04d7;
v_66 = __f0;
t_67 = k_strata_kernel_expr_eval_1a19cd7b_u(v_66.clone(), x_54);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_68: Tstrata_types_Value;
let mut t_69: u8;
let mut r_73: Tstrata_types_Result_cb5d04d7;
v_68 = __f0;
t_69 = k_strata_kernel_types_Value_is_null_1f043704(v_68.clone());
if (t_69) != 0 {
r_73 = t_57;
} else {
let mut t_70: Arc<String>;
let mut t_71: Tstd_Tuple3_21e7ee0e;
let mut t_72: Arc<Vec<Tstd_Tuple3_21e7ee0e>>;
t_70 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_66);
t_71 = Tstd_Tuple3_21e7ee0e { f_0: x_62, f_1: v_68, f_2: t_70 };
t_72 = { let mut __t = v_63; let __v = t_71; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
r_73 = Tstrata_types_Result_cb5d04d7 { v: Arc::new(__nm_Tstrata_types_Result_cb5d04d7::C0(t_72)) };
}
r_88 = r_73;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_74: Tstrata_types_EvalError;
let mut t_75: Tstrata_types_ErrorKind;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_DomainError;
v_74 = __f0;
t_75 = k_strata_kernel_operations_Run_create_f82b0a67_u_k30b370c1();
t_76 = k_strata_kernel_operations_Run_create_f82b0a67_u_kf9380edf();
t_77 = __nm_cat(t_76, &*{a2.f_0});
t_78 = k_strata_kernel_operations_Run_create_f82b0a67_u_keb22e0a8();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = __nm_cat(t_79, &*{x_62.f_0.clone()});
t_81 = k_strata_kernel_operations_Run_create_f82b0a67_u_k9230d04a();
t_82 = __nm_cat(t_81, &*{x_62.f_0});
t_83 = k_strata_kernel_operations_Run_create_f82b0a67_u_k5c72e3a3();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_74);
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_1.f_1, t_75, t_80, t_86);
r_88 = Tstrata_types_Result_cb5d04d7 { v: Arc::new(__nm_Tstrata_types_Result_cb5d04d7::C1(t_87)) };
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
r_90 = r_89;
}
r_92 = r_90;
return r_92;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o6(mut t_1: Tstd_Tuple2_5c75fa23, mut v_43: Tstd_Map_53439446, mut v_93: Arc<Vec<Tstd_Tuple3_21e7ee0e>>, mut a2: Tstrata_types_ObjectTypeId, mut v_19: Tstrata_types_ObjectTypeDef, mut x_4: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_94: Tstd_Tuple2_6c0bfeaa;
let mut t_95: Tstd_Tuple2_6c0bfeaa;
let mut t_97: u64;
let mut t_98: u64;
let mut t_112: Tstrata_types_TenantState;
let mut x_113: Tstrata_types_RecordId;
let mut t_114: Tstrata_types_Context;
let mut x_115: Tstrata_types_Timestamp;
let mut x_116: Tstd_Map_53439446;
let mut t_117: Tstrata_types_PrincipalId;
let mut t_118: Tstd_Option_1e1b3699;
let mut x_119: Tstrata_types_Record;
let mut t_120: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_121: Tstrata_types_Result_bf6b37d9;
let mut t_122: Tstd_Tuple2_5c75fa23;
let mut t_123: Tstd_Tuple2_5c75fa23;
let mut t_125: u64;
let mut t_126: u64;
let mut r_223: Tstd_Tuple2_5c75fa23;
let mut r_226: Tstd_Tuple2_5c75fa23;
t_94 = Tstd_Tuple2_6c0bfeaa { f_0: t_1.f_1, f_1: v_43 };
t_95 = t_94;
t_97 = 0u64;
t_98 = (v_93.len() as u64);
'l_L_99: loop {
__nm_tick("strata.kernel.operations.Run.create");
let mut t_96: Tstd_Tuple3_21e7ee0e;
let mut t_100: Arc<Vec<Tstrata_types_Check>>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_types_Check;
let mut t_108: Arc<Vec<Tstrata_types_Check>>;
let mut t_109: Tstrata_kernel_operations_Run;
let mut t_110: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_111: Tstd_Map_53439446;
if ((((t_97) >= (t_98)) as u8)) != 0 {
break 'l_L_99;
} else {
}
t_96 = v_93[__nm_ix(t_97)].clone();
t_100 = t_95.f_0.f_12.clone();
t_101 = k_strata_kernel_operations_Run_create_f82b0a67_u_kf9380edf();
t_102 = __nm_cat(t_101, &*{a2.f_0.clone()});
t_103 = k_strata_kernel_operations_Run_create_f82b0a67_u_keb22e0a8();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = t_96.f_0.f_0.clone();
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_106, t_96.f_2);
t_108 = { let mut __t = t_100; let __v = t_107; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
t_109 = Tstrata_kernel_operations_Run { f_12: t_108, ..t_95.f_0 };
t_110 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_111 = k_std_map_insert_a112722b_u(t_110, t_95.f_1, t_96.f_0, t_96.f_1);
t_95 = Tstd_Tuple2_6c0bfeaa { f_0: t_109, f_1: t_111 };
t_97 = (t_97).wrapping_add(1u64);
}
t_112 = t_95.f_0.f_8.clone();
x_113 = Tstrata_types_RecordId { f_0: t_112.f_3 };
t_114 = t_95.f_0.f_0.clone();
x_115 = t_114.f_3;
x_116 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_19.clone(), t_95.f_1);
t_117 = t_95.f_0.f_3.clone();
t_118 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_117)) };
x_119 = Tstrata_types_Record { f_0: x_113.clone(), f_1: a2.clone(), f_2: 1u64, f_3: t_118, f_4: x_115.clone(), f_5: x_115.clone(), f_6: x_116 };
t_120 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(x_4.clone(), a2);
t_121 = k_strata_kernel_operations_Run_create_f82b0a67_u_kee116fd1();
t_122 = Tstd_Tuple2_5c75fa23 { f_0: t_121, f_1: t_95.f_0 };
t_123 = t_122;
t_125 = 0u64;
t_126 = (t_120.len() as u64);
'l_L_127: loop {
__nm_tick("strata.kernel.operations.Run.create");
let mut t_124: Tstrata_types_WorkflowDef;
let mut r_175: Tstd_Tuple2_5c75fa23;
if ((((t_125) >= (t_126)) as u8)) != 0 {
break 'l_L_127;
} else {
}
t_124 = t_120[__nm_ix(t_125)].clone();
{ let __nm_s = t_123.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_175 = k_strata_kernel_operations_Run_create_f82b0a67_u_o7(x_119.clone(), t_124, t_123);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_175 = t_123;
}
_ => {
__nm_trap();
}
}
}
t_123 = r_175;
t_125 = (t_125).wrapping_add(1u64);
}
{ let __nm_s = t_123.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_223 = k_strata_kernel_operations_Run_create_f82b0a67_u_o8(t_123, x_4, v_19, x_119, x_113, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_221: Tstrata_types_DomainError;
let mut t_222: Tstrata_types_Result_bf6b37d9;
v_221 = __f0.clone();
t_222 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_221)) };
r_223 = Tstd_Tuple2_5c75fa23 { f_0: t_222, f_1: t_123.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_223;
return r_226;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o7(mut x_119: Tstrata_types_Record, mut t_124: Tstrata_types_WorkflowDef, mut t_123: Tstd_Tuple2_5c75fa23) -> Tstd_Tuple2_5c75fa23 {
let mut x_129: Tstrata_types_Value;
let mut t_130: Tstd_Option_ac72a09a;
let mut r_173: Tstd_Tuple2_5c75fa23;
let mut r_175: Tstd_Tuple2_5c75fa23;
x_129 = k_strata_kernel_state_Record_get_4ef205d7_u(x_119, t_124.f_2);
t_130 = k_strata_kernel_types_Value_as_str_0cf6370d(x_129.clone());
{ let __nm_s = t_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_131: Tstrata_types_ErrorKind;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Tstrata_types_DomainError;
let mut t_143: Tstrata_types_Result_bf6b37d9;
t_131 = k_strata_kernel_operations_Run_create_f82b0a67_u_kb76dd021();
t_132 = k_strata_kernel_operations_Run_create_f82b0a67_u_kc529488b();
t_133 = t_124.f_0.f_0.clone();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = k_strata_kernel_operations_Run_create_f82b0a67_u_kd8811d8e();
t_136 = __nm_cat(t_134, &*{t_135});
t_137 = k_strata_kernel_debug_types_Value_e585e563(x_129);
t_138 = k_strata_kernel_operations_Run_create_f82b0a67_u_kf48d3cd3();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = t_124.f_0.f_0;
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_123.f_1.clone(), t_131, t_136, t_141);
t_143 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_142)) };
r_173 = Tstd_Tuple2_5c75fa23 { f_0: t_143, f_1: t_123.f_1 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_144: Arc<String>;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: u8;
let mut r_172: Tstd_Tuple2_5c75fa23;
v_144 = __f0;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_std_set_has_d3ea80de_u(t_145, t_124.f_3, v_144.clone());
if (t_146) != 0 {
let mut t_147: Tstrata_types_Result_bf6b37d9;
let mut t_148: Arc<Vec<Tstrata_types_Check>>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Tstrata_types_Check;
let mut t_157: Arc<Vec<Tstrata_types_Check>>;
let mut t_158: Tstrata_kernel_operations_Run;
t_147 = k_strata_kernel_operations_Run_create_f82b0a67_u_kee116fd1();
t_148 = t_123.f_1.f_12.clone();
t_149 = k_strata_kernel_operations_Run_create_f82b0a67_u_kc529488b();
t_150 = t_124.f_0.f_0;
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = k_strata_kernel_operations_Run_create_f82b0a67_u_kd8811d8e();
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_kernel_operations_Run_create_f82b0a67_u_k4a111093();
t_155 = __nm_cat(t_154, &*{v_144});
t_156 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_153, t_155);
t_157 = { let mut __t = t_148; let __v = t_156; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
t_158 = Tstrata_kernel_operations_Run { f_12: t_157, ..t_123.f_1 };
r_172 = Tstd_Tuple2_5c75fa23 { f_0: t_147, f_1: t_158 };
} else {
let mut t_159: Tstrata_types_ErrorKind;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Tstrata_types_DomainError;
let mut t_171: Tstrata_types_Result_bf6b37d9;
t_159 = k_strata_kernel_operations_Run_create_f82b0a67_u_kb76dd021();
t_160 = k_strata_kernel_operations_Run_create_f82b0a67_u_kc529488b();
t_161 = t_124.f_0.f_0.clone();
t_162 = __nm_cat(t_160, &*{t_161});
t_163 = k_strata_kernel_operations_Run_create_f82b0a67_u_kd8811d8e();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_debug_types_Value_e585e563(x_129);
t_166 = k_strata_kernel_operations_Run_create_f82b0a67_u_kf48d3cd3();
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = t_124.f_0.f_0;
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_123.f_1.clone(), t_159, t_164, t_169);
t_171 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_170)) };
r_172 = Tstd_Tuple2_5c75fa23 { f_0: t_171, f_1: t_123.f_1 };
}
r_173 = r_172;
}
_ => {
__nm_trap();
}
}
}
r_175 = r_173;
return r_175;
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u_o8(mut t_123: Tstd_Tuple2_5c75fa23, mut x_4: Tstrata_types_TenantSchema, mut v_19: Tstrata_types_ObjectTypeDef, mut x_119: Tstrata_types_Record, mut x_113: Tstrata_types_RecordId, mut a1: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_177: Tstrata_kernel_rules_Lookup;
let mut t_178: Tstd_Option_f8e46209;
let mut t_179: Tstrata_types_Context;
let mut t_180: Tstrata_types_Context;
let mut t_181: Tstrata_types_Result_bdeb424f;
let mut r_220: Tstd_Tuple2_5c75fa23;
let mut r_223: Tstd_Tuple2_5c75fa23;
t_177 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_123.f_1.clone());
t_178 = k_strata_kernel_operations_Run_create_f82b0a67_u_kb5969a35();
t_179 = t_123.f_1.f_0.clone();
t_180 = t_123.f_1.f_0.clone();
t_181 = k_strata_kernel_rules_validate_record_0aafab07_u(t_177, x_4, v_19, x_119.clone(), t_178, t_179.f_1, t_180.f_3);
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_182: Tstrata_kernel_rules_Validation;
let mut t_183: Arc<Vec<Tstrata_types_Check>>;
let mut t_184: Tstd_Tuple2_4e3a805f;
let mut x_185: Tstrata_kernel_operations_Run;
let mut r_217: Tstd_Tuple2_5c75fa23;
v_182 = __f0;
t_183 = t_123.f_1.f_12.clone();
t_184 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_182, t_183);
x_185 = Tstrata_kernel_operations_Run { f_12: t_184.f_1, ..t_123.f_1 };
{ let __nm_s = t_184.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_187: Tstrata_types_TenantId;
let mut t_188: Arc<String>;
let mut t_189: Tstrata_types_StateRevision;
let mut t_190: u64;
let mut t_191: u64;
let mut t_192: u64;
let mut t_193: Tstrata_types_TenantSchema;
let mut t_194: Tstd_Map_b4c7e4e8;
let mut t_195: Tstd_Map_4bb70482;
let mut t_196: Tstd_Option_f1560149;
let mut t_197: Tstd_Option_7f437f1b;
let mut t_198: Tstd_Option_ac97cff9;
let mut t_199: Tstrata_types_TenantState;
let mut x_200: Tstrata_kernel_operations_Run;
let mut x_201: Tstrata_kernel_operations_Run;
let mut t_202: Tstrata_types_DeltaOp;
let mut t_203: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_204: Tstrata_kernel_operations_Run;
let mut t_205: Tstrata_types_EventBody;
let mut t_206: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_207: Tstrata_kernel_operations_Run;
let mut t_208: Arc<Vec<Tstrata_types_RecordId>>;
let mut x_209: Tstrata_kernel_operations_Run;
let mut t_210: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_211: Tstrata_types_Value;
let mut t_212: Tstd_Map_7ba94ddd;
let mut x_213: Tstrata_kernel_operations_Run;
let mut t_214: Tstrata_types_Result_bf6b37d9;
t_187 = x_185.f_8.f_0.clone();
t_188 = x_185.f_8.f_1.clone();
t_189 = x_185.f_8.f_2.clone();
t_190 = x_185.f_8.f_3.clone();
t_191 = (t_190).wrapping_add(1u64);
t_192 = x_185.f_8.f_4.clone();
t_193 = x_185.f_8.f_5.clone();
t_194 = x_185.f_8.f_6.clone();
t_195 = x_185.f_8.f_7.clone();
t_196 = x_185.f_8.f_8.clone();
t_197 = x_185.f_8.f_9.clone();
t_198 = x_185.f_8.f_10;
t_199 = Tstrata_types_TenantState { f_0: t_187, f_1: t_188, f_2: t_189, f_3: t_191, f_4: t_192, f_5: t_193, f_6: t_194, f_7: t_195, f_8: t_196, f_9: t_197, f_10: t_198 };
x_200 = Tstrata_kernel_operations_Run { f_0: x_185.f_0, f_1: x_185.f_1, f_2: x_185.f_2, f_3: x_185.f_3, f_4: x_185.f_4, f_5: x_185.f_5, f_6: x_185.f_6, f_7: x_185.f_7, f_8: t_199, f_9: x_185.f_9, f_10: x_185.f_10, f_11: x_185.f_11, f_12: x_185.f_12, f_13: x_185.f_13, f_14: x_185.f_14, f_15: x_185.f_15, f_16: x_185.f_16 };
x_201 = k_strata_kernel_operations_Run_put_8238810d_u(x_200, x_119.clone());
t_202 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_119.clone())) };
t_203 = { let mut __t = x_201.f_10; let __v = t_202; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
x_204 = Tstrata_kernel_operations_Run { f_0: x_201.f_0, f_1: x_201.f_1, f_2: x_201.f_2, f_3: x_201.f_3, f_4: x_201.f_4, f_5: x_201.f_5, f_6: x_201.f_6, f_7: x_201.f_7, f_8: x_201.f_8, f_9: x_201.f_9, f_10: t_203, f_11: x_201.f_11, f_12: x_201.f_12, f_13: x_201.f_13, f_14: x_201.f_14, f_15: x_201.f_15, f_16: x_201.f_16 };
t_205 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C3(x_119)) };
t_206 = { let mut __t = x_204.f_11; let __v = t_205; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
x_207 = Tstrata_kernel_operations_Run { f_0: x_204.f_0, f_1: x_204.f_1, f_2: x_204.f_2, f_3: x_204.f_3, f_4: x_204.f_4, f_5: x_204.f_5, f_6: x_204.f_6, f_7: x_204.f_7, f_8: x_204.f_8, f_9: x_204.f_9, f_10: x_204.f_10, f_11: t_206, f_12: x_204.f_12, f_13: x_204.f_13, f_14: x_204.f_14, f_15: x_204.f_15, f_16: x_204.f_16 };
t_208 = { let mut __t = x_207.f_13; let __v = x_113.clone(); __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
x_209 = Tstrata_kernel_operations_Run { f_0: x_207.f_0, f_1: x_207.f_1, f_2: x_207.f_2, f_3: x_207.f_3, f_4: x_207.f_4, f_5: x_207.f_5, f_6: x_207.f_6, f_7: x_207.f_7, f_8: x_207.f_8, f_9: x_207.f_9, f_10: x_207.f_10, f_11: x_207.f_11, f_12: x_207.f_12, f_13: t_208, f_14: x_207.f_14, f_15: x_207.f_15, f_16: x_207.f_16 };
t_210 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_211 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(x_113)) };
t_212 = k_std_map_insert_6f72ce72_u(t_210, x_209.f_7, a1, t_211);
x_213 = Tstrata_kernel_operations_Run { f_0: x_209.f_0, f_1: x_209.f_1, f_2: x_209.f_2, f_3: x_209.f_3, f_4: x_209.f_4, f_5: x_209.f_5, f_6: x_209.f_6, f_7: t_212, f_8: x_209.f_8, f_9: x_209.f_9, f_10: x_209.f_10, f_11: x_209.f_11, f_12: x_209.f_12, f_13: x_209.f_13, f_14: x_209.f_14, f_15: x_209.f_15, f_16: x_209.f_16 };
t_214 = k_strata_kernel_operations_Run_create_f82b0a67_u_kee116fd1();
r_217 = Tstd_Tuple2_5c75fa23 { f_0: t_214, f_1: x_213 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_215: Tstrata_types_DomainError;
let mut t_216: Tstrata_types_Result_bf6b37d9;
v_215 = __f0;
t_216 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_215)) };
r_217 = Tstd_Tuple2_5c75fa23 { f_0: t_216, f_1: x_185 };
}
_ => {
__nm_trap();
}
}
}
r_220 = r_217;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_218: Tstrata_types_DomainError;
let mut t_219: Tstrata_types_Result_bf6b37d9;
v_218 = __f0;
t_219 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_218)) };
r_220 = Tstd_Tuple2_5c75fa23 { f_0: t_219, f_1: t_123.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_223 = r_220;
return r_223;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstd_Tuple2_5c75fa23;
let mut r_298: Tstd_Tuple2_5c75fa23;
t_0 = k_strata_kernel_operations_Run_delete_3da58a39_u_kdafa9c95();
t_1 = k_strata_kernel_operations_Run_power_90ef96ec_u(a0, t_0, a2.clone());
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_298 = k_strata_kernel_operations_Run_delete_3da58a39_u_o0(t_1, a2, a1, a3);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_296: Tstrata_types_DomainError;
let mut t_297: Tstrata_types_Result_bf6b37d9;
v_296 = __f0.clone();
t_297 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_296)) };
r_298 = Tstd_Tuple2_5c75fa23 { f_0: t_297, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_298;
}

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786() -> Arc<String> { __nm_konst(11040061517139266155u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786", k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k07c01a14__nm_init() -> Arc<String> {
return Arc::new(String::from("reference:"));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k07c01a14() -> Arc<String> { __nm_konst(17469445395409691146u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k07c01a14", k_strata_kernel_operations_Run_delete_3da58a39_u_k07c01a14__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k0cf9b03a__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k0cf9b03a() -> Arc<String> { __nm_konst(12045893264299162023u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k0cf9b03a", k_strata_kernel_operations_Run_delete_3da58a39_u_k0cf9b03a__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k1152adfb__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k1152adfb() -> Arc<String> { __nm_konst(3601421229544164462u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k1152adfb", k_strata_kernel_operations_Run_delete_3da58a39_u_k1152adfb__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k18dd8fe6__nm_init() -> Tstrata_types_OnDelete {
return Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C0) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k18dd8fe6() -> Tstrata_types_OnDelete { __nm_konst(17050215452254488516u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k18dd8fe6", k_strata_kernel_operations_Run_delete_3da58a39_u_k18dd8fe6__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k2f6ae270__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k2f6ae270() -> Arc<String> { __nm_konst(5477967364423797745u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k2f6ae270", k_strata_kernel_operations_Run_delete_3da58a39_u_k2f6ae270__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(5119615910626968189u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819", k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k46d419f1__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k46d419f1() -> Tstrata_types_ErrorKind { __nm_konst(7128512848816522929u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k46d419f1", k_strata_kernel_operations_Run_delete_3da58a39_u_k46d419f1__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k50943074__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C14) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k50943074() -> Tstrata_types_ErrorKind { __nm_konst(16307428802538742255u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k50943074", k_strata_kernel_operations_Run_delete_3da58a39_u_k50943074__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k6e1a2427__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k6e1a2427() -> Arc<String> { __nm_konst(2922513127412630346u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k6e1a2427", k_strata_kernel_operations_Run_delete_3da58a39_u_k6e1a2427__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k860172b3__nm_init() -> Arc<String> {
return Arc::new(String::from(" would violate a constraint when "));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k860172b3() -> Arc<String> { __nm_konst(16050835556450217990u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k860172b3", k_strata_kernel_operations_Run_delete_3da58a39_u_k860172b3__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k8622661b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is deleted"));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k8622661b() -> Arc<String> { __nm_konst(16278523213450720034u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k8622661b", k_strata_kernel_operations_Run_delete_3da58a39_u_k8622661b__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_k89d7905a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_k89d7905a() -> Tstrata_types_ErrorKind { __nm_konst(255096510998726543u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_k89d7905a", k_strata_kernel_operations_Run_delete_3da58a39_u_k89d7905a__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_ka8fb65f4__nm_init() -> Arc<String> {
return Arc::new(String::from(" refers to "));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_ka8fb65f4() -> Arc<String> { __nm_konst(4376032562753032846u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_ka8fb65f4", k_strata_kernel_operations_Run_delete_3da58a39_u_ka8fb65f4__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_kbdcbd141__nm_init() -> Arc<String> {
return Arc::new(String::from(".record"));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_kbdcbd141() -> Arc<String> { __nm_konst(3256669965444310943u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_kbdcbd141", k_strata_kernel_operations_Run_delete_3da58a39_u_kbdcbd141__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_kd4bfe013__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_kd4bfe013() -> Tstd_Option_ccceeea5 { __nm_konst(4741603436978611950u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_kd4bfe013", k_strata_kernel_operations_Run_delete_3da58a39_u_kd4bfe013__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_kdafa9c95__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_kdafa9c95() -> Tstrata_types_Action { __nm_konst(15964194173933464559u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_kdafa9c95", k_strata_kernel_operations_Run_delete_3da58a39_u_kdafa9c95__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf30e53fa__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf30e53fa() -> Tstrata_types_ErrorKind { __nm_konst(9819166469585837150u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_kf30e53fa", k_strata_kernel_operations_Run_delete_3da58a39_u_kf30e53fa__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf6d05d9d__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf6d05d9d() -> Arc<String> { __nm_konst(6219384160569452781u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_kf6d05d9d", k_strata_kernel_operations_Run_delete_3da58a39_u_kf6d05d9d__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf7a3a591__nm_init() -> Arc<String> {
return Arc::new(String::from("constraint:"));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf7a3a591() -> Arc<String> { __nm_konst(4971390867300345419u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_kf7a3a591", k_strata_kernel_operations_Run_delete_3da58a39_u_kf7a3a591__nm_init) }

fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf8c8cca7__nm_init() -> Arc<String> {
return Arc::new(String::from("cleared on "));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_kf8c8cca7() -> Arc<String> { __nm_konst(13061120408205369434u64, "k_strata_kernel_operations_Run_delete_3da58a39_u_kf8c8cca7", k_strata_kernel_operations_Run_delete_3da58a39_u_kf8c8cca7__nm_init) }

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_l_139(mut cp_140: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
let mut t_141: u8;
t_141 = k_strata_types_Value_eq_f48447d0_u(a0, cp_140);
return ((t_141) ^ (1u8));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_l_273(mut cp_274: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> u8 {
return k_strata_types_RecordId_eq_5262f089_u(a0, cp_274);
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o0(mut t_1: Tstd_Tuple2_5c75fa23, mut a2: Tstrata_types_ObjectTypeId, mut a1: Arc<String>, mut a3: Tstrata_types_Expr) -> Tstd_Tuple2_5c75fa23 {
let mut t_3: Tstrata_types_TenantState;
let mut x_4: Tstrata_types_TenantSchema;
let mut x_5: Tstd_Map_8000f1a8;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: u8;
let mut t_8: u8;
let mut r_295: Tstd_Tuple2_5c75fa23;
let mut r_298: Tstd_Tuple2_5c75fa23;
t_3 = t_1.f_1.f_8.clone();
x_4 = t_3.f_5;
x_5 = x_4.f_1.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_has_603daa88_u(t_6, x_5.clone(), a2.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
r_295 = k_strata_kernel_operations_Run_delete_3da58a39_u_o1(t_1, a1, a2);
} else {
r_295 = k_strata_kernel_operations_Run_delete_3da58a39_u_o2(t_1, a1, a3, a2, x_4, x_5);
}
r_298 = r_295;
return r_298;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o1(mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_5c75fa23 {
let mut t_9: Tstrata_types_ErrorKind;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_TenantOperationId;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_DomainError;
let mut t_19: Tstrata_types_Result_bf6b37d9;
let mut r_295: Tstd_Tuple2_5c75fa23;
t_9 = k_strata_kernel_operations_Run_delete_3da58a39_u_k89d7905a();
t_10 = k_strata_kernel_operations_Run_delete_3da58a39_u_k6e1a2427();
t_11 = t_1.f_1.f_2.clone();
t_12 = __nm_cat(t_10, &*{t_11.f_0});
t_13 = k_strata_kernel_operations_Run_delete_3da58a39_u_k1152adfb();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{a1});
t_16 = k_strata_kernel_operations_Run_delete_3da58a39_u_k2f6ae270();
t_17 = __nm_cat(t_16, &*{a2.f_0});
t_18 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_1.f_1.clone(), t_9, t_15, t_17);
t_19 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_18)) };
r_295 = Tstd_Tuple2_5c75fa23 { f_0: t_19, f_1: t_1.f_1 };
return r_295;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o10(mut t_184: Tstd_Tuple2_2095af4f, mut x_5: Tstd_Map_8000f1a8, mut t_183: Tstd_Tuple2_5c75fa23, mut x_21: Tstrata_types_Timestamp, mut a2: Tstrata_types_ObjectTypeId, mut v_23: Tstrata_types_RecordId) -> Tstd_Tuple2_5c75fa23 {
let mut t_189: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_190: Tstrata_types_ObjectTypeId;
let mut t_191: Tstd_Option_c840c1c2;
let mut r_224: Tstd_Tuple2_5c75fa23;
let mut r_226: Tstd_Tuple2_5c75fa23;
t_189 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_190 = t_184.f_0.f_1.clone();
t_191 = k_std_map_get_72d7be2b_u(t_189, x_5, t_190);
{ let __nm_s = t_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_224 = t_183;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_192: Tstrata_types_ObjectTypeDef;
let mut t_193: Tstrata_kernel_rules_Lookup;
let mut t_194: Tstrata_types_Context;
let mut t_195: Tstrata_types_Result_c4a3b3f7;
let mut r_223: Tstd_Tuple2_5c75fa23;
v_192 = __f0;
t_193 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_183.f_1.clone());
t_194 = t_183.f_1.f_0.clone();
t_195 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u(t_193, v_192, t_184.f_1.clone(), t_194.f_1, x_21);
{ let __nm_s = t_195;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_196: u8;
let mut r_220: Tstd_Tuple2_5c75fa23;
v_196 = __f0;
if (v_196) != 0 {
let mut t_197: Tstrata_types_ErrorKind;
let mut t_198: Arc<String>;
let mut t_199: Tstrata_types_ObjectTypeId;
let mut t_200: Arc<String>;
let mut t_201: Tstrata_types_ObjectTypeId;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Tstrata_types_RecordId;
let mut t_205: Big;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Big;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Tstrata_types_DomainError;
let mut t_219: Tstrata_types_Result_bf6b37d9;
t_197 = k_strata_kernel_operations_Run_delete_3da58a39_u_kf30e53fa();
t_198 = k_strata_kernel_operations_Run_delete_3da58a39_u_kf7a3a591();
t_199 = t_184.f_0.f_1.clone();
t_200 = __nm_cat(t_198, &*{t_199.f_0});
t_201 = t_184.f_0.f_1;
t_202 = k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786();
t_203 = __nm_cat(t_201.f_0, &*{t_202});
t_204 = t_184.f_1.f_0;
t_205 = __nm_bofu(((t_204.f_0) as u128));
t_206 = __nm_bdec(t_205);
t_207 = __nm_cat(t_203, &*{t_206});
t_208 = k_strata_kernel_operations_Run_delete_3da58a39_u_k860172b3();
t_209 = __nm_cat(t_207, &*{t_208});
t_210 = __nm_cat(t_209, &*{a2.f_0});
t_211 = k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786();
t_212 = __nm_cat(t_210, &*{t_211});
t_213 = __nm_bofu(((v_23.f_0) as u128));
t_214 = __nm_bdec(t_213);
t_215 = __nm_cat(t_212, &*{t_214});
t_216 = k_strata_kernel_operations_Run_delete_3da58a39_u_k8622661b();
t_217 = __nm_cat(t_215, &*{t_216});
t_218 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_183.f_1.clone(), t_197, t_200, t_217);
t_219 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_218)) };
r_220 = Tstd_Tuple2_5c75fa23 { f_0: t_219, f_1: t_183.f_1 };
} else {
r_220 = t_183;
}
r_223 = r_220;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_221: Tstrata_types_DomainError;
let mut t_222: Tstrata_types_Result_bf6b37d9;
v_221 = __f0;
t_222 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_221)) };
r_223 = Tstd_Tuple2_5c75fa23 { f_0: t_222, f_1: t_183.f_1 };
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
return r_226;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o11(mut t_51: Tstd_Tuple3_7cba03d2, mut t_183: Tstd_Tuple2_5c75fa23, mut x_21: Tstrata_types_Timestamp, mut a2: Tstrata_types_ObjectTypeId, mut v_23: Tstrata_types_RecordId, mut v_46: Tstrata_types_Record) -> Tstd_Tuple2_5c75fa23 {
let mut t_228: Arc<Vec<Tstd_Tuple2_2095af4f>>;
let mut t_229: Tstrata_kernel_operations_Run;
let mut t_231: u64;
let mut t_232: u64;
let mut x_245: Tstrata_kernel_operations_Run;
let mut x_246: Tstd_Map_4bb70482;
let mut t_247: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_248: Tstd_Option_91f6afcc;
let mut r_265: Tstrata_kernel_operations_Run;
let mut x_266: Tstrata_kernel_operations_Run;
let mut t_267: Tstrata_types_DeltaOp;
let mut t_268: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_269: Tstrata_kernel_operations_Run;
let mut t_270: Tstrata_types_EventBody;
let mut t_271: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_272: Tstrata_kernel_operations_Run;
let mut t_275: Arc<dyn Fn(Tstrata_types_RecordId) -> u8>;
let mut t_276: u8;
let mut t_277: u8;
let mut r_279: Tstrata_kernel_operations_Run;
let mut x_280: Tstrata_kernel_operations_Run;
let mut t_281: Tstrata_types_Result_bf6b37d9;
let mut r_284: Tstd_Tuple2_5c75fa23;
t_228 = k_std_map_values_e3a0eb98(t_51.f_2);
t_229 = t_183.f_1;
t_231 = 0u64;
t_232 = (t_228.len() as u64);
'l_L_233: loop {
__nm_tick("strata.kernel.operations.Run.delete");
let mut t_230: Tstd_Tuple2_2095af4f;
let mut t_234: u64;
let mut t_235: u64;
let mut x_236: Tstrata_types_Record;
let mut x_237: Tstrata_kernel_operations_Run;
let mut t_238: Tstrata_types_DeltaOp;
let mut t_239: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_240: Tstrata_kernel_operations_Run;
let mut t_241: Tstd_Option_ccceeea5;
let mut t_242: Tstrata_types_EventBody;
let mut t_243: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_244: Tstrata_kernel_operations_Run;
if ((((t_231) >= (t_232)) as u8)) != 0 {
break 'l_L_233;
} else {
}
t_230 = t_228[__nm_ix(t_231)].clone();
t_234 = t_230.f_1.f_2.clone();
t_235 = (t_234).wrapping_add(1u64);
x_236 = Tstrata_types_Record { f_2: t_235, f_5: x_21.clone(), ..t_230.f_1 };
x_237 = k_strata_kernel_operations_Run_put_8238810d_u(t_229, x_236.clone());
t_238 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_236.clone())) };
t_239 = { let mut __t = x_237.f_10; let __v = t_238; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_240 = Tstrata_kernel_operations_Run { f_0: x_237.f_0, f_1: x_237.f_1, f_2: x_237.f_2, f_3: x_237.f_3, f_4: x_237.f_4, f_5: x_237.f_5, f_6: x_237.f_6, f_7: x_237.f_7, f_8: x_237.f_8, f_9: x_237.f_9, f_10: t_239, f_11: x_237.f_11, f_12: x_237.f_12, f_13: x_237.f_13, f_14: x_237.f_14, f_15: x_237.f_15, f_16: x_237.f_16 };
t_241 = k_strata_kernel_operations_Run_delete_3da58a39_u_kd4bfe013();
t_242 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_230.f_0, x_236.clone(), t_241)) };
t_243 = { let mut __t = x_240.f_11; let __v = t_242; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_244 = Tstrata_kernel_operations_Run { f_0: x_240.f_0, f_1: x_240.f_1, f_2: x_240.f_2, f_3: x_240.f_3, f_4: x_240.f_4, f_5: x_240.f_5, f_6: x_240.f_6, f_7: x_240.f_7, f_8: x_240.f_8, f_9: x_240.f_9, f_10: x_240.f_10, f_11: t_243, f_12: x_240.f_12, f_13: x_240.f_13, f_14: x_240.f_14, f_15: x_240.f_15, f_16: x_240.f_16 };
t_229 = k_strata_kernel_operations_Run_mark_change_f9b53b60_u(x_244, x_236.f_0);
t_231 = (t_231).wrapping_add(1u64);
}
x_245 = t_229;
x_246 = x_245.f_8.f_7.clone();
t_247 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_248 = k_std_map_get_c0f25c9a_u(t_247, x_246.clone(), a2.clone());
{ let __nm_s = t_248;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_265 = x_245;
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_249: Tstd_Map_b6bfd7da;
let mut t_250: Tstrata_types_TenantId;
let mut t_251: Arc<String>;
let mut t_252: Tstrata_types_StateRevision;
let mut t_253: u64;
let mut t_254: u64;
let mut t_255: Tstrata_types_TenantSchema;
let mut t_256: Tstd_Map_b4c7e4e8;
let mut t_257: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_258: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_259: Tstd_Map_b6bfd7da;
let mut t_260: Tstd_Map_4bb70482;
let mut t_261: Tstd_Option_f1560149;
let mut t_262: Tstd_Option_7f437f1b;
let mut t_263: Tstd_Option_ac97cff9;
let mut t_264: Tstrata_types_TenantState;
v_249 = __f0;
t_250 = x_245.f_8.f_0.clone();
t_251 = x_245.f_8.f_1.clone();
t_252 = x_245.f_8.f_2.clone();
t_253 = x_245.f_8.f_3.clone();
t_254 = x_245.f_8.f_4.clone();
t_255 = x_245.f_8.f_5.clone();
t_256 = x_245.f_8.f_6.clone();
t_257 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_258 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_259 = k_std_map_remove_de2b604d_u(t_258, v_249, v_23.clone());
t_260 = k_std_map_insert_f262bfb6_u(t_257, x_246, a2.clone(), t_259);
t_261 = x_245.f_8.f_8.clone();
t_262 = x_245.f_8.f_9.clone();
t_263 = x_245.f_8.f_10;
t_264 = Tstrata_types_TenantState { f_0: t_250, f_1: t_251, f_2: t_252, f_3: t_253, f_4: t_254, f_5: t_255, f_6: t_256, f_7: t_260, f_8: t_261, f_9: t_262, f_10: t_263 };
r_265 = Tstrata_kernel_operations_Run { f_0: x_245.f_0, f_1: x_245.f_1, f_2: x_245.f_2, f_3: x_245.f_3, f_4: x_245.f_4, f_5: x_245.f_5, f_6: x_245.f_6, f_7: x_245.f_7, f_8: t_264, f_9: x_245.f_9, f_10: x_245.f_10, f_11: x_245.f_11, f_12: x_245.f_12, f_13: x_245.f_13, f_14: x_245.f_14, f_15: x_245.f_15, f_16: x_245.f_16 };
}
_ => {
__nm_trap();
}
}
}
x_266 = r_265;
t_267 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(a2, v_23.clone())) };
t_268 = { let mut __t = x_266.f_10; let __v = t_267; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_269 = Tstrata_kernel_operations_Run { f_0: x_266.f_0, f_1: x_266.f_1, f_2: x_266.f_2, f_3: x_266.f_3, f_4: x_266.f_4, f_5: x_266.f_5, f_6: x_266.f_6, f_7: x_266.f_7, f_8: x_266.f_8, f_9: x_266.f_9, f_10: t_268, f_11: x_266.f_11, f_12: x_266.f_12, f_13: x_266.f_13, f_14: x_266.f_14, f_15: x_266.f_15, f_16: x_266.f_16 };
t_270 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(v_46)) };
t_271 = { let mut __t = x_269.f_11; let __v = t_270; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_272 = Tstrata_kernel_operations_Run { f_0: x_269.f_0, f_1: x_269.f_1, f_2: x_269.f_2, f_3: x_269.f_3, f_4: x_269.f_4, f_5: x_269.f_5, f_6: x_269.f_6, f_7: x_269.f_7, f_8: x_269.f_8, f_9: x_269.f_9, f_10: x_269.f_10, f_11: t_271, f_12: x_269.f_12, f_13: x_269.f_13, f_14: x_269.f_14, f_15: x_269.f_15, f_16: x_269.f_16 };
t_275 = { let __c0 = v_23.clone(); (Arc::new(move |_a0: Tstrata_types_RecordId| -> u8 { k_strata_kernel_operations_Run_delete_3da58a39_u_l_273(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>) };
t_276 = k_std_array_any_f98cde7b_u(t_275, x_272.f_15.clone());
t_277 = ((t_276) ^ (1u8));
if (t_277) != 0 {
let mut t_278: Arc<Vec<Tstrata_types_RecordId>>;
t_278 = { let mut __t = x_272.f_15; let __v = v_23; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
r_279 = Tstrata_kernel_operations_Run { f_0: x_272.f_0, f_1: x_272.f_1, f_2: x_272.f_2, f_3: x_272.f_3, f_4: x_272.f_4, f_5: x_272.f_5, f_6: x_272.f_6, f_7: x_272.f_7, f_8: x_272.f_8, f_9: x_272.f_9, f_10: x_272.f_10, f_11: x_272.f_11, f_12: x_272.f_12, f_13: x_272.f_13, f_14: x_272.f_14, f_15: t_278, f_16: x_272.f_16 };
} else {
r_279 = Tstrata_kernel_operations_Run { f_0: x_272.f_0, f_1: x_272.f_1, f_2: x_272.f_2, f_3: x_272.f_3, f_4: x_272.f_4, f_5: x_272.f_5, f_6: x_272.f_6, f_7: x_272.f_7, f_8: x_272.f_8, f_9: x_272.f_9, f_10: x_272.f_10, f_11: x_272.f_11, f_12: x_272.f_12, f_13: x_272.f_13, f_14: x_272.f_14, f_15: x_272.f_15, f_16: x_272.f_16 };
}
x_280 = r_279;
t_281 = k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819();
r_284 = Tstd_Tuple2_5c75fa23 { f_0: t_281, f_1: x_280 };
return r_284;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o2(mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a3: Tstrata_types_Expr, mut a2: Tstrata_types_ObjectTypeId, mut x_4: Tstrata_types_TenantSchema, mut x_5: Tstd_Map_8000f1a8) -> Tstd_Tuple2_5c75fa23 {
let mut t_20: Tstrata_types_Context;
let mut x_21: Tstrata_types_Timestamp;
let mut t_22: Tstrata_types_Result_70d4b894;
let mut r_294: Tstd_Tuple2_5c75fa23;
let mut r_295: Tstd_Tuple2_5c75fa23;
t_20 = t_1.f_1.f_0.clone();
x_21 = t_20.f_3;
t_22 = k_strata_kernel_operations_Run_target_c1d0b2cc_u(t_1.f_1.clone(), a1.clone(), a3);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_70d4b894::C0(__f0) => {
let mut v_23: Tstrata_types_RecordId;
v_23 = __f0;
r_294 = k_strata_kernel_operations_Run_delete_3da58a39_u_o3(v_23, t_1, a2, a1, x_4, x_5, x_21);
}
__nm_Tstrata_types_Result_70d4b894::C1(__f0) => {
let mut v_292: Tstrata_types_DomainError;
let mut t_293: Tstrata_types_Result_bf6b37d9;
v_292 = __f0;
t_293 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_292)) };
r_294 = Tstd_Tuple2_5c75fa23 { f_0: t_293, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_294;
return r_295;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o3(mut v_23: Tstrata_types_RecordId, mut t_1: Tstd_Tuple2_5c75fa23, mut a2: Tstrata_types_ObjectTypeId, mut a1: Arc<String>, mut x_4: Tstrata_types_TenantSchema, mut x_5: Tstd_Map_8000f1a8, mut x_21: Tstrata_types_Timestamp) -> Tstd_Tuple2_5c75fa23 {
let mut x_24: Tstrata_types_Value;
let mut t_25: Tstrata_kernel_rules_Lookup;
let mut t_26: Tstrata_types_Result_0fb4ac60;
let mut r_291: Tstd_Tuple2_5c75fa23;
let mut r_294: Tstd_Tuple2_5c75fa23;
x_24 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_23.clone())) };
t_25 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_1.f_1.clone());
t_26 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_25, a2.clone(), v_23.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_27: Tstd_Option_f8e46209;
v_27 = __f0;
r_291 = k_strata_kernel_operations_Run_delete_3da58a39_u_o4(v_27, t_1, a1, a2, v_23, x_4, x_24, x_5, x_21);
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_289: Tstrata_types_DomainError;
let mut t_290: Tstrata_types_Result_bf6b37d9;
v_289 = __f0;
t_290 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_289)) };
r_291 = Tstd_Tuple2_5c75fa23 { f_0: t_290, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_294 = r_291;
return r_294;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o4(mut v_27: Tstd_Option_f8e46209, mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut v_23: Tstrata_types_RecordId, mut x_4: Tstrata_types_TenantSchema, mut x_24: Tstrata_types_Value, mut x_5: Tstd_Map_8000f1a8, mut x_21: Tstrata_types_Timestamp) -> Tstd_Tuple2_5c75fa23 {
let mut r_288: Tstd_Tuple2_5c75fa23;
let mut r_291: Tstd_Tuple2_5c75fa23;
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_288 = k_strata_kernel_operations_Run_delete_3da58a39_u_o5(t_1, a1, a2, v_23);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_46: Tstrata_types_Record;
v_46 = __f0;
r_288 = k_strata_kernel_operations_Run_delete_3da58a39_u_o6(x_4, a2, t_1, x_24, v_23, x_5, x_21, v_46);
}
_ => {
__nm_trap();
}
}
}
r_291 = r_288;
return r_291;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o5(mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut v_23: Tstrata_types_RecordId) -> Tstd_Tuple2_5c75fa23 {
let mut t_28: Tstrata_types_ErrorKind;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_TenantOperationId;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Big;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Tstrata_types_DomainError;
let mut t_45: Tstrata_types_Result_bf6b37d9;
let mut r_288: Tstd_Tuple2_5c75fa23;
t_28 = k_strata_kernel_operations_Run_delete_3da58a39_u_k46d419f1();
t_29 = k_strata_kernel_operations_Run_delete_3da58a39_u_k6e1a2427();
t_30 = t_1.f_1.f_2.clone();
t_31 = __nm_cat(t_29, &*{t_30.f_0});
t_32 = k_strata_kernel_operations_Run_delete_3da58a39_u_k1152adfb();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = __nm_cat(t_33, &*{a1});
t_35 = k_strata_kernel_operations_Run_delete_3da58a39_u_kbdcbd141();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_operations_Run_delete_3da58a39_u_kf6d05d9d();
t_38 = __nm_cat(t_37, &*{a2.f_0});
t_39 = k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786();
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = __nm_bofu(((v_23.f_0) as u128));
t_42 = __nm_bdec(t_41);
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_1.f_1.clone(), t_28, t_36, t_43);
t_45 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_44)) };
r_288 = Tstd_Tuple2_5c75fa23 { f_0: t_45, f_1: t_1.f_1 };
return r_288;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o6(mut x_4: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut t_1: Tstd_Tuple2_5c75fa23, mut x_24: Tstrata_types_Value, mut v_23: Tstrata_types_RecordId, mut x_5: Tstd_Map_8000f1a8, mut x_21: Tstrata_types_Timestamp, mut v_46: Tstrata_types_Record) -> Tstd_Tuple2_5c75fa23 {
let mut t_47: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
let mut t_48: Tstrata_types_Result_bf6b37d9;
let mut t_49: Tstd_Map_398dc52b;
let mut t_50: Tstd_Tuple3_7cba03d2;
let mut t_51: Tstd_Tuple3_7cba03d2;
let mut t_53: u64;
let mut t_54: u64;
let mut r_287: Tstd_Tuple2_5c75fa23;
let mut r_288: Tstd_Tuple2_5c75fa23;
t_47 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(x_4, a2.clone());
t_48 = k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819();
t_49 = k_std_map_empty_bb8edb68();
t_50 = Tstd_Tuple3_7cba03d2 { f_0: t_48, f_1: t_1.f_1, f_2: t_49 };
t_51 = t_50;
t_53 = 0u64;
t_54 = (t_47.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.operations.Run.delete");
let mut t_52: Tstd_Tuple3_1c1ab26c;
let mut r_178: Tstd_Tuple3_7cba03d2;
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_47[__nm_ix(t_53)].clone();
{ let __nm_s = t_51.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_178 = k_strata_kernel_operations_Run_delete_3da58a39_u_o7(t_52, t_51, x_24.clone(), v_23.clone(), a2.clone());
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_178 = t_51;
}
_ => {
__nm_trap();
}
}
}
t_51 = r_178;
t_53 = (t_53).wrapping_add(1u64);
}
{ let __nm_s = t_51.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_287 = k_strata_kernel_operations_Run_delete_3da58a39_u_o9(t_51, x_5, x_21, a2, v_23, v_46);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_285: Tstrata_types_DomainError;
let mut t_286: Tstrata_types_Result_bf6b37d9;
v_285 = __f0.clone();
t_286 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_285)) };
r_287 = Tstd_Tuple2_5c75fa23 { f_0: t_286, f_1: t_51.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_287;
return r_288;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o7(mut t_52: Tstd_Tuple3_1c1ab26c, mut t_51: Tstd_Tuple3_7cba03d2, mut x_24: Tstrata_types_Value, mut v_23: Tstrata_types_RecordId, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple3_7cba03d2 {
let mut t_57: Tstrata_types_FieldType;
let mut t_58: Tstd_Option_7c596d00;
let mut r_176: Tstd_Tuple3_7cba03d2;
let mut r_178: Tstd_Tuple3_7cba03d2;
t_57 = t_52.f_1.f_2.clone();
t_58 = k_strata_kernel_types_FieldType_ref_target_01044950(t_57);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_176 = t_51;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_59: Tstd_Tuple3_80823475;
v_59 = __f0;
r_176 = k_strata_kernel_operations_Run_delete_3da58a39_u_o8(t_51, t_52, x_24, v_23, a2, v_59);
}
_ => {
__nm_trap();
}
}
}
r_178 = r_176;
return r_178;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o8(mut t_51: Tstd_Tuple3_7cba03d2, mut t_52: Tstd_Tuple3_1c1ab26c, mut x_24: Tstrata_types_Value, mut v_23: Tstrata_types_RecordId, mut a2: Tstrata_types_ObjectTypeId, mut v_59: Tstd_Tuple3_80823475) -> Tstd_Tuple3_7cba03d2 {
let mut t_60: Tstrata_kernel_rules_Lookup;
let mut t_61: Tstrata_types_ObjectTypeId;
let mut t_62: Tstrata_types_FieldId;
let mut t_63: Tstrata_types_Result_ead41353;
let mut r_175: Tstd_Tuple3_7cba03d2;
let mut r_176: Tstd_Tuple3_7cba03d2;
t_60 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_51.f_1.clone());
t_61 = t_52.f_0.f_0.clone();
t_62 = t_52.f_1.f_0.clone();
t_63 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(t_60, t_61, t_62, x_24.clone());
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_64: Arc<Vec<Tstrata_types_Record>>;
let mut t_65: Tstrata_types_Result_bf6b37d9;
let mut t_66: Tstd_Tuple3_7cba03d2;
let mut t_67: Tstd_Tuple3_7cba03d2;
let mut t_69: u64;
let mut t_70: u64;
v_64 = __f0;
t_65 = k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819();
t_66 = Tstd_Tuple3_7cba03d2 { f_0: t_65, f_1: t_51.f_1, f_2: t_51.f_2 };
t_67 = t_66;
t_69 = 0u64;
t_70 = (v_64.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.operations.Run.delete");
let mut t_68: Tstrata_types_Record;
let mut r_172: Tstd_Tuple3_7cba03d2;
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = v_64[__nm_ix(t_69)].clone();
{ let __nm_s = t_67.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_73: u8;
let mut t_74: Tstrata_types_ObjectTypeId;
let mut t_75: u8;
let mut t_76: u8;
let mut r_170: Tstd_Tuple3_7cba03d2;
t_73 = k_strata_types_RecordId_eq_5262f089_u(t_68.f_0.clone(), v_23.clone());
t_74 = t_52.f_0.f_0.clone();
t_75 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_74, a2.clone());
t_76 = ((t_73) & (t_75));
if (t_76) != 0 {
r_170 = t_67;
} else {
let mut t_77: Arc<String>;
let mut t_78: Tstrata_types_ObjectTypeId;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_types_FieldId;
let mut x_83: Arc<String>;
let mut t_84: Tstrata_types_OnDelete;
let mut t_85: u8;
let mut t_86: u8;
let mut t_87: u8;
let mut t_88: u8;
let mut t_89: u8;
let mut r_169: Tstd_Tuple3_7cba03d2;
t_77 = k_strata_kernel_operations_Run_delete_3da58a39_u_k07c01a14();
t_78 = t_52.f_0.f_0.clone();
t_79 = __nm_cat(t_77, &*{t_78.f_0});
t_80 = k_strata_kernel_operations_Run_delete_3da58a39_u_k0cf9b03a();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = t_52.f_1.f_0.clone();
x_83 = __nm_cat(t_81, &*{t_82.f_0});
t_84 = k_strata_kernel_operations_Run_delete_3da58a39_u_k18dd8fe6();
t_85 = k_strata_types_OnDelete_eq_aa966df6_u(v_59.f_1.clone(), t_84);
t_86 = t_52.f_1.f_3.clone();
t_87 = ((t_52.f_2.clone()) ^ (1u8));
t_88 = ((t_86) & (t_87));
t_89 = ((t_85) | (t_88));
if (t_89) != 0 {
let mut t_90: Tstrata_types_ErrorKind;
let mut t_91: Tstrata_types_ObjectTypeId;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: u64;
let mut t_95: Big;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Big;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Tstrata_types_DomainError;
let mut t_107: Tstrata_types_Result_bf6b37d9;
t_90 = k_strata_kernel_operations_Run_delete_3da58a39_u_k50943074();
t_91 = t_52.f_0.f_0.clone();
t_92 = k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786();
t_93 = __nm_cat(t_91.f_0, &*{t_92});
t_94 = t_68.f_0.f_0;
t_95 = __nm_bofu(((t_94) as u128));
t_96 = __nm_bdec(t_95);
t_97 = __nm_cat(t_93, &*{t_96});
t_98 = k_strata_kernel_operations_Run_delete_3da58a39_u_ka8fb65f4();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = __nm_cat(t_99, &*{a2.f_0.clone()});
t_101 = k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = __nm_bofu(((v_23.f_0.clone()) as u128));
t_104 = __nm_bdec(t_103);
t_105 = __nm_cat(t_102, &*{t_104});
t_106 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_67.f_1.clone(), t_90, x_83, t_105);
t_107 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_106)) };
r_169 = Tstd_Tuple3_7cba03d2 { f_0: t_107, f_1: t_67.f_1, f_2: t_67.f_2 };
} else {
let mut t_108: Tstrata_types_ObjectTypeId;
let mut x_109: Tstd_Tuple2_da862ef4;
let mut t_110: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_111: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_112: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_113: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_114: Tstd_Option_9b9e48e7;
let mut r_116: Tstd_Tuple2_2095af4f;
let mut x_117: Tstd_Tuple2_2095af4f;
let mut x_118: Tstrata_types_Record;
let mut x_119: Tstrata_types_Record;
let mut x_120: Tstd_Map_53439446;
let mut x_121: Tstrata_types_FieldId;
let mut t_122: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_123: Tstd_Option_c822ccc5;
let mut r_146: Tstd_Map_53439446;
let mut x_147: Tstd_Map_53439446;
let mut x_148: Tstrata_types_Record;
let mut t_149: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_150: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_151: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_152: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_153: Tstd_Tuple2_2095af4f;
let mut x_154: Tstd_Map_398dc52b;
let mut t_155: Arc<Vec<Tstrata_types_Check>>;
let mut t_156: Arc<String>;
let mut t_157: Tstrata_types_ObjectTypeId;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: u64;
let mut t_162: Big;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Tstrata_types_Check;
let mut t_166: Arc<Vec<Tstrata_types_Check>>;
let mut x_167: Tstrata_kernel_operations_Run;
let mut t_168: Tstrata_types_Result_bf6b37d9;
t_108 = t_52.f_0.f_0.clone();
x_109 = Tstd_Tuple2_da862ef4 { f_0: t_108, f_1: t_68.f_0.clone() };
t_110 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_111 = k_std_Tuple2_cmp_5f72b2af(t_110);
t_112 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_113 = (&*(t_111))(t_112);
t_114 = k_std_map_get_20cbbf7e_u(t_113, t_67.f_2.clone(), x_109.clone());
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b9e48e7::C0 => {
r_116 = Tstd_Tuple2_2095af4f { f_0: t_68.clone(), f_1: t_68.clone() };
}
__nm_Tstd_Option_9b9e48e7::C1(__f0) => {
let mut v_115: Tstd_Tuple2_2095af4f;
v_115 = __f0;
r_116 = v_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
x_118 = x_117.f_0;
x_119 = x_117.f_1;
x_120 = x_119.f_6;
x_121 = t_52.f_1.f_0.clone();
t_122 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_123 = k_std_map_get_3d9cea3a_u(t_122, x_120.clone(), x_121.clone());
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_124: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_124 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_146 = k_std_map_remove_2e3a8cee_u(t_124, x_120, x_121);
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_125: Tstrata_types_Value;
let mut r_145: Tstd_Map_53439446;
v_125 = __f0;
{ let __nm_s = v_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_137: Arc<Vec<Tstrata_types_Value>>;
let mut t_138: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_142: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut t_143: Arc<Vec<Tstrata_types_Value>>;
let mut t_144: Tstrata_types_Value;
v_137 = __f0;
t_138 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_142 = { let __c0 = x_24.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_operations_Run_delete_3da58a39_u_l_139(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_143 = k_std_array_filter_f017a75d_u(t_142, v_137);
t_144 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_143)) };
r_145 = k_std_map_insert_a112722b_u(t_138, x_120, x_121, t_144);
}
_ => {
let mut t_126: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_126 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_145 = k_std_map_remove_2e3a8cee_u(t_126, x_120, x_121);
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
x_148 = Tstrata_types_Record { f_0: x_119.f_0, f_1: x_119.f_1, f_2: x_119.f_2, f_3: x_119.f_3, f_4: x_119.f_4, f_5: x_119.f_5, f_6: x_147 };
t_149 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_150 = k_std_Tuple2_cmp_5f72b2af(t_149);
t_151 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_152 = (&*(t_150))(t_151);
t_153 = Tstd_Tuple2_2095af4f { f_0: x_118, f_1: x_148 };
x_154 = k_std_map_insert_f6068566_u(t_152, t_67.f_2, x_109, t_153);
t_155 = t_67.f_1.f_12.clone();
t_156 = k_strata_kernel_operations_Run_delete_3da58a39_u_kf8c8cca7();
t_157 = t_52.f_0.f_0.clone();
t_158 = __nm_cat(t_156, &*{t_157.f_0});
t_159 = k_strata_kernel_operations_Run_delete_3da58a39_u_k00a7e786();
t_160 = __nm_cat(t_158, &*{t_159});
t_161 = t_68.f_0.f_0;
t_162 = __nm_bofu(((t_161) as u128));
t_163 = __nm_bdec(t_162);
t_164 = __nm_cat(t_160, &*{t_163});
t_165 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_83, t_164);
t_166 = { let mut __t = t_155; let __v = t_165; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_167 = Tstrata_kernel_operations_Run { f_12: t_166, ..t_67.f_1 };
t_168 = k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819();
r_169 = Tstd_Tuple3_7cba03d2 { f_0: t_168, f_1: x_167, f_2: x_154 };
}
r_170 = r_169;
}
r_172 = r_170;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_172 = t_67;
}
_ => {
__nm_trap();
}
}
}
t_67 = r_172;
t_69 = (t_69).wrapping_add(1u64);
}
r_175 = t_67;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_173: Tstrata_types_DomainError;
let mut t_174: Tstrata_types_Result_bf6b37d9;
v_173 = __f0;
t_174 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_173)) };
r_175 = Tstd_Tuple3_7cba03d2 { f_0: t_174, f_1: t_51.f_1, f_2: t_51.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_176 = r_175;
return r_176;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_o9(mut t_51: Tstd_Tuple3_7cba03d2, mut x_5: Tstd_Map_8000f1a8, mut x_21: Tstrata_types_Timestamp, mut a2: Tstrata_types_ObjectTypeId, mut v_23: Tstrata_types_RecordId, mut v_46: Tstrata_types_Record) -> Tstd_Tuple2_5c75fa23 {
let mut t_180: Arc<Vec<Tstd_Tuple2_2095af4f>>;
let mut t_181: Tstrata_types_Result_bf6b37d9;
let mut t_182: Tstd_Tuple2_5c75fa23;
let mut t_183: Tstd_Tuple2_5c75fa23;
let mut t_185: u64;
let mut t_186: u64;
let mut r_284: Tstd_Tuple2_5c75fa23;
let mut r_287: Tstd_Tuple2_5c75fa23;
t_180 = k_std_map_values_e3a0eb98(t_51.f_2.clone());
t_181 = k_strata_kernel_operations_Run_delete_3da58a39_u_k4565b819();
t_182 = Tstd_Tuple2_5c75fa23 { f_0: t_181, f_1: t_51.f_1.clone() };
t_183 = t_182;
t_185 = 0u64;
t_186 = (t_180.len() as u64);
'l_L_187: loop {
__nm_tick("strata.kernel.operations.Run.delete");
let mut t_184: Tstd_Tuple2_2095af4f;
let mut r_226: Tstd_Tuple2_5c75fa23;
if ((((t_185) >= (t_186)) as u8)) != 0 {
break 'l_L_187;
} else {
}
t_184 = t_180[__nm_ix(t_185)].clone();
{ let __nm_s = t_183.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_226 = k_strata_kernel_operations_Run_delete_3da58a39_u_o10(t_184, x_5.clone(), t_183, x_21.clone(), a2.clone(), v_23.clone());
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_226 = t_183;
}
_ => {
__nm_trap();
}
}
}
t_183 = r_226;
t_185 = (t_185).wrapping_add(1u64);
}
{ let __nm_s = t_183.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_284 = k_strata_kernel_operations_Run_delete_3da58a39_u_o11(t_51, t_183, x_21, a2, v_23, v_46);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_282: Tstrata_types_DomainError;
let mut t_283: Tstrata_types_Result_bf6b37d9;
v_282 = __f0.clone();
t_283 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_282)) };
r_284 = Tstd_Tuple2_5c75fa23 { f_0: t_283, f_1: t_183.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_284;
return r_287;
}

pub fn k_strata_kernel_operations_Run_eval_edfa5f4e_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_bfc7cff4 {
let mut t_0: Tstrata_types_Timestamp;
let mut t_1: Tstrata_types_Principal;
let mut t_2: Tstrata_kernel_rules_Lookup;
let mut t_3: Tstd_Option_af2ab5ca;
let mut x_4: Tstrata_kernel_expr_Env;
let mut t_5: Tstrata_types_Result_862bda5f;
let mut r_27: Tstrata_types_Result_bfc7cff4;
t_0 = a0.f_0.f_3.clone();
t_1 = a0.f_0.f_1.clone();
t_2 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
t_3 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_2)) };
x_4 = Tstrata_kernel_expr_Env { f_0: a0.f_6.clone(), f_1: a0.f_6.clone(), f_2: a0.f_6.clone(), f_3: a0.f_7.clone(), f_4: t_0, f_5: t_1, f_6: a0.f_5.clone(), f_7: t_3 };
t_5 = k_strata_kernel_expr_eval_1a19cd7b_u(a2.clone(), x_4.clone());
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_6: Tstrata_types_Value;
v_6 = __f0;
r_27 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(v_6)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_7: Tstrata_types_EvalError;
let mut t_8: Tstd_Option_6699705b;
let mut r_26: Tstrata_types_Result_bfc7cff4;
v_7 = __f0;
t_8 = k_strata_kernel_rules_missing_error_4c4b271b_u(a2.clone(), x_4);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_9: Tstrata_types_ErrorKind;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_types_DomainError;
t_9 = k_strata_kernel_operations_Run_eval_edfa5f4e_u_k4302503c();
t_10 = k_strata_kernel_operations_Run_eval_edfa5f4e_u_ke025532a();
t_11 = a0.f_2.f_0.clone();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_eval_edfa5f4e_u_k407da1b8();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{a1.clone()});
t_16 = k_strata_kernel_operations_Run_eval_edfa5f4e_u_k57aaa578();
t_17 = __nm_cat(a1, &*{t_16});
t_18 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(a2);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_operations_Run_eval_edfa5f4e_u_k57aaa578();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_7);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_9, t_15, t_23);
r_26 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_24)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_25: Tstrata_types_DomainError;
v_25 = __f0;
r_26 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(v_25)) };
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

fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_k407da1b8__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_k407da1b8() -> Arc<String> { __nm_konst(3930901265245670188u64, "k_strata_kernel_operations_Run_eval_edfa5f4e_u_k407da1b8", k_strata_kernel_operations_Run_eval_edfa5f4e_u_k407da1b8__nm_init) }

fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_k4302503c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_k4302503c() -> Tstrata_types_ErrorKind { __nm_konst(5493787522570301835u64, "k_strata_kernel_operations_Run_eval_edfa5f4e_u_k4302503c", k_strata_kernel_operations_Run_eval_edfa5f4e_u_k4302503c__nm_init) }

fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_k57aaa578__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_k57aaa578() -> Arc<String> { __nm_konst(12367359397151138969u64, "k_strata_kernel_operations_Run_eval_edfa5f4e_u_k57aaa578", k_strata_kernel_operations_Run_eval_edfa5f4e_u_k57aaa578__nm_init) }

fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_ke025532a__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_eval_edfa5f4e_u_ke025532a() -> Arc<String> { __nm_konst(9387278279521207223u64, "k_strata_kernel_operations_Run_eval_edfa5f4e_u_ke025532a", k_strata_kernel_operations_Run_eval_edfa5f4e_u_ke025532a__nm_init) }

pub fn k_strata_kernel_operations_Run_fail_4990a0c0_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
return k_strata_kernel_operations_refusal_7ee76be5_u(a0.f_12, a1, a2, a3);
}

pub fn k_strata_kernel_operations_Run_ledger_stat_30f74622(mut a0: Tstrata_kernel_operations_Run) -> Tstrata_types_State {
let mut t_0: Tstrata_types_TenantId;
let mut t_1: Tstd_Option_6085bea9;
t_0 = a0.f_8.f_0.clone();
t_1 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0.f_8)) };
return Tstrata_types_State { f_0: t_0, f_1: t_1, f_2: a0.f_9 };
}

pub fn k_strata_kernel_operations_Run_lookup_53ff18c6(mut a0: Tstrata_kernel_operations_Run) -> Tstrata_kernel_rules_Lookup {
return Tstrata_kernel_rules_Lookup { f_0: a0.f_8, f_1: a0.f_9 };
}

pub fn k_strata_kernel_operations_Run_mark_change_f9b53b60_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_RecordId) -> Tstrata_kernel_operations_Run {
let mut t_2: Arc<dyn Fn(Tstrata_types_RecordId) -> u8>;
let mut t_3: u8;
let mut t_4: u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_RecordId) -> u8>;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut r_12: Tstrata_kernel_operations_Run;
t_2 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_RecordId| -> u8 { k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>) };
t_3 = k_std_array_any_f98cde7b_u(t_2, a0.f_13.clone());
t_4 = ((t_3) ^ (1u8));
t_7 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_RecordId| -> u8 { k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>) };
t_8 = k_std_array_any_f98cde7b_u(t_7, a0.f_14.clone());
t_9 = ((t_8) ^ (1u8));
t_10 = ((t_4) & (t_9));
if (t_10) != 0 {
let mut t_11: Arc<Vec<Tstrata_types_RecordId>>;
t_11 = { let mut __t = a0.f_14; let __v = a1; __nm_push("strata.kernel.operations.Run.mark_changed", &mut __t, __v); __t };
r_12 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: t_11, f_15: a0.f_15, f_16: a0.f_16 };
} else {
r_12 = a0;
}
return r_12;
}

pub fn k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_0(mut cp_1: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> u8 {
return k_strata_types_RecordId_eq_5262f089_u(a0, cp_1);
}

pub fn k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_5(mut cp_6: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> u8 {
return k_strata_types_RecordId_eq_5262f089_u(a0, cp_6);
}

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k017367aa__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k017367aa() -> Arc<String> { __nm_konst(13935469100103313093u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_k017367aa", k_strata_kernel_operations_Run_post_4eba9b3e_u_k017367aa__nm_init) }

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k6a0ee096__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k6a0ee096() -> Arc<String> { __nm_konst(13144178784765073107u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_k6a0ee096", k_strata_kernel_operations_Run_post_4eba9b3e_u_k6a0ee096__nm_init) }

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k8217b80e__nm_init() -> Arc<String> {
return Arc::new(String::from(", not an int"));
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k8217b80e() -> Arc<String> { __nm_konst(2754446029519500637u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_k8217b80e", k_strata_kernel_operations_Run_post_4eba9b3e_u_k8217b80e__nm_init) }

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k96edd67d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_k96edd67d() -> Tstrata_types_ErrorKind { __nm_konst(11448172035238539883u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_k96edd67d", k_strata_kernel_operations_Run_post_4eba9b3e_u_k96edd67d__nm_init) }

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kaa4332e7__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kaa4332e7() -> Arc<String> { __nm_konst(4217769235249032885u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_kaa4332e7", k_strata_kernel_operations_Run_post_4eba9b3e_u_kaa4332e7__nm_init) }

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kac71bbcc__nm_init() -> Arc<String> {
return Arc::new(String::from(".amount"));
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kac71bbcc() -> Arc<String> { __nm_konst(6487309749029355974u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_kac71bbcc", k_strata_kernel_operations_Run_post_4eba9b3e_u_kac71bbcc__nm_init) }

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kb85b200f__nm_init() -> Arc<String> {
return Arc::new(String::from("the amount of step "));
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kb85b200f() -> Arc<String> { __nm_konst(14230906817262624480u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_kb85b200f", k_strata_kernel_operations_Run_post_4eba9b3e_u_kb85b200f__nm_init) }

fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kc6d52499__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u_kc6d52499() -> Tstd_Option_dc91a3d8 { __nm_konst(8535425386507259057u64, "k_strata_kernel_operations_Run_post_4eba9b3e_u_kc6d52499", k_strata_kernel_operations_Run_post_4eba9b3e_u_kc6d52499__nm_init) }

pub fn k_strata_kernel_operations_Run_post_to_led_7da781ea_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_LedgerPostingRequest) -> Tstd_Tuple2_5c75fa23 {
let mut x_0: Tstrata_types_State;
let mut x_1: Tstrata_types_Result_e2eba7b7;
let mut r_7: Tstd_Tuple2_5c75fa23;
x_0 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
x_1 = k_strata_kernel_ledger_post_after_999b81e7_u(x_0, a0.f_10.clone(), a1, a0.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
let mut v_2: Tstrata_kernel_ledger_Posted;
let mut t_3: Tstrata_types_Result_bf6b37d9;
let mut t_4: Tstrata_kernel_operations_Run;
v_2 = __f0;
t_3 = k_strata_kernel_operations_Run_post_to_led_7da781ea_u_kf9d24943();
t_4 = k_strata_kernel_operations_Run_absorb_e6ffd4ab_u(a0, v_2);
r_7 = Tstd_Tuple2_5c75fa23 { f_0: t_3, f_1: t_4 };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
let mut v_5: Tstrata_types_DomainError;
let mut t_6: Tstrata_types_Result_bf6b37d9;
v_5 = __f0;
t_6 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_5)) };
r_7 = Tstd_Tuple2_5c75fa23 { f_0: t_6, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_operations_Run_post_to_led_7da781ea_u_kf9d24943__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_post_to_led_7da781ea_u_kf9d24943() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(2582540765247379912u64, "k_strata_kernel_operations_Run_post_to_led_7da781ea_u_kf9d24943", k_strata_kernel_operations_Run_post_to_led_7da781ea_u_kf9d24943__nm_init) }

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_TenantOperationPostingOwner) -> Tstrata_types_Result_3847f1f4 {
let mut r_54: Tstrata_types_Result_3847f1f4;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
let mut t_0: Tstrata_types_LedgerOwner;
t_0 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(a0.f_3)) };
r_54 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_0)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
let mut v_1: Tstrata_types_LedgerPoolName;
let mut t_2: Tstrata_types_LedgerOwner;
v_1 = __f0;
t_2 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_1)) };
r_54 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_2)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
let mut v_3: Tstrata_types_Expr;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_Result_bfc7cff4;
let mut r_53: Tstrata_types_Result_3847f1f4;
v_3 = __f0;
t_4 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k8dc0d9ee();
t_5 = __nm_cat(a1.clone(), &*{t_4});
t_6 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_5, v_3);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_7: Tstrata_types_Value;
let mut t_8: Tstd_Option_ac72a09a;
let mut r_51: Tstrata_types_Result_3847f1f4;
v_7 = __f0;
t_8 = k_strata_kernel_types_Value_as_str_0cf6370d(v_7.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_9: Tstrata_types_ErrorKind;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Tstrata_types_DomainError;
t_9 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k0e665324();
t_10 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k9046b0be();
t_11 = a0.f_2.f_0.clone();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k23e984bc();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{a1.clone()});
t_16 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k8dc0d9ee();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k27a27a25();
t_19 = __nm_cat(t_18, &*{a1});
t_20 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kadc568c9();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_types_Value_kind_9a8444fc(v_7);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k336cf0d2();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_9, t_17, t_25);
r_51 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(t_26)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_27: Arc<String>;
let mut t_28: Tstrata_types_Result_a974e693;
let mut r_50: Tstrata_types_Result_3847f1f4;
v_27 = __f0;
t_28 = k_strata_kernel_model_PrincipalId_new_005520f9(v_27.clone());
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
let mut v_29: Tstrata_types_PrincipalId;
let mut t_30: Tstrata_types_LedgerOwner;
v_29 = __f0;
t_30 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_29)) };
r_50 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_30)) };
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
let mut t_32: Tstrata_types_ErrorKind;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Tstrata_types_DomainError;
t_32 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k0e665324();
t_33 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k9046b0be();
t_34 = a0.f_2.f_0.clone();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k23e984bc();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = __nm_cat(t_37, &*{a1.clone()});
t_39 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k8dc0d9ee();
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k27a27a25();
t_42 = __nm_cat(t_41, &*{a1});
t_43 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k187c358e();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_debug_str_366768f8(v_27);
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kf76b40bf();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_32, t_40, t_48);
r_50 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(t_49)) };
}
_ => {
__nm_trap();
}
}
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
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_52: Tstrata_types_DomainError;
v_52 = __f0;
r_53 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(v_52)) };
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

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k0e665324__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k0e665324() -> Tstrata_types_ErrorKind { __nm_konst(15633896162779167740u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k0e665324", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k0e665324__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k187c358e__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k187c358e() -> Arc<String> { __nm_konst(6878916446892322094u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k187c358e", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k187c358e__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k23e984bc__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k23e984bc() -> Arc<String> { __nm_konst(2446298861632665556u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k23e984bc", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k23e984bc__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k27a27a25__nm_init() -> Arc<String> {
return Arc::new(String::from("the owner of step "));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k27a27a25() -> Arc<String> { __nm_konst(1050612156938729052u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k27a27a25", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k27a27a25__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k336cf0d2__nm_init() -> Arc<String> {
return Arc::new(String::from(" not a principal id"));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k336cf0d2() -> Arc<String> { __nm_konst(255575711090025445u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k336cf0d2", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k336cf0d2__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k8dc0d9ee__nm_init() -> Arc<String> {
return Arc::new(String::from(".owner"));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k8dc0d9ee() -> Arc<String> { __nm_konst(7603291114987524156u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k8dc0d9ee", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k8dc0d9ee__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k9046b0be__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k9046b0be() -> Arc<String> { __nm_konst(9544023231217256651u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k9046b0be", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_k9046b0be__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kadc568c9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kadc568c9() -> Arc<String> { __nm_konst(14326013727354735754u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kadc568c9", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kadc568c9__nm_init) }

fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kf76b40bf__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a principal id"));
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kf76b40bf() -> Arc<String> { __nm_konst(15405581822004656055u64, "k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kf76b40bf", k_strata_kernel_operations_Run_posting_own_66ce7d56_u_kf76b40bf__nm_init) }

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstd_Option_28e54c83) -> Tstrata_types_Result_3b9ac4ba {
let mut r_123: Tstrata_types_Result_3b9ac4ba;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_123 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k3bd252d8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Result_bfc7cff4;
let mut r_122: Tstrata_types_Result_3b9ac4ba;
v_0 = __f0;
t_1 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb5be37ff();
t_2 = __nm_cat(a1.clone(), &*{t_1});
t_3 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_2, v_0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_4: Tstrata_types_Value;
let mut r_120: Tstrata_types_Result_3b9ac4ba;
v_4 = __f0;
{ let __nm_s = v_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_120 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k3bd252d8();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_43: Arc<String>;
let mut t_44: Tstrata_types_Result_58c12546;
let mut r_62: Tstrata_types_Result_3b9ac4ba;
v_43 = __f0.clone();
t_44 = k_strata_kernel_model_LedgerScope_new_ffa48cef(v_43);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_58c12546::C0(__f0) => {
let mut v_45: Tstrata_types_LedgerScope;
let mut t_46: Tstd_Option_19a690c6;
v_45 = __f0;
t_46 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_45)) };
r_62 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C0(t_46)) };
}
__nm_Tstrata_types_Result_58c12546::C1(__f0) => {
let mut t_48: Tstrata_types_ErrorKind;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Tstrata_types_DomainError;
t_48 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k2f0b27c6();
t_49 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6fa43a1c();
t_50 = a0.f_2.f_0.clone();
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_ka7917e6b();
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = __nm_cat(t_53, &*{a1.clone()});
t_55 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb5be37ff();
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85599e96();
t_58 = __nm_cat(t_57, &*{a1});
t_59 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k047b9702();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_48, t_56, t_60);
r_62 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_62;
}
_ => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_DomainError;
t_6 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb8135723();
t_7 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6fa43a1c();
t_8 = a0.f_2.f_0.clone();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_ka7917e6b();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{a1.clone()});
t_13 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb5be37ff();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85599e96();
t_16 = __nm_cat(t_15, &*{a1});
t_17 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85ee6f7d();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6bb4f57b();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_6, t_14, t_22);
r_120 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_23)) };
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_121: Tstrata_types_DomainError;
v_121 = __f0;
r_122 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(v_121)) };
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
return r_123;
}

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k047b9702__nm_init() -> Arc<String> {
return Arc::new(String::from(" is longer than 128 characters"));
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k047b9702() -> Arc<String> { __nm_konst(8090218808094128874u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_k047b9702", k_strata_kernel_operations_Run_posting_sco_c0767987_u_k047b9702__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k2f0b27c6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k2f0b27c6() -> Tstrata_types_ErrorKind { __nm_konst(6341697461268029043u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_k2f0b27c6", k_strata_kernel_operations_Run_posting_sco_c0767987_u_k2f0b27c6__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k3bd252d8__nm_init() -> Tstrata_types_Result_3b9ac4ba {
let mut t_0: Tstd_Option_19a690c6;
t_0 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
return Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C0(t_0)) };
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k3bd252d8() -> Tstrata_types_Result_3b9ac4ba { __nm_konst(14104376874160151280u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_k3bd252d8", k_strata_kernel_operations_Run_posting_sco_c0767987_u_k3bd252d8__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6bb4f57b__nm_init() -> Arc<String> {
return Arc::new(String::from(", not text"));
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6bb4f57b() -> Arc<String> { __nm_konst(14943476708038164758u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6bb4f57b", k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6bb4f57b__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6fa43a1c__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6fa43a1c() -> Arc<String> { __nm_konst(13027615371023879538u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6fa43a1c", k_strata_kernel_operations_Run_posting_sco_c0767987_u_k6fa43a1c__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85599e96__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope of step "));
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85599e96() -> Arc<String> { __nm_konst(5031230300125007116u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85599e96", k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85599e96__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85ee6f7d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85ee6f7d() -> Arc<String> { __nm_konst(7430372295866240267u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85ee6f7d", k_strata_kernel_operations_Run_posting_sco_c0767987_u_k85ee6f7d__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_ka7917e6b__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_ka7917e6b() -> Arc<String> { __nm_konst(12122384045269610770u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_ka7917e6b", k_strata_kernel_operations_Run_posting_sco_c0767987_u_ka7917e6b__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb5be37ff__nm_init() -> Arc<String> {
return Arc::new(String::from(".scope"));
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb5be37ff() -> Arc<String> { __nm_konst(13015007298185382774u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb5be37ff", k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb5be37ff__nm_init) }

fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb8135723__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb8135723() -> Tstrata_types_ErrorKind { __nm_konst(5532244510585330219u64, "k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb8135723", k_strata_kernel_operations_Run_posting_sco_c0767987_u_kb8135723__nm_init) }

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_Action, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_5c75fa23 {
let mut x_0: Tstd_Tuple2_6f51de83;
let mut x_1: Arc<Vec<Tstd_Tuple2_33a57399>>;
let mut t_8: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>;
let mut x_9: u8;
let mut r_39: Tstd_Tuple2_5c75fa23;
x_0 = k_strata_kernel_definitions_operation_powe_04f6f68e(a0.f_1.clone());
x_1 = x_0.f_0;
t_8 = { let __c0 = a1.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_33a57399| -> u8 { k_strata_kernel_operations_Run_power_90ef96ec_u_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>) };
x_9 = k_std_array_any_91142356_u(t_8, x_1);
if (x_9) != 0 {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_Check;
let mut x_22: Arc<Vec<Tstrata_types_Check>>;
let mut t_23: Tstrata_types_Result_bf6b37d9;
let mut t_24: Tstrata_kernel_operations_Run;
t_10 = k_strata_kernel_operations_Run_power_90ef96ec_u_k8a3f8a00();
t_11 = a0.f_2.f_0.clone();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_power_90ef96ec_u_kbf19605a();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_debug_types_Action_c1269c7d(a1);
t_16 = k_strata_kernel_operations_Run_power_90ef96ec_u_k4840d1e1();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{a2.f_0});
t_19 = k_strata_kernel_operations_Run_power_90ef96ec_u_kdef22714();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_14, t_20);
x_22 = { let mut __t = a0.f_12; let __v = t_21; __nm_push("strata.kernel.operations.Run.power", &mut __t, __v); __t };
t_23 = k_strata_kernel_operations_Run_power_90ef96ec_u_ka020f6d4();
t_24 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: x_22, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
r_39 = Tstd_Tuple2_5c75fa23 { f_0: t_23, f_1: t_24 };
} else {
let mut t_25: Tstrata_types_ErrorKind;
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
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_DomainError;
let mut t_38: Tstrata_types_Result_bf6b37d9;
t_25 = k_strata_kernel_operations_Run_power_90ef96ec_u_kc786e239();
t_26 = k_strata_kernel_operations_Run_power_90ef96ec_u_k8a3f8a00();
t_27 = a0.f_2.f_0.clone();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_operations_Run_power_90ef96ec_u_kbf19605a();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_operations_Run_power_90ef96ec_u_k7f004b09();
t_32 = k_strata_kernel_debug_types_Action_c1269c7d(a1);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_operations_Run_power_90ef96ec_u_k6898bc71();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_cat(t_35, &*{a2.f_0});
t_37 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_25, t_30, t_36);
t_38 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_37)) };
r_39 = Tstd_Tuple2_5c75fa23 { f_0: t_38, f_1: a0 };
}
return r_39;
}

fn k_strata_kernel_operations_Run_power_90ef96ec_u_k4840d1e1__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_k4840d1e1() -> Arc<String> { __nm_konst(7560576051756813823u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_k4840d1e1", k_strata_kernel_operations_Run_power_90ef96ec_u_k4840d1e1__nm_init) }

fn k_strata_kernel_operations_Run_power_90ef96ec_u_k6898bc71__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_k6898bc71() -> Arc<String> { __nm_konst(16160368820255557028u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_k6898bc71", k_strata_kernel_operations_Run_power_90ef96ec_u_k6898bc71__nm_init) }

fn k_strata_kernel_operations_Run_power_90ef96ec_u_k7f004b09__nm_init() -> Arc<String> {
return Arc::new(String::from("the operation holds no power to "));
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_k7f004b09() -> Arc<String> { __nm_konst(8765509833672124371u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_k7f004b09", k_strata_kernel_operations_Run_power_90ef96ec_u_k7f004b09__nm_init) }

fn k_strata_kernel_operations_Run_power_90ef96ec_u_k8a3f8a00__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_k8a3f8a00() -> Arc<String> { __nm_konst(2745094882386567028u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_k8a3f8a00", k_strata_kernel_operations_Run_power_90ef96ec_u_k8a3f8a00__nm_init) }

fn k_strata_kernel_operations_Run_power_90ef96ec_u_ka020f6d4__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_ka020f6d4() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(18168880747181531772u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_ka020f6d4", k_strata_kernel_operations_Run_power_90ef96ec_u_ka020f6d4__nm_init) }

fn k_strata_kernel_operations_Run_power_90ef96ec_u_kbf19605a__nm_init() -> Arc<String> {
return Arc::new(String::from(":power"));
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_kbf19605a() -> Arc<String> { __nm_konst(1381259328743581270u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_kbf19605a", k_strata_kernel_operations_Run_power_90ef96ec_u_kbf19605a__nm_init) }

fn k_strata_kernel_operations_Run_power_90ef96ec_u_kc786e239__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_kc786e239() -> Tstrata_types_ErrorKind { __nm_konst(553751378349368676u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_kc786e239", k_strata_kernel_operations_Run_power_90ef96ec_u_kc786e239__nm_init) }

fn k_strata_kernel_operations_Run_power_90ef96ec_u_kdef22714__nm_init() -> Arc<String> {
return Arc::new(String::from(", a power of the operation that its definer held"));
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_kdef22714() -> Arc<String> { __nm_konst(2680694376257853362u64, "k_strata_kernel_operations_Run_power_90ef96ec_u_kdef22714", k_strata_kernel_operations_Run_power_90ef96ec_u_kdef22714__nm_init) }

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_l_2(mut cp_3: Tstrata_types_Action, mut cp_5: Tstrata_types_ObjectTypeId, mut a0: Tstd_Tuple2_33a57399) -> u8 {
let mut t_4: u8;
let mut t_6: Tstrata_types_Resource;
let mut t_7: u8;
t_4 = k_strata_types_Action_eq_8bce0108_u(a0.f_0, cp_3);
t_6 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_5)) };
t_7 = k_strata_types_Resource_eq_ea274497_u(a0.f_1, t_6);
return ((t_4) & (t_7));
}

pub fn k_strata_kernel_operations_Run_put_8238810d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_Record) -> Tstrata_kernel_operations_Run {
let mut t_0: Tstrata_types_TenantId;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_StateRevision;
let mut t_3: u64;
let mut t_4: u64;
let mut t_5: Tstrata_types_TenantSchema;
let mut t_6: Tstd_Map_b4c7e4e8;
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_8: Tstd_Map_4bb70482;
let mut t_9: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Map_4bb70482;
let mut t_12: Tstd_Map_b6bfd7da;
let mut t_13: Tstd_Map_b6bfd7da;
let mut t_14: Tstd_Map_b6bfd7da;
let mut t_15: Tstd_Map_4bb70482;
let mut t_16: Tstd_Option_f1560149;
let mut t_17: Tstd_Option_7f437f1b;
let mut t_18: Tstd_Option_ac97cff9;
let mut t_19: Tstrata_types_TenantState;
let mut r_24: Tstrata_types_Coverage;
t_0 = a0.f_8.f_0.clone();
t_1 = a0.f_8.f_1.clone();
t_2 = a0.f_8.f_2.clone();
t_3 = a0.f_8.f_3.clone();
t_4 = a0.f_8.f_4.clone();
t_5 = a0.f_8.f_5.clone();
t_6 = a0.f_8.f_6.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_8 = a0.f_8.f_7.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = a0.f_8.f_7.clone();
t_12 = k_std_map_empty_cca1c725();
t_13 = k_std_map_get_or_e41e729c_u(t_10, t_11, a1.f_1.clone(), t_12);
t_14 = k_std_map_insert_7a9d6b06_u(t_9, t_13, a1.f_0.clone(), a1.clone());
t_15 = k_std_map_insert_f262bfb6_u(t_7, t_8, a1.f_1.clone(), t_14);
t_16 = a0.f_8.f_8.clone();
t_17 = a0.f_8.f_9.clone();
t_18 = a0.f_8.f_10;
t_19 = Tstrata_types_TenantState { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_15, f_8: t_16, f_9: t_17, f_10: t_18 };
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Coverage::C0 => {
r_24 = k_strata_kernel_operations_Run_put_8238810d_u_k5c76f53b();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
let mut v_20: Tstd_Set_434a496e;
let mut t_21: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_22: Tstrata_types_StateNeed;
let mut t_23: Tstd_Set_434a496e;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_22 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(a1.f_1, a1.f_0)) };
t_23 = k_std_set_insert_cc1161f9_u(t_21, v_20, t_22);
r_24 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: t_19, f_9: r_24, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
}

fn k_strata_kernel_operations_Run_put_8238810d_u_k5c76f53b__nm_init() -> Tstrata_types_Coverage {
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}

pub fn k_strata_kernel_operations_Run_put_8238810d_u_k5c76f53b() -> Tstrata_types_Coverage { __nm_konst(11603989455575821583u64, "k_strata_kernel_operations_Run_put_8238810d_u_k5c76f53b", k_strata_kernel_operations_Run_put_8238810d_u_k5c76f53b__nm_init) }

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_e830d00b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_Result_bfc7cff4;
let mut r_126: Tstrata_types_Result_e830d00b;
t_0 = k_strata_kernel_operations_Run_reference_t_44b88126_u_kd27c48fc();
t_1 = __nm_cat(a1.clone(), &*{t_0});
t_2 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_1, a2);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_3: Tstrata_types_Value;
let mut r_124: Tstrata_types_Result_e830d00b;
v_3 = __f0;
{ let __nm_s = v_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_60: Arc<String>;
let mut t_61: Big;
let mut t_62: Big;
let mut t_63: u8;
let mut r_82: Tstrata_types_Result_e830d00b;
v_60 = __f0.clone();
t_61 = Big::S(0i64);
t_62 = __nm_bofu(((__nm_sblen(&*{v_60.clone()})) as u128));
t_63 = __nm_blt(t_61, t_62);
if (t_63) != 0 {
r_82 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_60)) };
} else {
let mut t_64: Tstrata_types_ErrorKind;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Tstrata_types_DomainError;
t_64 = k_strata_kernel_operations_Run_reference_t_44b88126_u_ka663581f();
t_65 = k_strata_kernel_operations_Run_reference_t_44b88126_u_kb71e21b0();
t_66 = a0.f_2.f_0.clone();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_operations_Run_reference_t_44b88126_u_kae626a2c();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = __nm_cat(t_69, &*{a1.clone()});
t_71 = k_strata_kernel_operations_Run_reference_t_44b88126_u_kd27c48fc();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_operations_Run_reference_t_44b88126_u_ka17bbf90();
t_74 = __nm_cat(t_73, &*{a1});
t_75 = k_strata_kernel_operations_Run_reference_t_44b88126_u_k23fb87c4();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_operations_Run_reference_t_44b88126_u_k2a036e6a();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_64, t_72, t_80);
r_82 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_81)) };
}
r_124 = r_82;
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_102: Tstrata_types_RecordId;
let mut t_103: Big;
let mut t_104: Arc<String>;
v_102 = __f0.clone();
t_103 = __nm_bofu(((v_102.f_0) as u128));
t_104 = __nm_bdec(t_103);
r_124 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_104)) };
}
_ => {
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
t_4 = k_strata_kernel_operations_Run_reference_t_44b88126_u_ka663581f();
t_5 = k_strata_kernel_operations_Run_reference_t_44b88126_u_kb71e21b0();
t_6 = a0.f_2.f_0.clone();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_operations_Run_reference_t_44b88126_u_kae626a2c();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = __nm_cat(t_9, &*{a1.clone()});
t_11 = k_strata_kernel_operations_Run_reference_t_44b88126_u_kd27c48fc();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_reference_t_44b88126_u_ka17bbf90();
t_14 = __nm_cat(t_13, &*{a1});
t_15 = k_strata_kernel_operations_Run_reference_t_44b88126_u_k23fb87c4();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_operations_Run_reference_t_44b88126_u_k2a036e6a();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_4, t_12, t_20);
r_124 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_21)) };
}
}
}
r_126 = r_124;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_125: Tstrata_types_DomainError;
v_125 = __f0;
r_126 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_125)) };
}
_ => {
__nm_trap();
}
}
}
return r_126;
}

fn k_strata_kernel_operations_Run_reference_t_44b88126_u_k23fb87c4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u_k23fb87c4() -> Arc<String> { __nm_konst(5441926032286284419u64, "k_strata_kernel_operations_Run_reference_t_44b88126_u_k23fb87c4", k_strata_kernel_operations_Run_reference_t_44b88126_u_k23fb87c4__nm_init) }

fn k_strata_kernel_operations_Run_reference_t_44b88126_u_k2a036e6a__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a record or text"));
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u_k2a036e6a() -> Arc<String> { __nm_konst(6175193602339864309u64, "k_strata_kernel_operations_Run_reference_t_44b88126_u_k2a036e6a", k_strata_kernel_operations_Run_reference_t_44b88126_u_k2a036e6a__nm_init) }

fn k_strata_kernel_operations_Run_reference_t_44b88126_u_ka17bbf90__nm_init() -> Arc<String> {
return Arc::new(String::from("the reference of step "));
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u_ka17bbf90() -> Arc<String> { __nm_konst(16460295355272504256u64, "k_strata_kernel_operations_Run_reference_t_44b88126_u_ka17bbf90", k_strata_kernel_operations_Run_reference_t_44b88126_u_ka17bbf90__nm_init) }

fn k_strata_kernel_operations_Run_reference_t_44b88126_u_ka663581f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u_ka663581f() -> Tstrata_types_ErrorKind { __nm_konst(7403306529309505362u64, "k_strata_kernel_operations_Run_reference_t_44b88126_u_ka663581f", k_strata_kernel_operations_Run_reference_t_44b88126_u_ka663581f__nm_init) }

fn k_strata_kernel_operations_Run_reference_t_44b88126_u_kae626a2c__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u_kae626a2c() -> Arc<String> { __nm_konst(1998653730555260548u64, "k_strata_kernel_operations_Run_reference_t_44b88126_u_kae626a2c", k_strata_kernel_operations_Run_reference_t_44b88126_u_kae626a2c__nm_init) }

fn k_strata_kernel_operations_Run_reference_t_44b88126_u_kb71e21b0__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u_kb71e21b0() -> Arc<String> { __nm_konst(13894628477404869757u64, "k_strata_kernel_operations_Run_reference_t_44b88126_u_kb71e21b0", k_strata_kernel_operations_Run_reference_t_44b88126_u_kb71e21b0__nm_init) }

fn k_strata_kernel_operations_Run_reference_t_44b88126_u_kd27c48fc__nm_init() -> Arc<String> {
return Arc::new(String::from(".reference"));
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u_kd27c48fc() -> Arc<String> { __nm_konst(14108199514349900052u64, "k_strata_kernel_operations_Run_reference_t_44b88126_u_kd27c48fc", k_strata_kernel_operations_Run_reference_t_44b88126_u_kd27c48fc__nm_init) }

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_70d4b894 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_Result_bfc7cff4;
let mut r_120: Tstrata_types_Result_70d4b894;
t_0 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc0a3ac97();
t_1 = __nm_cat(a1.clone(), &*{t_0});
t_2 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_1, a2);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_3: Tstrata_types_Value;
let mut r_118: Tstrata_types_Result_70d4b894;
v_3 = __f0;
{ let __nm_s = v_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_98: Tstrata_types_RecordId;
v_98 = __f0.clone();
r_118 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C0(v_98)) };
}
_ => {
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
t_4 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_ka27e742a();
t_5 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_kd4acbbf3();
t_6 = a0.f_2.f_0.clone();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_k16abfa65();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = __nm_cat(t_9, &*{a1.clone()});
t_11 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc0a3ac97();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc7c78690();
t_14 = __nm_cat(t_13, &*{a1});
t_15 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_k30e02596();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_operations_Run_target_c1d0b2cc_u_k3f01fb1a();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_4, t_12, t_20);
r_118 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(t_21)) };
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_119: Tstrata_types_DomainError;
v_119 = __f0;
r_120 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
return r_120;
}

fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_k16abfa65__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_k16abfa65() -> Arc<String> { __nm_konst(17748181471784426827u64, "k_strata_kernel_operations_Run_target_c1d0b2cc_u_k16abfa65", k_strata_kernel_operations_Run_target_c1d0b2cc_u_k16abfa65__nm_init) }

fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_k30e02596__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_k30e02596() -> Arc<String> { __nm_konst(1457327281540196592u64, "k_strata_kernel_operations_Run_target_c1d0b2cc_u_k30e02596", k_strata_kernel_operations_Run_target_c1d0b2cc_u_k30e02596__nm_init) }

fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_k3f01fb1a__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a reference"));
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_k3f01fb1a() -> Arc<String> { __nm_konst(8479609063053345015u64, "k_strata_kernel_operations_Run_target_c1d0b2cc_u_k3f01fb1a", k_strata_kernel_operations_Run_target_c1d0b2cc_u_k3f01fb1a__nm_init) }

fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_ka27e742a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_ka27e742a() -> Tstrata_types_ErrorKind { __nm_konst(965759018450881383u64, "k_strata_kernel_operations_Run_target_c1d0b2cc_u_ka27e742a", k_strata_kernel_operations_Run_target_c1d0b2cc_u_ka27e742a__nm_init) }

fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc0a3ac97__nm_init() -> Arc<String> {
return Arc::new(String::from(".record"));
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc0a3ac97() -> Arc<String> { __nm_konst(172374357073998669u64, "k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc0a3ac97", k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc0a3ac97__nm_init) }

fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc7c78690__nm_init() -> Arc<String> {
return Arc::new(String::from("the record of step "));
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc7c78690() -> Arc<String> { __nm_konst(6190402926946948093u64, "k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc7c78690", k_strata_kernel_operations_Run_target_c1d0b2cc_u_kc7c78690__nm_init) }

fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_kd4acbbf3__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u_kd4acbbf3() -> Arc<String> { __nm_konst(17457803789695391195u64, "k_strata_kernel_operations_Run_target_c1d0b2cc_u_kd4acbbf3", k_strata_kernel_operations_Run_target_c1d0b2cc_u_kd4acbbf3__nm_init) }

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Tstd_Map_43abfc77) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstd_Tuple2_5c75fa23;
let mut r_253: Tstd_Tuple2_5c75fa23;
t_0 = k_strata_kernel_operations_Run_update_52cb69fd_u_kab989f5c();
t_1 = k_strata_kernel_operations_Run_power_90ef96ec_u(a0, t_0, a2.clone());
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_253 = k_strata_kernel_operations_Run_update_52cb69fd_u_o0(t_1, a2, a1, a3, a4);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_251: Tstrata_types_DomainError;
let mut t_252: Tstrata_types_Result_bf6b37d9;
v_251 = __f0.clone();
t_252 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_251)) };
r_253 = Tstd_Tuple2_5c75fa23 { f_0: t_252, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_253;
}

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k07359e2e__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k07359e2e() -> Arc<String> { __nm_konst(10185467541885340414u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k07359e2e", k_strata_kernel_operations_Run_update_52cb69fd_u_k07359e2e__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k1964a46b__nm_init() -> Arc<String> {
return Arc::new(String::from(", as the operation; the guard is not asked of the invoker"));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k1964a46b() -> Arc<String> { __nm_konst(3131738063767103094u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k1964a46b", k_strata_kernel_operations_Run_update_52cb69fd_u_k1964a46b__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k1c1524a5__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k1c1524a5() -> Tstd_Option_ccceeea5 { __nm_konst(8226274951511632281u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k1c1524a5", k_strata_kernel_operations_Run_update_52cb69fd_u_k1c1524a5__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k1d9a5cea__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k1d9a5cea() -> Tstrata_types_ErrorKind { __nm_konst(15971232902734141403u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k1d9a5cea", k_strata_kernel_operations_Run_update_52cb69fd_u_k1d9a5cea__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k3d76acf1__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k3d76acf1() -> Tstrata_types_ErrorKind { __nm_konst(4563756777700173321u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k3d76acf1", k_strata_kernel_operations_Run_update_52cb69fd_u_k3d76acf1__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(352321256120278327u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e", k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k4f994b56__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow:"));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k4f994b56() -> Arc<String> { __nm_konst(2572454555644224539u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k4f994b56", k_strata_kernel_operations_Run_update_52cb69fd_u_k4f994b56__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k533e7785__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k533e7785() -> Arc<String> { __nm_konst(11186308962648262567u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k533e7785", k_strata_kernel_operations_Run_update_52cb69fd_u_k533e7785__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k55445fec__nm_init() -> Tstd_Option_f2911ac7 {
return Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C0) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k55445fec() -> Tstd_Option_f2911ac7 { __nm_konst(11243038659776191518u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k55445fec", k_strata_kernel_operations_Run_update_52cb69fd_u_k55445fec__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k6b026d73__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k6b026d73() -> Tstrata_types_ErrorKind { __nm_konst(18068659695632539972u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k6b026d73", k_strata_kernel_operations_Run_update_52cb69fd_u_k6b026d73__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k6ce1c71f__nm_init() -> Arc<String> {
return Arc::new(String::from(".record"));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k6ce1c71f() -> Arc<String> { __nm_konst(371240409656971629u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k6ce1c71f", k_strata_kernel_operations_Run_update_52cb69fd_u_k6ce1c71f__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k7903a2e4__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k7903a2e4() -> Arc<String> { __nm_konst(12207005700469671188u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k7903a2e4", k_strata_kernel_operations_Run_update_52cb69fd_u_k7903a2e4__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k7cd4e027__nm_init() -> Arc<String> {
return Arc::new(String::from("no transition from "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k7cd4e027() -> Arc<String> { __nm_konst(2895293674374861796u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k7cd4e027", k_strata_kernel_operations_Run_update_52cb69fd_u_k7cd4e027__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k981f6495__nm_init() -> Tstrata_types_Result_b424fc29 {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_dbd99d95>::new());
return Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C0(t_0)) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k981f6495() -> Tstrata_types_Result_b424fc29 { __nm_konst(150189724248088278u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k981f6495", k_strata_kernel_operations_Run_update_52cb69fd_u_k981f6495__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_k9e412ef0__nm_init() -> Arc<String> {
return Arc::new(String::from(": set "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_k9e412ef0() -> Arc<String> { __nm_konst(13024881089295894460u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_k9e412ef0", k_strata_kernel_operations_Run_update_52cb69fd_u_k9e412ef0__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_kab989f5c__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_kab989f5c() -> Tstrata_types_Action { __nm_konst(14606479502547643016u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_kab989f5c", k_strata_kernel_operations_Run_update_52cb69fd_u_kab989f5c__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_kb714162d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_kb714162d() -> Tstrata_types_ErrorKind { __nm_konst(14790139332172176333u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_kb714162d", k_strata_kernel_operations_Run_update_52cb69fd_u_kb714162d__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_kb861e52b__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_kb861e52b() -> Arc<String> { __nm_konst(10736324357968009848u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_kb861e52b", k_strata_kernel_operations_Run_update_52cb69fd_u_kb861e52b__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_kd000bcf6__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_kd000bcf6() -> Arc<String> { __nm_konst(6955545927102859567u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_kd000bcf6", k_strata_kernel_operations_Run_update_52cb69fd_u_kd000bcf6__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_ke5711f66__nm_init() -> Arc<String> {
return Arc::new(String::from(" -> "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_ke5711f66() -> Arc<String> { __nm_konst(3544938512476473272u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_ke5711f66", k_strata_kernel_operations_Run_update_52cb69fd_u_ke5711f66__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c() -> Arc<String> { __nm_konst(13072393540287128163u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c", k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_kf75658dc__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_kf75658dc() -> Arc<String> { __nm_konst(18057428050238385651u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_kf75658dc", k_strata_kernel_operations_Run_update_52cb69fd_u_kf75658dc__nm_init) }

fn k_strata_kernel_operations_Run_update_52cb69fd_u_kfcdc34ef__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_kfcdc34ef() -> Arc<String> { __nm_konst(8803787332403204784u64, "k_strata_kernel_operations_Run_update_52cb69fd_u_kfcdc34ef", k_strata_kernel_operations_Run_update_52cb69fd_u_kfcdc34ef__nm_init) }

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o0(mut t_1: Tstd_Tuple2_5c75fa23, mut a2: Tstrata_types_ObjectTypeId, mut a1: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Tstd_Map_43abfc77) -> Tstd_Tuple2_5c75fa23 {
let mut t_3: Tstrata_types_TenantState;
let mut x_4: Tstrata_types_TenantSchema;
let mut x_5: Tstd_Map_8000f1a8;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: Tstd_Option_c840c1c2;
let mut r_250: Tstd_Tuple2_5c75fa23;
let mut r_253: Tstd_Tuple2_5c75fa23;
t_3 = t_1.f_1.f_8.clone();
x_4 = t_3.f_5;
x_5 = x_4.f_1.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_72d7be2b_u(t_6, x_5, a2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_250 = k_strata_kernel_operations_Run_update_52cb69fd_u_o1(t_1, a1, a2);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_19: Tstrata_types_ObjectTypeDef;
v_19 = __f0;
r_250 = k_strata_kernel_operations_Run_update_52cb69fd_u_o2(t_1, a1, a3, a2, a4, x_4, v_19);
}
_ => {
__nm_trap();
}
}
}
r_253 = r_250;
return r_253;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o1(mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_5c75fa23 {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_TenantOperationId;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_DomainError;
let mut t_18: Tstrata_types_Result_bf6b37d9;
let mut r_250: Tstd_Tuple2_5c75fa23;
t_8 = k_strata_kernel_operations_Run_update_52cb69fd_u_k3d76acf1();
t_9 = k_strata_kernel_operations_Run_update_52cb69fd_u_kd000bcf6();
t_10 = t_1.f_1.f_2.clone();
t_11 = __nm_cat(t_9, &*{t_10.f_0});
t_12 = k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{a1});
t_15 = k_strata_kernel_operations_Run_update_52cb69fd_u_kf75658dc();
t_16 = __nm_cat(t_15, &*{a2.f_0});
t_17 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_1.f_1.clone(), t_8, t_14, t_16);
t_18 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_17)) };
r_250 = Tstd_Tuple2_5c75fa23 { f_0: t_18, f_1: t_1.f_1 };
return r_250;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o10(mut t_79: Tstrata_types_WorkflowDef, mut x_84: Tstrata_types_Value, mut x_85: Tstrata_types_Value, mut t_78: Tstd_Tuple3_7bf338f9, mut v_47: Tstrata_types_Record, mut x_21: Tstrata_types_Timestamp, mut x_23: Tstrata_types_Principal) -> Tstd_Tuple3_7bf338f9 {
let mut t_88: Tstd_Option_f2911ac7;
let mut t_89: Tstd_Option_f2911ac7;
let mut t_91: u64;
let mut t_92: u64;
let mut r_201: Tstd_Tuple3_7bf338f9;
let mut r_202: Tstd_Tuple3_7bf338f9;
t_88 = k_strata_kernel_operations_Run_update_52cb69fd_u_k55445fec();
t_89 = t_88;
t_91 = 0u64;
t_92 = (t_79.f_4.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.operations.Run.update");
let mut t_90: Tstrata_types_WorkflowTransition;
let mut r_105: Tstd_Option_f2911ac7;
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = t_79.f_4[__nm_ix(t_91)].clone();
{ let __nm_s = t_89.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
r_105 = k_strata_kernel_operations_Run_update_52cb69fd_u_o11(t_90, x_84.clone(), x_85.clone());
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
r_105 = t_89;
}
_ => {
__nm_trap();
}
}
}
t_89 = r_105;
t_91 = (t_91).wrapping_add(1u64);
}
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2911ac7::C0 => {
r_201 = k_strata_kernel_operations_Run_update_52cb69fd_u_o12(t_79, x_84, x_85, t_78);
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
let mut v_119: Tstrata_types_WorkflowTransition;
v_119 = __f0;
r_201 = k_strata_kernel_operations_Run_update_52cb69fd_u_o13(v_47, t_78, x_21, x_23, v_119, t_79);
}
_ => {
__nm_trap();
}
}
}
r_202 = r_201;
return r_202;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o11(mut t_90: Tstrata_types_WorkflowTransition, mut x_84: Tstrata_types_Value, mut x_85: Tstrata_types_Value) -> Tstd_Option_f2911ac7 {
let mut t_94: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>;
let mut t_95: Tstd_Option_ac72a09a;
let mut t_96: Tstd_Option_ac72a09a;
let mut t_97: u8;
let mut t_98: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>;
let mut t_99: Tstd_Option_ac72a09a;
let mut t_100: Tstd_Option_ac72a09a;
let mut t_101: u8;
let mut t_102: u8;
let mut r_103: Tstd_Option_f2911ac7;
let mut r_105: Tstd_Option_f2911ac7;
t_94 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_95 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_90.f_1.clone())) };
t_96 = k_strata_kernel_types_Value_as_str_0cf6370d(x_84);
t_97 = k_std_Option_eq_63c8ca36_u(t_94, t_95, t_96);
t_98 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_99 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_90.f_2.clone())) };
t_100 = k_strata_kernel_types_Value_as_str_0cf6370d(x_85);
t_101 = k_std_Option_eq_63c8ca36_u(t_98, t_99, t_100);
t_102 = ((t_97) & (t_101));
if (t_102) != 0 {
r_103 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(t_90)) };
} else {
r_103 = k_strata_kernel_operations_Run_update_52cb69fd_u_k55445fec();
}
r_105 = r_103;
return r_105;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o12(mut t_79: Tstrata_types_WorkflowDef, mut x_84: Tstrata_types_Value, mut x_85: Tstrata_types_Value, mut t_78: Tstd_Tuple3_7bf338f9) -> Tstd_Tuple3_7bf338f9 {
let mut t_106: Tstrata_types_ErrorKind;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Tstrata_types_DomainError;
let mut t_118: Tstrata_types_Result_bf6b37d9;
let mut r_201: Tstd_Tuple3_7bf338f9;
t_106 = k_strata_kernel_operations_Run_update_52cb69fd_u_kb714162d();
t_107 = k_strata_kernel_operations_Run_update_52cb69fd_u_k4f994b56();
t_108 = t_79.f_0.f_0;
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = k_strata_kernel_operations_Run_update_52cb69fd_u_k7cd4e027();
t_111 = k_strata_kernel_debug_types_Value_e585e563(x_84);
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = k_strata_kernel_operations_Run_update_52cb69fd_u_k533e7785();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_debug_types_Value_e585e563(x_85);
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_78.f_1.clone(), t_106, t_109, t_116);
t_118 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_117)) };
r_201 = Tstd_Tuple3_7bf338f9 { f_0: t_118, f_1: t_78.f_1, f_2: t_78.f_2 };
return r_201;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o13(mut v_47: Tstrata_types_Record, mut t_78: Tstd_Tuple3_7bf338f9, mut x_21: Tstrata_types_Timestamp, mut x_23: Tstrata_types_Principal, mut v_119: Tstrata_types_WorkflowTransition, mut t_79: Tstrata_types_WorkflowDef) -> Tstd_Tuple3_7bf338f9 {
let mut t_120: Tstd_Option_f8e46209;
let mut t_121: Tstd_Option_f8e46209;
let mut t_122: Tstd_Option_f8e46209;
let mut t_123: Tstd_Map_7ba94ddd;
let mut t_124: Tstd_Set_a4e5261e;
let mut t_125: Tstrata_kernel_rules_Lookup;
let mut t_126: Tstd_Option_af2ab5ca;
let mut x_127: Tstrata_kernel_expr_Env;
let mut t_128: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_129: Tstrata_types_Result_b424fc29;
let mut t_130: Tstrata_types_Result_b424fc29;
let mut t_132: u64;
let mut t_133: u64;
let mut r_200: Tstd_Tuple3_7bf338f9;
let mut r_201: Tstd_Tuple3_7bf338f9;
t_120 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_47.clone())) };
t_121 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_47)) };
t_122 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_78.f_2.clone())) };
t_123 = k_std_map_empty_a5915e25();
t_124 = t_78.f_1.f_5.clone();
t_125 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_78.f_1.clone());
t_126 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_125)) };
x_127 = Tstrata_kernel_expr_Env { f_0: t_120, f_1: t_121, f_2: t_122, f_3: t_123, f_4: x_21, f_5: x_23, f_6: t_124, f_7: t_126 };
t_128 = k_std_map_entries_72a575c4(v_119.f_4);
t_129 = k_strata_kernel_operations_Run_update_52cb69fd_u_k981f6495();
t_130 = t_129;
t_132 = 0u64;
t_133 = (t_128.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.operations.Run.update");
let mut t_131: Tstd_Tuple2_a2ca5eaf;
let mut r_162: Tstrata_types_Result_b424fc29;
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = t_128[__nm_ix(t_132)].clone();
{ let __nm_s = t_130.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b424fc29::C0(__f0) => {
let mut v_135: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_136: Tstrata_types_Result_862bda5f;
let mut r_160: Tstrata_types_Result_b424fc29;
v_135 = __f0.clone();
t_136 = k_strata_kernel_expr_eval_1a19cd7b_u(t_131.f_1.clone(), x_127.clone());
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_137: Tstrata_types_Value;
let mut t_138: Tstd_Tuple2_dbd99d95;
let mut t_139: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
v_137 = __f0;
t_138 = Tstd_Tuple2_dbd99d95 { f_0: t_131.f_0, f_1: v_137 };
t_139 = { let mut __t = v_135; let __v = t_138; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
r_160 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C0(t_139)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_140: Tstrata_types_EvalError;
let mut t_141: Tstd_Option_6699705b;
let mut r_159: Tstrata_types_Result_b424fc29;
v_140 = __f0;
t_141 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_131.f_1, x_127.clone());
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_142: Tstrata_types_ErrorKind;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Tstrata_types_DomainError;
t_142 = k_strata_kernel_operations_Run_update_52cb69fd_u_k1d9a5cea();
t_143 = k_strata_kernel_operations_Run_update_52cb69fd_u_k4f994b56();
t_144 = t_79.f_0.f_0.clone();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = __nm_cat(t_147, &*{v_119.f_0.clone()});
t_149 = k_strata_kernel_operations_Run_update_52cb69fd_u_k9e412ef0();
t_150 = __nm_cat(v_119.f_0.clone(), &*{t_149});
t_151 = t_131.f_0.f_0;
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = k_strata_kernel_operations_Run_update_52cb69fd_u_kb861e52b();
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_140);
t_156 = __nm_cat(t_154, &*{t_155});
t_157 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_78.f_1.clone(), t_142, t_148, t_156);
r_159 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(t_157)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_158: Tstrata_types_DomainError;
v_158 = __f0;
r_159 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(v_158)) };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
r_162 = r_160;
}
__nm_Tstrata_types_Result_b424fc29::C1(__f0) => {
r_162 = t_130;
}
_ => {
__nm_trap();
}
}
}
t_130 = r_162;
t_132 = (t_132).wrapping_add(1u64);
}
{ let __nm_s = t_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b424fc29::C0(__f0) => {
let mut v_163: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_164: Tstd_Map_53439446;
let mut t_165: Tstd_Map_53439446;
let mut t_167: u64;
let mut t_168: u64;
let mut x_174: Tstd_Map_53439446;
let mut t_175: Tstrata_types_RecordId;
let mut t_176: Tstrata_types_ObjectTypeId;
let mut t_177: u64;
let mut t_178: Tstd_Option_1e1b3699;
let mut t_179: Tstrata_types_Timestamp;
let mut t_180: Tstrata_types_Timestamp;
let mut x_181: Tstrata_types_Record;
let mut t_182: Arc<Vec<Tstrata_types_Check>>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Tstrata_types_Check;
let mut t_195: Arc<Vec<Tstrata_types_Check>>;
let mut x_196: Tstrata_kernel_operations_Run;
let mut t_197: Tstrata_types_Result_bf6b37d9;
v_163 = __f0;
t_164 = t_78.f_2.f_6.clone();
t_165 = t_164;
t_167 = 0u64;
t_168 = (v_163.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.operations.Run.update");
let mut t_166: Tstd_Tuple2_dbd99d95;
let mut t_170: u8;
let mut r_173: Tstd_Map_53439446;
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = v_163[__nm_ix(t_167)].clone();
t_170 = k_strata_kernel_types_Value_is_null_1f043704(t_166.f_1.clone());
if (t_170) != 0 {
let mut t_171: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_171 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_173 = k_std_map_remove_2e3a8cee_u(t_171, t_165, t_166.f_0);
} else {
let mut t_172: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_172 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_173 = k_std_map_insert_a112722b_u(t_172, t_165, t_166.f_0, t_166.f_1);
}
t_165 = r_173;
t_167 = (t_167).wrapping_add(1u64);
}
x_174 = t_165;
t_175 = t_78.f_2.f_0.clone();
t_176 = t_78.f_2.f_1.clone();
t_177 = t_78.f_2.f_2.clone();
t_178 = t_78.f_2.f_3.clone();
t_179 = t_78.f_2.f_4.clone();
t_180 = t_78.f_2.f_5;
x_181 = Tstrata_types_Record { f_0: t_175, f_1: t_176, f_2: t_177, f_3: t_178, f_4: t_179, f_5: t_180, f_6: x_174 };
t_182 = t_78.f_1.f_12.clone();
t_183 = k_strata_kernel_operations_Run_update_52cb69fd_u_k4f994b56();
t_184 = t_79.f_0.f_0;
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c();
t_187 = __nm_cat(t_185, &*{t_186});
t_188 = __nm_cat(t_187, &*{v_119.f_0});
t_189 = k_strata_kernel_operations_Run_update_52cb69fd_u_ke5711f66();
t_190 = __nm_cat(v_119.f_1, &*{t_189});
t_191 = __nm_cat(t_190, &*{v_119.f_2});
t_192 = k_strata_kernel_operations_Run_update_52cb69fd_u_k1964a46b();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_188, t_193);
t_195 = { let mut __t = t_182; let __v = t_194; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
x_196 = Tstrata_kernel_operations_Run { f_12: t_195, ..t_78.f_1 };
t_197 = k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e();
r_200 = Tstd_Tuple3_7bf338f9 { f_0: t_197, f_1: x_196, f_2: x_181 };
}
__nm_Tstrata_types_Result_b424fc29::C1(__f0) => {
let mut v_198: Tstrata_types_DomainError;
let mut t_199: Tstrata_types_Result_bf6b37d9;
v_198 = __f0;
t_199 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_198)) };
r_200 = Tstd_Tuple3_7bf338f9 { f_0: t_199, f_1: t_78.f_1, f_2: t_78.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_201 = r_200;
return r_201;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o14(mut t_78: Tstd_Tuple3_7bf338f9, mut v_19: Tstrata_types_ObjectTypeDef, mut v_47: Tstrata_types_Record, mut x_4: Tstrata_types_TenantSchema, mut x_23: Tstrata_types_Principal, mut x_21: Tstrata_types_Timestamp, mut v_25: Tstrata_types_RecordId) -> Tstd_Tuple2_5c75fa23 {
let mut t_206: Tstrata_types_RecordId;
let mut t_207: Tstrata_types_ObjectTypeId;
let mut t_208: u64;
let mut t_209: Tstd_Option_1e1b3699;
let mut t_210: Tstrata_types_Timestamp;
let mut t_211: Tstrata_types_Timestamp;
let mut t_212: Tstd_Map_53439446;
let mut t_213: Tstd_Map_53439446;
let mut x_214: Tstrata_types_Record;
let mut t_215: Tstrata_kernel_rules_Lookup;
let mut t_216: Tstd_Option_f8e46209;
let mut t_217: Tstrata_types_Result_bdeb424f;
let mut r_237: Tstd_Tuple2_5c75fa23;
let mut r_239: Tstd_Tuple2_5c75fa23;
t_206 = t_78.f_2.f_0.clone();
t_207 = t_78.f_2.f_1.clone();
t_208 = t_78.f_2.f_2.clone();
t_209 = t_78.f_2.f_3.clone();
t_210 = t_78.f_2.f_4.clone();
t_211 = t_78.f_2.f_5.clone();
t_212 = t_78.f_2.f_6;
t_213 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_19.clone(), t_212);
x_214 = Tstrata_types_Record { f_0: t_206, f_1: t_207, f_2: t_208, f_3: t_209, f_4: t_210, f_5: t_211, f_6: t_213 };
t_215 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_78.f_1.clone());
t_216 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_47.clone())) };
t_217 = k_strata_kernel_rules_validate_record_0aafab07_u(t_215, x_4, v_19, x_214.clone(), t_216, x_23, x_21);
{ let __nm_s = t_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_218: Tstrata_kernel_rules_Validation;
let mut t_219: Arc<Vec<Tstrata_types_Check>>;
let mut t_220: Tstd_Tuple2_4e3a805f;
let mut x_221: Tstrata_kernel_operations_Run;
let mut r_234: Tstd_Tuple2_5c75fa23;
v_218 = __f0;
t_219 = t_78.f_1.f_12.clone();
t_220 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_218, t_219);
x_221 = Tstrata_kernel_operations_Run { f_12: t_220.f_1, ..t_78.f_1 };
{ let __nm_s = t_220.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut x_223: Tstrata_kernel_operations_Run;
let mut t_224: Tstrata_types_DeltaOp;
let mut t_225: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_226: Tstrata_kernel_operations_Run;
let mut t_227: Tstd_Option_ccceeea5;
let mut t_228: Tstrata_types_EventBody;
let mut t_229: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_230: Tstrata_kernel_operations_Run;
let mut x_231: Tstrata_kernel_operations_Run;
let mut t_232: Tstrata_types_Result_bf6b37d9;
x_223 = k_strata_kernel_operations_Run_put_8238810d_u(x_221, x_214.clone());
t_224 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_214.clone())) };
t_225 = { let mut __t = x_223.f_10; let __v = t_224; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
x_226 = Tstrata_kernel_operations_Run { f_0: x_223.f_0, f_1: x_223.f_1, f_2: x_223.f_2, f_3: x_223.f_3, f_4: x_223.f_4, f_5: x_223.f_5, f_6: x_223.f_6, f_7: x_223.f_7, f_8: x_223.f_8, f_9: x_223.f_9, f_10: t_225, f_11: x_223.f_11, f_12: x_223.f_12, f_13: x_223.f_13, f_14: x_223.f_14, f_15: x_223.f_15, f_16: x_223.f_16 };
t_227 = k_strata_kernel_operations_Run_update_52cb69fd_u_k1c1524a5();
t_228 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_47, x_214, t_227)) };
t_229 = { let mut __t = x_226.f_11; let __v = t_228; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
x_230 = Tstrata_kernel_operations_Run { f_0: x_226.f_0, f_1: x_226.f_1, f_2: x_226.f_2, f_3: x_226.f_3, f_4: x_226.f_4, f_5: x_226.f_5, f_6: x_226.f_6, f_7: x_226.f_7, f_8: x_226.f_8, f_9: x_226.f_9, f_10: x_226.f_10, f_11: t_229, f_12: x_226.f_12, f_13: x_226.f_13, f_14: x_226.f_14, f_15: x_226.f_15, f_16: x_226.f_16 };
x_231 = k_strata_kernel_operations_Run_mark_change_f9b53b60_u(x_230, v_25);
t_232 = k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e();
r_234 = Tstd_Tuple2_5c75fa23 { f_0: t_232, f_1: x_231 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_234 = Tstd_Tuple2_5c75fa23 { f_0: t_220.f_0, f_1: x_221 };
}
_ => {
__nm_trap();
}
}
}
r_237 = r_234;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_235: Tstrata_types_DomainError;
let mut t_236: Tstrata_types_Result_bf6b37d9;
v_235 = __f0;
t_236 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_235)) };
r_237 = Tstd_Tuple2_5c75fa23 { f_0: t_236, f_1: t_78.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_237;
return r_239;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o2(mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a3: Tstrata_types_Expr, mut a2: Tstrata_types_ObjectTypeId, mut a4: Tstd_Map_43abfc77, mut x_4: Tstrata_types_TenantSchema, mut v_19: Tstrata_types_ObjectTypeDef) -> Tstd_Tuple2_5c75fa23 {
let mut t_20: Tstrata_types_Context;
let mut x_21: Tstrata_types_Timestamp;
let mut t_22: Tstrata_types_Context;
let mut x_23: Tstrata_types_Principal;
let mut t_24: Tstrata_types_Result_70d4b894;
let mut r_249: Tstd_Tuple2_5c75fa23;
let mut r_250: Tstd_Tuple2_5c75fa23;
t_20 = t_1.f_1.f_0.clone();
x_21 = t_20.f_3;
t_22 = t_1.f_1.f_0.clone();
x_23 = t_22.f_1;
t_24 = k_strata_kernel_operations_Run_target_c1d0b2cc_u(t_1.f_1.clone(), a1.clone(), a3);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_70d4b894::C0(__f0) => {
let mut v_25: Tstrata_types_RecordId;
v_25 = __f0;
r_249 = k_strata_kernel_operations_Run_update_52cb69fd_u_o3(t_1, a2, v_25, a1, a4, x_21, x_4, x_23, v_19);
}
__nm_Tstrata_types_Result_70d4b894::C1(__f0) => {
let mut v_247: Tstrata_types_DomainError;
let mut t_248: Tstrata_types_Result_bf6b37d9;
v_247 = __f0;
t_248 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_247)) };
r_249 = Tstd_Tuple2_5c75fa23 { f_0: t_248, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_249;
return r_250;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o3(mut t_1: Tstd_Tuple2_5c75fa23, mut a2: Tstrata_types_ObjectTypeId, mut v_25: Tstrata_types_RecordId, mut a1: Arc<String>, mut a4: Tstd_Map_43abfc77, mut x_21: Tstrata_types_Timestamp, mut x_4: Tstrata_types_TenantSchema, mut x_23: Tstrata_types_Principal, mut v_19: Tstrata_types_ObjectTypeDef) -> Tstd_Tuple2_5c75fa23 {
let mut t_26: Tstrata_kernel_rules_Lookup;
let mut t_27: Tstrata_types_Result_0fb4ac60;
let mut r_246: Tstd_Tuple2_5c75fa23;
let mut r_249: Tstd_Tuple2_5c75fa23;
t_26 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_1.f_1.clone());
t_27 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_26, a2.clone(), v_25.clone());
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_28: Tstd_Option_f8e46209;
v_28 = __f0;
r_246 = k_strata_kernel_operations_Run_update_52cb69fd_u_o4(v_28, t_1, a1, a2, v_25, a4, x_21, x_4, x_23, v_19);
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_244: Tstrata_types_DomainError;
let mut t_245: Tstrata_types_Result_bf6b37d9;
v_244 = __f0;
t_245 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_244)) };
r_246 = Tstd_Tuple2_5c75fa23 { f_0: t_245, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_249 = r_246;
return r_249;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o4(mut v_28: Tstd_Option_f8e46209, mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut v_25: Tstrata_types_RecordId, mut a4: Tstd_Map_43abfc77, mut x_21: Tstrata_types_Timestamp, mut x_4: Tstrata_types_TenantSchema, mut x_23: Tstrata_types_Principal, mut v_19: Tstrata_types_ObjectTypeDef) -> Tstd_Tuple2_5c75fa23 {
let mut r_243: Tstd_Tuple2_5c75fa23;
let mut r_246: Tstd_Tuple2_5c75fa23;
{ let __nm_s = v_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_243 = k_strata_kernel_operations_Run_update_52cb69fd_u_o5(t_1, a1, a2, v_25);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_47: Tstrata_types_Record;
v_47 = __f0;
r_243 = k_strata_kernel_operations_Run_update_52cb69fd_u_o6(a4, v_47, a1, t_1, x_21, x_4, a2, x_23, v_19, v_25);
}
_ => {
__nm_trap();
}
}
}
r_246 = r_243;
return r_246;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o5(mut t_1: Tstd_Tuple2_5c75fa23, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut v_25: Tstrata_types_RecordId) -> Tstd_Tuple2_5c75fa23 {
let mut t_29: Tstrata_types_ErrorKind;
let mut t_30: Arc<String>;
let mut t_31: Tstrata_types_TenantOperationId;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Big;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Tstrata_types_DomainError;
let mut t_46: Tstrata_types_Result_bf6b37d9;
let mut r_243: Tstd_Tuple2_5c75fa23;
t_29 = k_strata_kernel_operations_Run_update_52cb69fd_u_k6b026d73();
t_30 = k_strata_kernel_operations_Run_update_52cb69fd_u_kd000bcf6();
t_31 = t_1.f_1.f_2.clone();
t_32 = __nm_cat(t_30, &*{t_31.f_0});
t_33 = k_strata_kernel_operations_Run_update_52cb69fd_u_kefb43b0c();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = __nm_cat(t_34, &*{a1});
t_36 = k_strata_kernel_operations_Run_update_52cb69fd_u_k6ce1c71f();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_operations_Run_update_52cb69fd_u_kfcdc34ef();
t_39 = __nm_cat(t_38, &*{a2.f_0});
t_40 = k_strata_kernel_operations_Run_update_52cb69fd_u_k07359e2e();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = __nm_bofu(((v_25.f_0) as u128));
t_43 = __nm_bdec(t_42);
t_44 = __nm_cat(t_41, &*{t_43});
t_45 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_1.f_1.clone(), t_29, t_37, t_44);
t_46 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_45)) };
r_243 = Tstd_Tuple2_5c75fa23 { f_0: t_46, f_1: t_1.f_1 };
return r_243;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o6(mut a4: Tstd_Map_43abfc77, mut v_47: Tstrata_types_Record, mut a1: Arc<String>, mut t_1: Tstd_Tuple2_5c75fa23, mut x_21: Tstrata_types_Timestamp, mut x_4: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut x_23: Tstrata_types_Principal, mut v_19: Tstrata_types_ObjectTypeDef, mut v_25: Tstrata_types_RecordId) -> Tstd_Tuple2_5c75fa23 {
let mut t_48: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_49: Tstrata_types_Result_9baf6166;
let mut t_50: Tstrata_types_Result_9baf6166;
let mut t_52: u64;
let mut t_53: u64;
let mut r_242: Tstd_Tuple2_5c75fa23;
let mut r_243: Tstd_Tuple2_5c75fa23;
t_48 = k_std_map_entries_72a575c4(a4);
t_49 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_47.f_6.clone())) };
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_48.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.operations.Run.update");
let mut t_51: Tstd_Tuple2_a2ca5eaf;
let mut r_71: Tstrata_types_Result_9baf6166;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_48[__nm_ix(t_52)].clone();
{ let __nm_s = t_50.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_55: Tstd_Map_53439446;
v_55 = __f0.clone();
r_71 = k_strata_kernel_operations_Run_update_52cb69fd_u_o7(a1.clone(), t_51, t_1.clone(), v_55);
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
r_71 = t_50;
}
_ => {
__nm_trap();
}
}
}
t_50 = r_71;
t_52 = (t_52).wrapping_add(1u64);
}
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_72: Tstd_Map_53439446;
v_72 = __f0;
r_242 = k_strata_kernel_operations_Run_update_52cb69fd_u_o8(v_47, x_21, v_72, x_4, a2, t_1, x_23, v_19, v_25);
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
let mut v_240: Tstrata_types_DomainError;
let mut t_241: Tstrata_types_Result_bf6b37d9;
v_240 = __f0;
t_241 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_240)) };
r_242 = Tstd_Tuple2_5c75fa23 { f_0: t_241, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_243 = r_242;
return r_243;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o7(mut a1: Arc<String>, mut t_51: Tstd_Tuple2_a2ca5eaf, mut t_1: Tstd_Tuple2_5c75fa23, mut v_55: Tstd_Map_53439446) -> Tstrata_types_Result_9baf6166 {
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Tstrata_types_Result_bfc7cff4;
let mut r_69: Tstrata_types_Result_9baf6166;
let mut r_71: Tstrata_types_Result_9baf6166;
t_56 = k_strata_kernel_operations_Run_update_52cb69fd_u_k7903a2e4();
t_57 = __nm_cat(a1, &*{t_56});
t_58 = t_51.f_0.f_0.clone();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(t_1.f_1, t_59, t_51.f_1);
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_61: Tstrata_types_Value;
let mut t_62: u8;
let mut r_67: Tstrata_types_Result_9baf6166;
v_61 = __f0;
t_62 = k_strata_kernel_types_Value_is_null_1f043704(v_61.clone());
if (t_62) != 0 {
let mut t_63: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_64: Tstd_Map_53439446;
t_63 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_64 = k_std_map_remove_2e3a8cee_u(t_63, v_55, t_51.f_0);
r_67 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_64)) };
} else {
let mut t_65: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_53439446;
t_65 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a112722b_u(t_65, v_55, t_51.f_0, v_61);
r_67 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_66)) };
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_68: Tstrata_types_DomainError;
v_68 = __f0;
r_69 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_68)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_69;
return r_71;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o8(mut v_47: Tstrata_types_Record, mut x_21: Tstrata_types_Timestamp, mut v_72: Tstd_Map_53439446, mut x_4: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut t_1: Tstd_Tuple2_5c75fa23, mut x_23: Tstrata_types_Principal, mut v_19: Tstrata_types_ObjectTypeDef, mut v_25: Tstrata_types_RecordId) -> Tstd_Tuple2_5c75fa23 {
let mut t_73: u64;
let mut x_74: Tstrata_types_Record;
let mut t_75: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_76: Tstrata_types_Result_bf6b37d9;
let mut t_77: Tstd_Tuple3_7bf338f9;
let mut t_78: Tstd_Tuple3_7bf338f9;
let mut t_80: u64;
let mut t_81: u64;
let mut r_239: Tstd_Tuple2_5c75fa23;
let mut r_242: Tstd_Tuple2_5c75fa23;
t_73 = (v_47.f_2.clone()).wrapping_add(1u64);
x_74 = Tstrata_types_Record { f_0: v_47.f_0.clone(), f_1: v_47.f_1.clone(), f_2: t_73, f_3: v_47.f_3.clone(), f_4: v_47.f_4.clone(), f_5: x_21.clone(), f_6: v_72 };
t_75 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(x_4.clone(), a2);
t_76 = k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e();
t_77 = Tstd_Tuple3_7bf338f9 { f_0: t_76, f_1: t_1.f_1, f_2: x_74 };
t_78 = t_77;
t_80 = 0u64;
t_81 = (t_75.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.operations.Run.update");
let mut t_79: Tstrata_types_WorkflowDef;
let mut r_204: Tstd_Tuple3_7bf338f9;
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_75[__nm_ix(t_80)].clone();
{ let __nm_s = t_78.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_204 = k_strata_kernel_operations_Run_update_52cb69fd_u_o9(v_47.clone(), t_79, t_78, x_21.clone(), x_23.clone());
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_204 = t_78;
}
_ => {
__nm_trap();
}
}
}
t_78 = r_204;
t_80 = (t_80).wrapping_add(1u64);
}
{ let __nm_s = t_78.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_239 = k_strata_kernel_operations_Run_update_52cb69fd_u_o14(t_78, v_19, v_47, x_4, x_23, x_21, v_25);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_239 = Tstd_Tuple2_5c75fa23 { f_0: t_78.f_0, f_1: t_78.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_242 = r_239;
return r_242;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u_o9(mut v_47: Tstrata_types_Record, mut t_79: Tstrata_types_WorkflowDef, mut t_78: Tstd_Tuple3_7bf338f9, mut x_21: Tstrata_types_Timestamp, mut x_23: Tstrata_types_Principal) -> Tstd_Tuple3_7bf338f9 {
let mut x_84: Tstrata_types_Value;
let mut x_85: Tstrata_types_Value;
let mut t_86: u8;
let mut r_202: Tstd_Tuple3_7bf338f9;
let mut r_204: Tstd_Tuple3_7bf338f9;
x_84 = k_strata_kernel_state_Record_get_4ef205d7_u(v_47.clone(), t_79.f_2.clone());
x_85 = k_strata_kernel_state_Record_get_4ef205d7_u(t_78.f_2.clone(), t_79.f_2.clone());
t_86 = k_strata_types_Value_eq_f48447d0_u(x_84.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Tstrata_types_Result_bf6b37d9;
t_87 = k_strata_kernel_operations_Run_update_52cb69fd_u_k4306bc0e();
r_202 = Tstd_Tuple3_7bf338f9 { f_0: t_87, f_1: t_78.f_1, f_2: t_78.f_2 };
} else {
r_202 = k_strata_kernel_operations_Run_update_52cb69fd_u_o10(t_79, x_84, x_85, t_78, v_47, x_21, x_23);
}
r_204 = r_202;
return r_204;
}

fn k_strata_kernel_operations_invoke_e24596bf_u_k28d2295d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_k28d2295d() -> Tstrata_types_ErrorKind { __nm_konst(16884342182570957143u64, "k_strata_kernel_operations_invoke_e24596bf_u_k28d2295d", k_strata_kernel_operations_invoke_e24596bf_u_k28d2295d__nm_init) }

fn k_strata_kernel_operations_invoke_e24596bf_u_k2ba2c68a__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_k2ba2c68a() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(5729693614254068980u64, "k_strata_kernel_operations_invoke_e24596bf_u_k2ba2c68a", k_strata_kernel_operations_invoke_e24596bf_u_k2ba2c68a__nm_init) }

fn k_strata_kernel_operations_invoke_e24596bf_u_k36cde2f4__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_k36cde2f4() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(8747702127433283711u64, "k_strata_kernel_operations_invoke_e24596bf_u_k36cde2f4", k_strata_kernel_operations_invoke_e24596bf_u_k36cde2f4__nm_init) }

fn k_strata_kernel_operations_invoke_e24596bf_u_k4fb02c4a__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_k4fb02c4a() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(12033543349224861774u64, "k_strata_kernel_operations_invoke_e24596bf_u_k4fb02c4a", k_strata_kernel_operations_invoke_e24596bf_u_k4fb02c4a__nm_init) }

fn k_strata_kernel_operations_invoke_e24596bf_u_k69224b83__nm_init() -> Arc<String> {
return Arc::new(String::from("no operation "));
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_k69224b83() -> Arc<String> { __nm_konst(6117673534431324519u64, "k_strata_kernel_operations_invoke_e24596bf_u_k69224b83", k_strata_kernel_operations_invoke_e24596bf_u_k69224b83__nm_init) }

fn k_strata_kernel_operations_invoke_e24596bf_u_kccee727c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_kccee727c() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(8707376946017603224u64, "k_strata_kernel_operations_invoke_e24596bf_u_kccee727c", k_strata_kernel_operations_invoke_e24596bf_u_kccee727c__nm_init) }

fn k_strata_kernel_operations_invoke_e24596bf_u_ke146ca45__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:exists"));
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_ke146ca45() -> Arc<String> { __nm_konst(12273171574035382837u64, "k_strata_kernel_operations_invoke_e24596bf_u_ke146ca45", k_strata_kernel_operations_invoke_e24596bf_u_ke146ca45__nm_init) }

fn k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb__nm_init() -> Arc<Vec<Tstrata_types_RecordId>> {
return Arc::new(Vec::<Tstrata_types_RecordId>::new());
}

pub fn k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb() -> Arc<Vec<Tstrata_types_RecordId>> { __nm_konst(16072392269141035812u64, "k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb", k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb__nm_init) }

pub fn k_strata_kernel_operations_posting_key_1acdc483_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Tstrata_types_PrincipalId, mut a2: Arc<String>, mut a3: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_0 = k_strata_kernel_operations_posting_key_1acdc483_u_k83d708b0();
t_1 = k_strata_kernel_operations_posting_key_1acdc483_u_k214ad85b();
t_2 = k_strata_kernel_operations_posting_key_1acdc483_u_k214ad85b();
t_3 = k_strata_kernel_operations_posting_key_1acdc483_u_k214ad85b();
t_4 = __nm_cat(t_3, &*{a3});
t_5 = __nm_cat(a2, &*{t_4});
t_6 = __nm_cat(t_2, &*{t_5});
t_7 = __nm_cat(a1.f_0, &*{t_6});
t_8 = __nm_cat(t_1, &*{t_7});
t_9 = __nm_cat(a0.f_0, &*{t_8});
return __nm_cat(t_0, &*{t_9});
}

fn k_strata_kernel_operations_posting_key_1acdc483_u_k214ad85b__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_posting_key_1acdc483_u_k214ad85b() -> Arc<String> { __nm_konst(16687134481203745261u64, "k_strata_kernel_operations_posting_key_1acdc483_u_k214ad85b", k_strata_kernel_operations_posting_key_1acdc483_u_k214ad85b__nm_init) }

fn k_strata_kernel_operations_posting_key_1acdc483_u_k83d708b0__nm_init() -> Arc<String> {
return Arc::new(String::from("op:"));
}

pub fn k_strata_kernel_operations_posting_key_1acdc483_u_k83d708b0() -> Arc<String> { __nm_konst(5550062995666674879u64, "k_strata_kernel_operations_posting_key_1acdc483_u_k83d708b0", k_strata_kernel_operations_posting_key_1acdc483_u_k83d708b0__nm_init) }

pub fn k_strata_kernel_operations_reference_key_c7658476_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Arc<String>, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
t_0 = k_strata_kernel_operations_reference_key_c7658476_u_k9b2160da();
t_1 = k_strata_kernel_operations_reference_key_c7658476_u_k233373f0();
t_2 = k_strata_kernel_operations_reference_key_c7658476_u_k233373f0();
t_3 = __nm_cat(t_2, &*{a2});
t_4 = __nm_cat(a1, &*{t_3});
t_5 = __nm_cat(t_1, &*{t_4});
t_6 = __nm_cat(a0.f_0, &*{t_5});
return __nm_cat(t_0, &*{t_6});
}

fn k_strata_kernel_operations_reference_key_c7658476_u_k233373f0__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_reference_key_c7658476_u_k233373f0() -> Arc<String> { __nm_konst(12375291148174654918u64, "k_strata_kernel_operations_reference_key_c7658476_u_k233373f0", k_strata_kernel_operations_reference_key_c7658476_u_k233373f0__nm_init) }

fn k_strata_kernel_operations_reference_key_c7658476_u_k9b2160da__nm_init() -> Arc<String> {
return Arc::new(String::from("ref:"));
}

pub fn k_strata_kernel_operations_reference_key_c7658476_u_k9b2160da() -> Arc<String> { __nm_konst(15771726122016786271u64, "k_strata_kernel_operations_reference_key_c7658476_u_k9b2160da", k_strata_kernel_operations_reference_key_c7658476_u_k9b2160da__nm_init) }

pub fn k_strata_kernel_operations_refusal_7ee76be5_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError;
let mut t_1: Tstrata_types_Check;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3.clone());
t_1 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_2 = { let mut __t = a0; let __v = t_1; __nm_push("strata.kernel.operations.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_2);
}

pub fn k_strata_kernel_operations_stage_condition_f85a21e4_u(mut a0: Big, mut a1: Arc<Vec<Tstrata_types_TenantOperationCondition>>, mut a2: Tstrata_kernel_expr_Env, mut a3: Arc<String>, mut a4: Big, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
'l_tail: loop {
__nm_tick("strata.kernel.operations.stage_conditions/loop0");
let mut t_0: u8;
let mut r_34: Tstd_Tuple2_4e3a805f;
t_0 = __nm_ble(a0.clone(), a4.clone());
if (t_0) != 0 {
let mut t_1: Tstrata_types_Result_bf6b37d9;
t_1 = k_strata_kernel_operations_stage_condition_f85a21e4_u_k0ba83351();
r_34 = Tstd_Tuple2_4e3a805f { f_0: t_1, f_1: a5 };
} else {
let mut t_2: Big;
let mut x_3: Tstrata_types_TenantOperationCondition;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut x_6: Arc<String>;
let mut x_7: Tstrata_types_Result_f9bc265d;
let mut r_33: Tstd_Tuple2_4e3a805f;
t_2 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_2, a4.clone())))) != 0 {
__nm_fail("strata.kernel.operations.stage_conditions/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_3 = a1[__nm_ix(((__nm_btos(a4.clone())) as u64))].clone();
t_4 = k_strata_kernel_operations_stage_condition_f85a21e4_u_ke31c923f();
t_5 = __nm_cat(a3.clone(), &*{t_4});
x_6 = __nm_cat(t_5, &*{x_3.f_0});
x_7 = k_strata_kernel_expr_holds_7b3c8b1f_u(x_3.f_1.clone(), a2.clone());
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_8: u8;
let mut r_20: Tstd_Tuple2_4e3a805f;
v_8 = __f0;
if (v_8) != 0 {
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Check;
let mut x_11: Arc<Vec<Tstrata_types_Check>>;
let mut t_12: Big;
let mut t_13: Big;
let mut tcp_a0: Big;
let mut tcp_a1: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut tcp_a2: Tstrata_kernel_expr_Env;
let mut tcp_a3: Arc<String>;
let mut tcp_a4: Big;
let mut tcp_a5: Arc<Vec<Tstrata_types_Check>>;
t_9 = k_strata_fn_lang_print_cf1bc3af(x_3.f_1);
t_10 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_6, t_9);
x_11 = { let mut __t = a5; let __v = t_10; __nm_push("strata.kernel.operations.stage_conditions/loop0", &mut __t, __v); __t };
t_12 = Big::S(1i64);
t_13 = __nm_badd(a4, t_12);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_13;
tcp_a5 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
let mut t_14: Tstrata_types_ErrorKind;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_DomainError;
let mut t_19: Tstrata_types_Result_bf6b37d9;
t_14 = k_strata_kernel_operations_stage_condition_f85a21e4_u_k8c0c6ec4();
t_15 = k_strata_kernel_operations_stage_condition_f85a21e4_u_k3aeb2e34();
t_16 = __nm_cat(x_3.f_2, &*{t_15});
t_17 = __nm_cat(t_16, &*{x_3.f_3});
t_18 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_14, x_6, t_17);
t_19 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_18)) };
r_20 = Tstd_Tuple2_4e3a805f { f_0: t_19, f_1: a5 };
}
r_33 = r_20;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_21: Tstrata_types_EvalError;
let mut x_22: Tstd_Option_6699705b;
let mut r_32: Tstd_Tuple2_4e3a805f;
v_21 = __f0;
x_22 = k_strata_kernel_rules_missing_error_4c4b271b_u(x_3.f_1.clone(), a2);
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_DomainError;
let mut t_29: Tstrata_types_Result_bf6b37d9;
t_23 = k_strata_kernel_operations_stage_condition_f85a21e4_u_kc3fc1b0a();
t_24 = k_strata_fn_lang_print_cf1bc3af(x_3.f_1);
t_25 = k_strata_kernel_operations_stage_condition_f85a21e4_u_k3aeb2e34();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_cat(t_26, &*{v_21.f_0});
t_28 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_23, x_6, t_27);
t_29 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_28)) };
r_32 = Tstd_Tuple2_4e3a805f { f_0: t_29, f_1: a5 };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_30: Tstrata_types_DomainError;
let mut t_31: Tstrata_types_Result_bf6b37d9;
v_30 = __f0;
t_31 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_30)) };
r_32 = Tstd_Tuple2_4e3a805f { f_0: t_31, f_1: a5 };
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
return r_34;
}
}

fn k_strata_kernel_operations_stage_condition_f85a21e4_u_k0ba83351__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_stage_condition_f85a21e4_u_k0ba83351() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(13611831951823976611u64, "k_strata_kernel_operations_stage_condition_f85a21e4_u_k0ba83351", k_strata_kernel_operations_stage_condition_f85a21e4_u_k0ba83351__nm_init) }

fn k_strata_kernel_operations_stage_condition_f85a21e4_u_k3aeb2e34__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_stage_condition_f85a21e4_u_k3aeb2e34() -> Arc<String> { __nm_konst(11304581250034135795u64, "k_strata_kernel_operations_stage_condition_f85a21e4_u_k3aeb2e34", k_strata_kernel_operations_stage_condition_f85a21e4_u_k3aeb2e34__nm_init) }

fn k_strata_kernel_operations_stage_condition_f85a21e4_u_k8c0c6ec4__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_operations_stage_condition_f85a21e4_u_k8c0c6ec4() -> Tstrata_types_ErrorKind { __nm_konst(6179642043056308165u64, "k_strata_kernel_operations_stage_condition_f85a21e4_u_k8c0c6ec4", k_strata_kernel_operations_stage_condition_f85a21e4_u_k8c0c6ec4__nm_init) }

fn k_strata_kernel_operations_stage_condition_f85a21e4_u_kc3fc1b0a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_stage_condition_f85a21e4_u_kc3fc1b0a() -> Tstrata_types_ErrorKind { __nm_konst(12392132335546723955u64, "k_strata_kernel_operations_stage_condition_f85a21e4_u_kc3fc1b0a", k_strata_kernel_operations_stage_condition_f85a21e4_u_kc3fc1b0a__nm_init) }

fn k_strata_kernel_operations_stage_condition_f85a21e4_u_ke31c923f__nm_init() -> Arc<String> {
return Arc::new(String::from(":condition:"));
}

pub fn k_strata_kernel_operations_stage_condition_f85a21e4_u_ke31c923f() -> Arc<String> { __nm_konst(12919538724335112631u64, "k_strata_kernel_operations_stage_condition_f85a21e4_u_ke31c923f", k_strata_kernel_operations_stage_condition_f85a21e4_u_ke31c923f__nm_init) }

pub fn k_strata_kernel_operations_stage_condition_fa9352fa_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstrata_types_TenantOperationDef, mut a4: Tstd_Set_a4e5261e, mut a5: Tstd_Map_7ba94ddd, mut a6: Tstd_Option_f8e46209, mut a7: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_Timestamp;
let mut x_3: Tstrata_types_Principal;
let mut t_4: Tstd_Option_af2ab5ca;
let mut x_5: Tstrata_kernel_expr_Env;
let mut x_6: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut x_7: Big;
let mut t_8: Big;
t_0 = k_strata_kernel_operations_stage_condition_fa9352fa_u_kd3e2d976();
x_1 = __nm_cat(t_0, &*{a2.f_0});
x_2 = a1.f_3;
x_3 = a1.f_1;
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_5 = Tstrata_kernel_expr_Env { f_0: a6.clone(), f_1: a6.clone(), f_2: a6.clone(), f_3: a5, f_4: x_2, f_5: x_3, f_6: a4, f_7: t_4 };
x_6 = a3.f_5;
x_7 = __nm_bofu((((x_6.len() as u64)) as u128));
t_8 = Big::S(0i64);
return k_strata_kernel_operations_stage_condition_f85a21e4_u(x_7, x_6, x_5, x_1, t_8, a7);
}

fn k_strata_kernel_operations_stage_condition_fa9352fa_u_kd3e2d976__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_stage_condition_fa9352fa_u_kd3e2d976() -> Arc<String> { __nm_konst(5618215674435895794u64, "k_strata_kernel_operations_stage_condition_fa9352fa_u_kd3e2d976", k_strata_kernel_operations_stage_condition_fa9352fa_u_kd3e2d976__nm_init) }

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Tstrata_types_TenantOperationDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_868c1875 {
let mut x_0: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut x_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut x_16: Tstd_Option_ac72a09a;
let mut r_33: Tstd_Tuple2_868c1875;
x_0 = a1.f_2;
x_1 = k_std_map_keys_28cb092c(a2.clone());
t_2 = k_strata_kernel_operations_stage_inputs_bb45d167_u_k8f197160();
t_3 = t_2;
t_5 = 0u64;
t_6 = (x_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.operations.stage_inputs");
let mut t_4: Arc<String>;
let mut r_15: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = x_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_10: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>;
let mut t_11: u8;
let mut t_12: u8;
let mut r_13: Tstd_Option_ac72a09a;
t_10 = { let __c0 = t_4.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> u8 { k_strata_kernel_operations_stage_inputs_bb45d167_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>) };
t_11 = k_std_array_any_294fa619_u(t_10, x_0.clone());
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
} else {
r_13 = k_strata_kernel_operations_stage_inputs_bb45d167_u_k8f197160();
}
r_15 = r_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_17: Big;
let mut t_18: Tstd_Map_7ba94ddd;
t_17 = Big::S(0i64);
t_18 = k_std_map_empty_a5915e25();
r_33 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u(x_0, a2, a0, t_17, t_18, a3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Tstrata_types_ErrorKind;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Tstrata_types_DomainError;
let mut t_32: Tstrata_types_Result_a5566697;
v_19 = __f0;
t_20 = k_strata_kernel_operations_stage_inputs_bb45d167_u_kc12bfbec();
t_21 = k_strata_kernel_operations_stage_inputs_bb45d167_u_k01e4b244();
t_22 = __nm_cat(t_21, &*{a0.f_0.clone()});
t_23 = k_strata_kernel_operations_stage_inputs_bb45d167_u_kf962b648();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = __nm_cat(t_24, &*{v_19.clone()});
t_26 = k_strata_kernel_operations_stage_inputs_bb45d167_u_ke9a83626();
t_27 = __nm_cat(t_26, &*{a0.f_0});
t_28 = k_strata_kernel_operations_stage_inputs_bb45d167_u_k08c8c529();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = __nm_cat(t_29, &*{v_19});
t_31 = k_strata_kernel_operations_refusal_7ee76be5_u(a3.clone(), t_20, t_25, t_30);
t_32 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_31)) };
r_33 = Tstd_Tuple2_868c1875 { f_0: t_32, f_1: a3 };
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

fn k_strata_kernel_operations_stage_inputs_bb45d167_u_k01e4b244__nm_init() -> Arc<String> {
return Arc::new(String::from("input:"));
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_k01e4b244() -> Arc<String> { __nm_konst(7788122614637442693u64, "k_strata_kernel_operations_stage_inputs_bb45d167_u_k01e4b244", k_strata_kernel_operations_stage_inputs_bb45d167_u_k01e4b244__nm_init) }

fn k_strata_kernel_operations_stage_inputs_bb45d167_u_k08c8c529__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no input "));
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_k08c8c529() -> Arc<String> { __nm_konst(17807280156829428235u64, "k_strata_kernel_operations_stage_inputs_bb45d167_u_k08c8c529", k_strata_kernel_operations_stage_inputs_bb45d167_u_k08c8c529__nm_init) }

fn k_strata_kernel_operations_stage_inputs_bb45d167_u_k8f197160__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_k8f197160() -> Tstd_Option_ac72a09a { __nm_konst(17085598864770211045u64, "k_strata_kernel_operations_stage_inputs_bb45d167_u_k8f197160", k_strata_kernel_operations_stage_inputs_bb45d167_u_k8f197160__nm_init) }

fn k_strata_kernel_operations_stage_inputs_bb45d167_u_kc12bfbec__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_kc12bfbec() -> Tstrata_types_ErrorKind { __nm_konst(16598392936144280714u64, "k_strata_kernel_operations_stage_inputs_bb45d167_u_kc12bfbec", k_strata_kernel_operations_stage_inputs_bb45d167_u_kc12bfbec__nm_init) }

fn k_strata_kernel_operations_stage_inputs_bb45d167_u_ke9a83626__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_ke9a83626() -> Arc<String> { __nm_konst(7145832230952758326u64, "k_strata_kernel_operations_stage_inputs_bb45d167_u_ke9a83626", k_strata_kernel_operations_stage_inputs_bb45d167_u_ke9a83626__nm_init) }

fn k_strata_kernel_operations_stage_inputs_bb45d167_u_kf962b648__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_kf962b648() -> Arc<String> { __nm_konst(9437181171718799913u64, "k_strata_kernel_operations_stage_inputs_bb45d167_u_kf962b648", k_strata_kernel_operations_stage_inputs_bb45d167_u_kf962b648__nm_init) }

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_l_8(mut cp_9: Arc<String>, mut a0: Tstrata_types_TenantOperationInput) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_9});
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u(mut a0: Arc<Vec<Tstrata_types_TenantOperationInput>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstrata_types_TenantOperationId, mut a3: Big, mut a4: Tstd_Map_7ba94ddd, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_868c1875 {
'l_tail: loop {
__nm_tick("strata.kernel.operations.stage_inputs/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_58: Tstd_Tuple2_868c1875;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a3.clone());
if (t_1) != 0 {
let mut t_2: Tstrata_types_Result_a5566697;
t_2 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C0(a4)) };
r_58 = Tstd_Tuple2_868c1875 { f_0: t_2, f_1: a5 };
} else {
let mut t_3: Big;
let mut t_4: Tstrata_types_TenantOperationInput;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut x_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_c822ccc5;
let mut r_13: Tstrata_types_Value;
let mut x_14: Tstrata_types_Value;
let mut t_15: u8;
let mut r_57: Tstd_Tuple2_868c1875;
let mut tcp_a0: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut tcp_a1: Tstd_Map_7ba94ddd;
let mut tcp_a2: Tstrata_types_TenantOperationId;
let mut tcp_a3: Big;
let mut tcp_a4: Tstd_Map_7ba94ddd;
let mut tcp_a5: Arc<Vec<Tstrata_types_Check>>;
t_3 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (__nm_ble(t_3, a3.clone())))) != 0 {
__nm_fail("strata.kernel.operations.stage_inputs/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_4 = a0[__nm_ix(((__nm_btos(a3.clone())) as u64))].clone();
t_5 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k070f333f();
t_6 = __nm_cat(t_5, &*{a2.f_0.clone()});
t_7 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kf408046f();
t_8 = __nm_cat(t_6, &*{t_7});
x_9 = __nm_cat(t_8, &*{t_4.f_0.clone()});
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_ede6dc89_u(t_10, a1.clone(), t_4.f_0.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_13 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kb31ec62c();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_12: Tstrata_types_Value;
v_12 = __f0;
r_13 = v_12;
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = k_strata_kernel_types_Value_is_null_1f043704(x_14.clone());
if (t_15) != 0 {
let mut r_28: Tstd_Tuple2_868c1875;
if (t_4.f_2) != 0 {
let mut t_16: Tstrata_types_ErrorKind;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
let mut t_22: Tstrata_types_Result_a5566697;
t_16 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k923e1768();
t_17 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kfdd9460f();
t_18 = __nm_cat(t_17, &*{t_4.f_0});
t_19 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k26977549();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_16, x_9, t_20);
t_22 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_21)) };
r_28 = Tstd_Tuple2_868c1875 { f_0: t_22, f_1: a5 };
} else {
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Tstrata_types_Value;
let mut x_25: Tstd_Map_7ba94ddd;
let mut t_26: Big;
let mut t_27: Big;
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kb31ec62c();
x_25 = k_std_map_insert_6f72ce72_u(t_23, a4, t_4.f_0, t_24);
t_26 = Big::S(1i64);
t_27 = __nm_badd(a3, t_26);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_27;
tcp_a4 = x_25;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
r_57 = r_28;
} else {
let mut t_29: Tstd_Option_ac72a09a;
let mut r_56: Tstd_Tuple2_868c1875;
t_29 = k_strata_kernel_limits_value_problem_5fb13762(x_14.clone());
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_30: u8;
let mut r_51: Tstd_Tuple2_868c1875;
t_30 = k_strata_kernel_types_FieldType_admits_1f78a871_u(t_4.f_1.clone(), x_14.clone());
if (t_30) != 0 {
let mut t_31: Arc<String>;
let mut t_32: Tstrata_types_Check;
let mut x_33: Arc<Vec<Tstrata_types_Check>>;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_35: Tstd_Map_7ba94ddd;
let mut t_36: Big;
let mut t_37: Big;
t_31 = k_strata_kernel_types_FieldType_name_f8696b0f(t_4.f_1);
t_32 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_9, t_31);
x_33 = { let mut __t = a5; let __v = t_32; __nm_push("strata.kernel.operations.stage_inputs/loop0", &mut __t, __v); __t };
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_35 = k_std_map_insert_6f72ce72_u(t_34, a4, t_4.f_0, x_14);
t_36 = Big::S(1i64);
t_37 = __nm_badd(a3, t_36);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_37;
tcp_a4 = x_35;
tcp_a5 = x_33;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
let mut t_38: Tstrata_types_ErrorKind;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Tstrata_types_DomainError;
let mut t_50: Tstrata_types_Result_a5566697;
t_38 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k873340c6();
t_39 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kfdd9460f();
t_40 = __nm_cat(t_39, &*{t_4.f_0});
t_41 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k328afd68();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_types_FieldType_name_f8696b0f(t_4.f_1);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k3e72fcc5();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_types_Value_kind_9a8444fc(x_14);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_38, x_9, t_48);
t_50 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_49)) };
r_51 = Tstd_Tuple2_868c1875 { f_0: t_50, f_1: a5 };
}
r_56 = r_51;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_52: Arc<String>;
let mut t_53: Tstrata_types_ErrorKind;
let mut t_54: Tstrata_types_DomainError;
let mut t_55: Tstrata_types_Result_a5566697;
v_52 = __f0;
t_53 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k86e4b688();
t_54 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_53, x_9, v_52);
t_55 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_54)) };
r_56 = Tstd_Tuple2_868c1875 { f_0: t_55, f_1: a5 };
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
return r_58;
}
}

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k070f333f__nm_init() -> Arc<String> {
return Arc::new(String::from("input:"));
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k070f333f() -> Arc<String> { __nm_konst(6515229760817258504u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k070f333f", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k070f333f__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k26977549__nm_init() -> Arc<String> {
return Arc::new(String::from(" is required"));
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k26977549() -> Arc<String> { __nm_konst(11512037253965534326u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k26977549", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k26977549__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k328afd68__nm_init() -> Arc<String> {
return Arc::new(String::from(" expects "));
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k328afd68() -> Arc<String> { __nm_konst(10765981263029446011u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k328afd68", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k328afd68__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k3e72fcc5__nm_init() -> Arc<String> {
return Arc::new(String::from(", found "));
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k3e72fcc5() -> Arc<String> { __nm_konst(16434107343757885941u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k3e72fcc5", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k3e72fcc5__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k86e4b688__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k86e4b688() -> Tstrata_types_ErrorKind { __nm_konst(9276106607106902012u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k86e4b688", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k86e4b688__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k873340c6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k873340c6() -> Tstrata_types_ErrorKind { __nm_konst(10805505910341782812u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k873340c6", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k873340c6__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k923e1768__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C10) };
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k923e1768() -> Tstrata_types_ErrorKind { __nm_konst(2854292330258700416u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k923e1768", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_k923e1768__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kb31ec62c__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kb31ec62c() -> Tstrata_types_Value { __nm_konst(15292805449401498692u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kb31ec62c", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kb31ec62c__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kf408046f__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kf408046f() -> Arc<String> { __nm_konst(13136152803115535570u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kf408046f", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kf408046f__nm_init) }

fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kfdd9460f__nm_init() -> Arc<String> {
return Arc::new(String::from("the input "));
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kfdd9460f() -> Arc<String> { __nm_konst(4631166075710807824u64, "k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kfdd9460f", k_strata_kernel_operations_stage_inputs_lo_904091b9_u_kfdd9460f__nm_init) }

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstrata_types_TenantOperationDef, mut a4: Arc<String>, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_c0967632 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_Principal;
let mut x_3: Tstd_Option_ac72a09a;
let mut x_4: Tstd_Set_a4e5261e;
let mut x_5: Tstrata_types_TenantOperationInvokers;
let mut x_6: u8;
let mut x_7: Tstd_Set_a4e5261e;
let mut r_73: Tstd_Tuple2_c0967632;
t_0 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k757253ed();
x_1 = __nm_cat(t_0, &*{a2.f_0.clone()});
x_2 = a1.f_1;
x_3 = a1.f_6;
x_4 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, x_2.clone());
x_5 = a3.f_3;
x_6 = x_5.f_0;
x_7 = x_5.f_1;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_20: Tstrata_types_PrincipalId;
let mut t_21: u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Set_a4e5261e;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut t_27: u8;
let mut r_72: Tstd_Tuple2_c0967632;
v_20 = __f0;
t_21 = ((x_6) ^ (1u8));
t_22 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_23 = k_std_set_inter_a80d9909_u(t_22, x_7, x_4.clone());
t_24 = k_std_set_size_906a4d9b(t_23);
t_25 = Big::S(0i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = ((t_21) & (t_26));
if (t_27) != 0 {
let mut t_28: Tstrata_types_ErrorKind;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Tstrata_types_DomainError;
let mut t_37: Tstrata_types_Result_6e16587e;
t_28 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_ke920b8ee();
t_29 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd8a5f4bd();
t_30 = __nm_cat(x_1, &*{t_29});
t_31 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k84bd88b3();
t_32 = __nm_cat(t_31, &*{a2.f_0});
t_33 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k21f4dcdc();
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = __nm_cat(t_34, &*{v_20.f_0});
t_36 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_28, t_30, t_35);
t_37 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_36)) };
r_72 = Tstd_Tuple2_c0967632 { f_0: t_37, f_1: a5 };
} else {
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Tstrata_types_Check;
let mut x_42: Arc<Vec<Tstrata_types_Check>>;
let mut t_43: u8;
let mut t_44: u8;
let mut r_71: Tstd_Tuple2_c0967632;
t_38 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd8a5f4bd();
t_39 = __nm_cat(x_1.clone(), &*{t_38});
t_40 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kf6e3f2ca();
t_41 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_39, t_40);
x_42 = { let mut __t = a5; let __v = t_41; __nm_push("strata.kernel.operations.stage_invoker", &mut __t, __v); __t };
t_43 = k_strata_kernel_operations_valid_key_9f6d50d4(a4.clone());
t_44 = ((t_43) ^ (1u8));
if (t_44) != 0 {
let mut t_45: Tstrata_types_ErrorKind;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Big;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Tstrata_types_DomainError;
let mut t_55: Tstrata_types_Result_6e16587e;
t_45 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k9c253856();
t_46 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k646c8751();
t_47 = __nm_cat(x_1, &*{t_46});
t_48 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k0f35829c();
t_49 = k_strata_kernel_operations_MAX_KEY_BYTES_393c18f3(0u8);
t_50 = __nm_bdec(t_49);
t_51 = __nm_cat(t_48, &*{t_50});
t_52 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kbfba7efb();
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_operations_refusal_7ee76be5_u(x_42.clone(), t_45, t_47, t_53);
t_55 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_54)) };
r_71 = Tstd_Tuple2_c0967632 { f_0: t_55, f_1: x_42 };
} else {
let mut r_70: Tstd_Tuple2_c0967632;
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_56: Tstrata_kernel_operations_Invoker;
let mut t_57: Tstrata_types_Result_6e16587e;
t_56 = Tstrata_kernel_operations_Invoker { f_0: v_20, f_1: x_4 };
t_57 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(t_56)) };
r_70 = Tstd_Tuple2_c0967632 { f_0: t_57, f_1: x_42 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_58: Arc<String>;
let mut t_59: u8;
let mut t_60: u8;
let mut r_69: Tstd_Tuple2_c0967632;
v_58 = __f0;
t_59 = __nm_seq(&*{v_58}, &*{a4});
t_60 = ((t_59) ^ (1u8));
if (t_60) != 0 {
let mut t_61: Tstrata_types_ErrorKind;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_DomainError;
let mut t_66: Tstrata_types_Result_6e16587e;
t_61 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k9c253856();
t_62 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k646c8751();
t_63 = __nm_cat(x_1, &*{t_62});
t_64 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd484d8cd();
t_65 = k_strata_kernel_operations_refusal_7ee76be5_u(x_42.clone(), t_61, t_63, t_64);
t_66 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_65)) };
r_69 = Tstd_Tuple2_c0967632 { f_0: t_66, f_1: x_42 };
} else {
let mut t_67: Tstrata_kernel_operations_Invoker;
let mut t_68: Tstrata_types_Result_6e16587e;
t_67 = Tstrata_kernel_operations_Invoker { f_0: v_20, f_1: x_4 };
t_68 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(t_67)) };
r_69 = Tstd_Tuple2_c0967632 { f_0: t_68, f_1: x_42 };
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
r_72 = r_71;
}
r_73 = r_72;
}
_ => {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_DomainError;
let mut t_13: Tstrata_types_Result_6e16587e;
t_8 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_ke920b8ee();
t_9 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd8a5f4bd();
t_10 = __nm_cat(x_1, &*{t_9});
t_11 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kc4b7a219();
t_12 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_8, t_10, t_11);
t_13 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_12)) };
r_73 = Tstd_Tuple2_c0967632 { f_0: t_13, f_1: a5 };
}
}
}
return r_73;
}

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k0f35829c__nm_init() -> Arc<String> {
return Arc::new(String::from("an idempotency key is 1 to "));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k0f35829c() -> Arc<String> { __nm_konst(14626555954080815295u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k0f35829c", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k0f35829c__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k21f4dcdc__nm_init() -> Arc<String> {
return Arc::new(String::from(" do not name "));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k21f4dcdc() -> Arc<String> { __nm_konst(1706905732385100603u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k21f4dcdc", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k21f4dcdc__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k646c8751__nm_init() -> Arc<String> {
return Arc::new(String::from(":idempotency_key"));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k646c8751() -> Arc<String> { __nm_konst(17249592017304651598u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k646c8751", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k646c8751__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k757253ed__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k757253ed() -> Arc<String> { __nm_konst(4882885089244183838u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k757253ed", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k757253ed__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k84bd88b3__nm_init() -> Arc<String> {
return Arc::new(String::from("the invokers of operation "));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k84bd88b3() -> Arc<String> { __nm_konst(17650464033282632860u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k84bd88b3", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k84bd88b3__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k9c253856__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k9c253856() -> Tstrata_types_ErrorKind { __nm_konst(1842050874615941702u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k9c253856", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_k9c253856__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kbfba7efb__nm_init() -> Arc<String> {
return Arc::new(String::from(" visible ASCII characters"));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kbfba7efb() -> Arc<String> { __nm_konst(2045382817746510543u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kbfba7efb", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kbfba7efb__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kc4b7a219__nm_init() -> Arc<String> {
return Arc::new(String::from("only a signed-in person invokes a tenant operation"));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kc4b7a219() -> Arc<String> { __nm_konst(14597144892149278613u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kc4b7a219", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kc4b7a219__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd484d8cd__nm_init() -> Arc<String> {
return Arc::new(String::from("the context carries another idempotency key than the invocation"));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd484d8cd() -> Arc<String> { __nm_konst(16920284479041664742u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd484d8cd", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd484d8cd__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd8a5f4bd__nm_init() -> Arc<String> {
return Arc::new(String::from(":invoker"));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd8a5f4bd() -> Arc<String> { __nm_konst(16966447561065414278u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd8a5f4bd", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kd8a5f4bd__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_ke920b8ee__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_ke920b8ee() -> Tstrata_types_ErrorKind { __nm_konst(4127469767434844308u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_ke920b8ee", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_ke920b8ee__nm_init) }

fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kf6e3f2ca__nm_init() -> Arc<String> {
return Arc::new(String::from("a signed-in person the invokers name, holding tenant-operation-invoke as every signed-in person does"));
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kf6e3f2ca() -> Arc<String> { __nm_konst(6032963296986206046u64, "k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kf6e3f2ca", k_strata_kernel_operations_stage_invoker_0c14e9a8_u_kf6e3f2ca__nm_init) }

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstrata_types_TenantOperationDef, mut a4: Tstd_Map_7ba94ddd, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_75b16f8d {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_Principal;
let mut x_3: Tstrata_types_Timestamp;
let mut x_4: Tstd_Option_36a743c9;
let mut r_159: Tstd_Tuple2_75b16f8d;
t_0 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k4a1f91e0();
x_1 = __nm_cat(t_0, &*{a2.f_0});
x_2 = a1.f_1;
x_3 = a1.f_3;
x_4 = a3.f_4;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
let mut t_5: Tstrata_types_Result_0fb4ac60;
t_5 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k73b2843e();
r_159 = Tstd_Tuple2_75b16f8d { f_0: t_5, f_1: a5 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
let mut v_6: Tstrata_types_TenantOperationSubject;
v_6 = __f0;
r_159 = k_strata_kernel_operations_stage_subject_4dc94d13_u_o0(x_1, a4, v_6, a5, a0, x_2, x_3);
}
_ => {
__nm_trap();
}
}
}
return r_159;
}

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22() -> Arc<String> { __nm_konst(17608873799935070707u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22", k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k47fe2a19__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k47fe2a19() -> Tstrata_types_ErrorKind { __nm_konst(18204107815412946565u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_k47fe2a19", k_strata_kernel_operations_stage_subject_4dc94d13_u_k47fe2a19__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k4a1f91e0__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k4a1f91e0() -> Arc<String> { __nm_konst(14879453986759201532u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_k4a1f91e0", k_strata_kernel_operations_stage_subject_4dc94d13_u_k4a1f91e0__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k73b2843e__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_0)) };
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k73b2843e() -> Tstrata_types_Result_0fb4ac60 { __nm_konst(7225549780349437595u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_k73b2843e", k_strata_kernel_operations_stage_subject_4dc94d13_u_k73b2843e__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k8ae197b7__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k8ae197b7() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(10388888837340786653u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_k8ae197b7", k_strata_kernel_operations_stage_subject_4dc94d13_u_k8ae197b7__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k9fd5cc93__nm_init() -> Arc<String> {
return Arc::new(String::from(":self_action"));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_k9fd5cc93() -> Arc<String> { __nm_konst(894279266156279232u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_k9fd5cc93", k_strata_kernel_operations_stage_subject_4dc94d13_u_k9fd5cc93__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kaac02ddd__nm_init() -> Arc<String> {
return Arc::new(String::from(" names another person in "));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kaac02ddd() -> Arc<String> { __nm_konst(13110823005113481108u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_kaac02ddd", k_strata_kernel_operations_stage_subject_4dc94d13_u_kaac02ddd__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kab459422__nm_init() -> Arc<String> {
return Arc::new(String::from(" is readable by the invoker"));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kab459422() -> Arc<String> { __nm_konst(12104707362226504106u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_kab459422", k_strata_kernel_operations_stage_subject_4dc94d13_u_kab459422__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1a8d1cb__nm_init() -> Arc<String> {
return Arc::new(String::from(":subject"));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1a8d1cb() -> Arc<String> { __nm_konst(3816023108307954084u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1a8d1cb", k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1a8d1cb__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1e521ab__nm_init() -> Arc<String> {
return Arc::new(String::from("; a person does not act on their own record"));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1e521ab() -> Arc<String> { __nm_konst(14372539063737702369u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1e521ab", k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1e521ab__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_ked86702c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_ked86702c() -> Tstrata_types_ErrorKind { __nm_konst(445364858714166479u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_ked86702c", k_strata_kernel_operations_stage_subject_4dc94d13_u_ked86702c__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kf1970c06__nm_init() -> Arc<String> {
return Arc::new(String::from(" names the invoker in "));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kf1970c06() -> Arc<String> { __nm_konst(6591030070764077325u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_kf1970c06", k_strata_kernel_operations_stage_subject_4dc94d13_u_kf1970c06__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kf4651a14__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kf4651a14() -> Arc<String> { __nm_konst(7382978125303766294u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_kf4651a14", k_strata_kernel_operations_stage_subject_4dc94d13_u_kf4651a14__nm_init) }

fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kf6e284a2__nm_init() -> Arc<String> {
return Arc::new(String::from(" named by the input "));
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_kf6e284a2() -> Arc<String> { __nm_konst(3895075311933468065u64, "k_strata_kernel_operations_stage_subject_4dc94d13_u_kf6e284a2", k_strata_kernel_operations_stage_subject_4dc94d13_u_kf6e284a2__nm_init) }

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_o0(mut x_1: Arc<String>, mut a4: Tstd_Map_7ba94ddd, mut v_6: Tstrata_types_TenantOperationSubject, mut a5: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_kernel_rules_Lookup, mut x_2: Tstrata_types_Principal, mut x_3: Tstrata_types_Timestamp) -> Tstd_Tuple2_75b16f8d {
let mut t_7: Arc<String>;
let mut x_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_10: Tstd_Option_c822ccc5;
let mut r_158: Tstd_Tuple2_75b16f8d;
let mut r_159: Tstd_Tuple2_75b16f8d;
t_7 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1a8d1cb();
x_8 = __nm_cat(x_1.clone(), &*{t_7});
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_10 = k_std_map_get_ede6dc89_u(t_9, a4, v_6.f_1.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_DomainError;
let mut t_19: Tstrata_types_Result_0fb4ac60;
t_11 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k47fe2a19();
t_12 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kf4651a14();
t_13 = v_6.f_0.f_0;
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kf6e284a2();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{v_6.f_1});
t_18 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_11, x_8, t_17);
t_19 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_18)) };
r_158 = Tstd_Tuple2_75b16f8d { f_0: t_19, f_1: a5 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_20: Tstrata_types_Value;
v_20 = __f0;
r_158 = k_strata_kernel_operations_stage_subject_4dc94d13_u_o1(v_20, a0, v_6, x_8, a5, x_2, x_3, x_1);
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
return r_159;
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u_o1(mut v_20: Tstrata_types_Value, mut a0: Tstrata_kernel_rules_Lookup, mut v_6: Tstrata_types_TenantOperationSubject, mut x_8: Arc<String>, mut a5: Arc<Vec<Tstrata_types_Check>>, mut x_2: Tstrata_types_Principal, mut x_3: Tstrata_types_Timestamp, mut x_1: Arc<String>) -> Tstd_Tuple2_75b16f8d {
let mut r_157: Tstd_Tuple2_75b16f8d;
let mut r_158: Tstd_Tuple2_75b16f8d;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_70: Tstrata_types_RecordId;
let mut x_71: Tstrata_types_Result_0fb4ac60;
let mut r_146: Tstd_Tuple2_75b16f8d;
v_70 = __f0;
x_71 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), v_6.f_0.clone(), v_70.clone());
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_72: Tstd_Option_f8e46209;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Big;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Tstrata_types_Check;
let mut x_82: Arc<Vec<Tstrata_types_Check>>;
let mut r_84: Tstrata_types_Result_c4a3b3f7;
let mut r_143: Tstd_Tuple2_75b16f8d;
v_72 = __f0;
t_73 = v_6.f_0.f_0.clone();
t_74 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22();
t_75 = __nm_cat(t_73, &*{t_74});
t_76 = __nm_bofu(((v_70.f_0.clone()) as u128));
t_77 = __nm_bdec(t_76);
t_78 = __nm_cat(t_75, &*{t_77});
t_79 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kab459422();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_8.clone(), t_80);
x_82 = { let mut __t = a5.clone(); let __v = t_81; __nm_push("strata.kernel.operations.stage_subject", &mut __t, __v); __t };
{ let __nm_s = v_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_84 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k8ae197b7();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_83: Tstrata_types_Record;
v_83 = __f0.clone();
r_84 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, x_2.clone(), v_83, x_3);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_85: u8;
let mut r_140: Tstd_Tuple2_75b16f8d;
v_85 = __f0;
if (v_85) != 0 {
let mut r_130: Tstd_Tuple2_75b16f8d;
{ let __nm_s = v_6.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_86: Tstrata_types_Result_0fb4ac60;
t_86 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_72)) };
r_130 = Tstd_Tuple2_75b16f8d { f_0: t_86, f_1: x_82 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_87: Tstrata_types_FieldId;
let mut r_129: Tstd_Tuple2_75b16f8d;
v_87 = __f0;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_90: Tstrata_types_PrincipalId;
let mut r_128: Tstd_Tuple2_75b16f8d;
v_90 = __f0;
{ let __nm_s = v_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_91: Tstrata_types_Result_0fb4ac60;
t_91 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_72)) };
r_128 = Tstd_Tuple2_75b16f8d { f_0: t_91, f_1: x_82 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_92: Tstrata_types_Record;
let mut t_93: Tstrata_types_Value;
let mut x_94: Tstd_Option_ac72a09a;
let mut r_96: u8;
let mut r_127: Tstd_Tuple2_75b16f8d;
v_92 = __f0.clone();
t_93 = k_strata_kernel_state_Record_get_4ef205d7_u(v_92, v_87.clone());
x_94 = k_strata_kernel_types_Value_as_str_0cf6370d(t_93);
{ let __nm_s = x_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_95: Arc<String>;
v_95 = __f0;
r_96 = __nm_seq(&*{v_95}, &*{v_90.f_0});
}
_ => {
__nm_trap();
}
}
}
if (r_96) != 0 {
let mut t_97: Tstrata_types_ErrorKind;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Big;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Tstrata_types_DomainError;
let mut t_112: Tstrata_types_Result_0fb4ac60;
t_97 = k_strata_kernel_operations_stage_subject_4dc94d13_u_ked86702c();
t_98 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k9fd5cc93();
t_99 = __nm_cat(x_1, &*{t_98});
t_100 = v_6.f_0.f_0;
t_101 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = __nm_bofu(((v_70.f_0) as u128));
t_104 = __nm_bdec(t_103);
t_105 = __nm_cat(t_102, &*{t_104});
t_106 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kf1970c06();
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = __nm_cat(t_107, &*{v_87.f_0});
t_109 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kd1e521ab();
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_operations_refusal_7ee76be5_u(x_82.clone(), t_97, t_99, t_110);
t_112 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_111)) };
r_127 = Tstd_Tuple2_75b16f8d { f_0: t_112, f_1: x_82 };
} else {
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Big;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Tstrata_types_Check;
let mut x_125: Arc<Vec<Tstrata_types_Check>>;
let mut t_126: Tstrata_types_Result_0fb4ac60;
t_113 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k9fd5cc93();
t_114 = __nm_cat(x_1, &*{t_113});
t_115 = v_6.f_0.f_0;
t_116 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22();
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = __nm_bofu(((v_70.f_0) as u128));
t_119 = __nm_bdec(t_118);
t_120 = __nm_cat(t_117, &*{t_119});
t_121 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kaac02ddd();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = __nm_cat(t_122, &*{v_87.f_0});
t_124 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_114, t_123);
x_125 = { let mut __t = x_82; let __v = t_124; __nm_push("strata.kernel.operations.stage_subject", &mut __t, __v); __t };
t_126 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_72)) };
r_127 = Tstd_Tuple2_75b16f8d { f_0: t_126, f_1: x_125 };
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
let mut t_88: Tstrata_types_Result_0fb4ac60;
t_88 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_72)) };
r_129 = Tstd_Tuple2_75b16f8d { f_0: t_88, f_1: x_82 };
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
r_140 = r_130;
} else {
let mut t_131: Tstrata_types_ErrorKind;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Big;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Tstrata_types_DomainError;
let mut t_139: Tstrata_types_Result_0fb4ac60;
t_131 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k47fe2a19();
t_132 = v_6.f_0.f_0;
t_133 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k22e09b22();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = __nm_bofu(((v_70.f_0) as u128));
t_136 = __nm_bdec(t_135);
t_137 = __nm_cat(t_134, &*{t_136});
t_138 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_131, x_8, t_137);
t_139 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_138)) };
r_140 = Tstd_Tuple2_75b16f8d { f_0: t_139, f_1: a5 };
}
r_143 = r_140;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_141: Tstrata_types_DomainError;
let mut t_142: Tstrata_types_Result_0fb4ac60;
v_141 = __f0;
t_142 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_141)) };
r_143 = Tstd_Tuple2_75b16f8d { f_0: t_142, f_1: a5 };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_143;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_144: Tstrata_types_DomainError;
let mut t_145: Tstrata_types_Result_0fb4ac60;
v_144 = __f0;
t_145 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_144)) };
r_146 = Tstd_Tuple2_75b16f8d { f_0: t_145, f_1: a5 };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_146;
}
_ => {
let mut t_21: Tstrata_types_ErrorKind;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_DomainError;
let mut t_29: Tstrata_types_Result_0fb4ac60;
t_21 = k_strata_kernel_operations_stage_subject_4dc94d13_u_k47fe2a19();
t_22 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kf4651a14();
t_23 = v_6.f_0.f_0;
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = k_strata_kernel_operations_stage_subject_4dc94d13_u_kf6e284a2();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_cat(t_26, &*{v_6.f_1});
t_28 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_21, x_8, t_27);
t_29 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_28)) };
r_157 = Tstd_Tuple2_75b16f8d { f_0: t_29, f_1: a5 };
}
}
}
r_158 = r_157;
return r_158;
}

pub fn k_strata_kernel_operations_step_id_655837f6(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
return k_strata_kernel_definitions_step_id_65e9c68b(a0);
}

pub fn k_strata_kernel_operations_valid_key_9f6d50d4(mut a0: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut t_6: u8;
let mut r_12: u8;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
t_3 = Big::S(128i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_5 = __nm_blt(t_3, t_4);
t_6 = ((t_2) | (t_5));
if (t_6) != 0 {
r_12 = 0u8;
} else {
let mut t_10: Arc<dyn Fn(u8) -> u8>;
let mut t_11: Arc<Vec<u8>>;
t_10 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_kernel_operations_valid_key_9f6d50d4_l_7(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_11 = k_std_str_bytes_33c0a508(a0);
r_12 = k_std_array_all_2c953a97_u(t_10, t_11);
}
return r_12;
}

pub fn k_strata_kernel_operations_valid_key_9f6d50d4_l_7(mut a0: u8) -> u8 {
let mut t_8: u8;
let mut t_9: u8;
t_8 = (((33u8) <= (a0)) as u8);
t_9 = (((a0) <= (126u8)) as u8);
return ((t_8) & (t_9));
}

pub fn k_strata_kernel_retention_DAY_MS_182bea12(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_retention_cutoff_c18b6553_u(mut a0: Tstrata_types_RetentionRule, mut a1: Tstrata_types_Timestamp) -> i64 {
let mut t_0: Big;
let mut t_1: i64;
let mut t_2: Big;
let mut x_3: Big;
let mut t_4: Big;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: u8;
let mut r_8: Big;
t_0 = __nm_bofu(((a0.f_0) as u128));
t_1 = k_strata_kernel_retention_DAY_MS_182bea12(0u8);
t_2 = __nm_bofs(((t_1) as i128));
x_3 = __nm_bmul(t_0, t_2);
t_4 = __nm_bofs(((a1.f_0) as i128));
x_5 = __nm_bsub(t_4, x_3);
t_6 = k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253();
t_7 = __nm_blt(x_5.clone(), t_6);
if (t_7) != 0 {
r_8 = k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253();
} else {
r_8 = x_5;
}
if (((__nm_blt(r_8.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), r_8.clone())))) != 0 {
__nm_fail("strata.kernel.retention.cutoff", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
return ((__nm_btos(r_8)) as i64);
}

fn k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253() -> Big { __nm_konst(14822015220697199930u64, "k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253", k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253__nm_init) }

pub fn k_strata_kernel_retention_decide_ed997a8e_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_ObjectTypeId, mut a3: Arc<Vec<Tstrata_types_RecordId>>) -> Tstrata_types_Result_8e5aa5ab {
let mut r_1: u8;
let mut r_166: Tstrata_types_Result_8e5aa5ab;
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
r_166 = k_strata_kernel_retention_decide_ed997a8e_u_o0(a0, a3, a2, a1);
} else {
let mut t_162: Tstrata_types_ErrorKind;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Tstrata_types_DomainError;
t_162 = k_strata_kernel_retention_decide_ed997a8e_u_k845529ef();
t_163 = k_strata_kernel_retention_decide_ed997a8e_u_k970a4cc7();
t_164 = k_strata_kernel_retention_decide_ed997a8e_u_kbc15a59b();
t_165 = k_strata_kernel_retention_refuse_9bfe1053_u(t_162, t_163, t_164);
r_166 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_165)) };
}
return r_166;
}

fn k_strata_kernel_retention_decide_ed997a8e_u_k0b00da46__nm_init() -> Arc<String> {
return Arc::new(String::from(": its retention has not ended"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k0b00da46() -> Arc<String> { __nm_konst(17974029858030287268u64, "k_strata_kernel_retention_decide_ed997a8e_u_k0b00da46", k_strata_kernel_retention_decide_ed997a8e_u_k0b00da46__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k0b589fa3__nm_init() -> Tstrata_types_Result_20cd49ee {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_2: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Tstd_Tuple4_0b32b26f;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_3 = Arc::new(Vec::<Arc<String>>::new());
t_4 = Tstd_Tuple4_0b32b26f { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
return Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_4)) };
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k0b589fa3() -> Tstrata_types_Result_20cd49ee { __nm_konst(13153168228156222033u64, "k_strata_kernel_retention_decide_ed997a8e_u_k0b589fa3", k_strata_kernel_retention_decide_ed997a8e_u_k0b589fa3__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k1b6d76fc__nm_init() -> Arc<String> {
return Arc::new(String::from("retention:object_exists"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k1b6d76fc() -> Arc<String> { __nm_konst(8431026156763572219u64, "k_strata_kernel_retention_decide_ed997a8e_u_k1b6d76fc", k_strata_kernel_retention_decide_ed997a8e_u_k1b6d76fc__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k25594d8b__nm_init() -> Arc<String> {
return Arc::new(String::from("the system retention principal decides"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k25594d8b() -> Arc<String> { __nm_konst(16547567970679397257u64, "k_strata_kernel_retention_decide_ed997a8e_u_k25594d8b", k_strata_kernel_retention_decide_ed997a8e_u_k25594d8b__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k290c050a__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k290c050a() -> Arc<String> { __nm_konst(17059635767372015591u64, "k_strata_kernel_retention_decide_ed997a8e_u_k290c050a", k_strata_kernel_retention_decide_ed997a8e_u_k290c050a__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k3559c321__nm_init() -> Arc<String> {
return Arc::new(String::from("retention:type_has_a_rule"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k3559c321() -> Arc<String> { __nm_konst(11591934523146457477u64, "k_strata_kernel_retention_decide_ed997a8e_u_k3559c321", k_strata_kernel_retention_decide_ed997a8e_u_k3559c321__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k55f7e519__nm_init() -> Arc<String> {
return Arc::new(String::from(" kept"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k55f7e519() -> Arc<String> { __nm_konst(17904950053958593562u64, "k_strata_kernel_retention_decide_ed997a8e_u_k55f7e519", k_strata_kernel_retention_decide_ed997a8e_u_k55f7e519__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k5ec821b0__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no retention"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k5ec821b0() -> Arc<String> { __nm_konst(9962347746549634773u64, "k_strata_kernel_retention_decide_ed997a8e_u_k5ec821b0", k_strata_kernel_retention_decide_ed997a8e_u_k5ec821b0__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k72fec864__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k72fec864() -> Arc<String> { __nm_konst(17638716396370235152u64, "k_strata_kernel_retention_decide_ed997a8e_u_k72fec864", k_strata_kernel_retention_decide_ed997a8e_u_k72fec864__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k74bbe31f__nm_init() -> Arc<String> {
return Arc::new(String::from(" records are deleted in one decision"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k74bbe31f() -> Arc<String> { __nm_konst(15879736717416060904u64, "k_strata_kernel_retention_decide_ed997a8e_u_k74bbe31f", k_strata_kernel_retention_decide_ed997a8e_u_k74bbe31f__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k7cd5fcc5__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k7cd5fcc5() -> Tstrata_types_ErrorKind { __nm_konst(218100256014534444u64, "k_strata_kernel_retention_decide_ed997a8e_u_k7cd5fcc5", k_strata_kernel_retention_decide_ed997a8e_u_k7cd5fcc5__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k7f57f9e3__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k7f57f9e3() -> Tstd_Option_ac72a09a { __nm_konst(13798025568488225847u64, "k_strata_kernel_retention_decide_ed997a8e_u_k7f57f9e3", k_strata_kernel_retention_decide_ed997a8e_u_k7f57f9e3__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k845529ef__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k845529ef() -> Tstrata_types_ErrorKind { __nm_konst(1067218259845272877u64, "k_strata_kernel_retention_decide_ed997a8e_u_k845529ef", k_strata_kernel_retention_decide_ed997a8e_u_k845529ef__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k936a70f9__nm_init() -> Arc<String> {
return Arc::new(String::from("retention:period_ended"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k936a70f9() -> Arc<String> { __nm_konst(6595541265378715913u64, "k_strata_kernel_retention_decide_ed997a8e_u_k936a70f9", k_strata_kernel_retention_decide_ed997a8e_u_k936a70f9__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k96abdcf8__nm_init() -> Arc<String> {
return Arc::new(String::from("at most "));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k96abdcf8() -> Arc<String> { __nm_konst(9064892118472283841u64, "k_strata_kernel_retention_decide_ed997a8e_u_k96abdcf8", k_strata_kernel_retention_decide_ed997a8e_u_k96abdcf8__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k970a4cc7__nm_init() -> Arc<String> {
return Arc::new(String::from("retention:system_only"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k970a4cc7() -> Arc<String> { __nm_konst(5062300405206536382u64, "k_strata_kernel_retention_decide_ed997a8e_u_k970a4cc7", k_strata_kernel_retention_decide_ed997a8e_u_k970a4cc7__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_k9b1c23a4__nm_init() -> Tstrata_types_Result_6ca7fa5c {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_0)) };
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_k9b1c23a4() -> Tstrata_types_Result_6ca7fa5c { __nm_konst(15797552701010064467u64, "k_strata_kernel_retention_decide_ed997a8e_u_k9b1c23a4", k_strata_kernel_retention_decide_ed997a8e_u_k9b1c23a4__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_kb0e896b6__nm_init() -> Arc<String> {
return Arc::new(String::from(": the type is append-only"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_kb0e896b6() -> Arc<String> { __nm_konst(14023630994629503951u64, "k_strata_kernel_retention_decide_ed997a8e_u_kb0e896b6", k_strata_kernel_retention_decide_ed997a8e_u_kb0e896b6__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_kbc15a59b__nm_init() -> Arc<String> {
return Arc::new(String::from("only the system retention principal deletes records whose retention has ended"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_kbc15a59b() -> Arc<String> { __nm_konst(3235548300845889309u64, "k_strata_kernel_retention_decide_ed997a8e_u_kbc15a59b", k_strata_kernel_retention_decide_ed997a8e_u_kbc15a59b__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_kc6ec4d8f__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_kc6ec4d8f() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(18310423593917911971u64, "k_strata_kernel_retention_decide_ed997a8e_u_kc6ec4d8f", k_strata_kernel_retention_decide_ed997a8e_u_kc6ec4d8f__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3() -> Arc<String> { __nm_konst(10995439449212669716u64, "k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3", k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_ke9032d8d__nm_init() -> Arc<String> {
return Arc::new(String::from(" deleted, "));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_ke9032d8d() -> Arc<String> { __nm_konst(7207901414457675509u64, "k_strata_kernel_retention_decide_ed997a8e_u_ke9032d8d", k_strata_kernel_retention_decide_ed997a8e_u_ke9032d8d__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_kea1dac0b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_kea1dac0b() -> Tstrata_types_ErrorKind { __nm_konst(4419154143129571189u64, "k_strata_kernel_retention_decide_ed997a8e_u_kea1dac0b", k_strata_kernel_retention_decide_ed997a8e_u_kea1dac0b__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_kf9411381__nm_init() -> Arc<String> {
return Arc::new(String::from("retention:batch"));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_kf9411381() -> Arc<String> { __nm_konst(5946664317323688884u64, "k_strata_kernel_retention_decide_ed997a8e_u_kf9411381", k_strata_kernel_retention_decide_ed997a8e_u_kf9411381__nm_init) }

fn k_strata_kernel_retention_decide_ed997a8e_u_kff452f97__nm_init() -> Arc<String> {
return Arc::new(String::from(": still referred to by "));
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_kff452f97() -> Arc<String> { __nm_konst(12017070530548391018u64, "k_strata_kernel_retention_decide_ed997a8e_u_kff452f97", k_strata_kernel_retention_decide_ed997a8e_u_kff452f97__nm_init) }

pub fn k_strata_kernel_retention_decide_ed997a8e_u_o0(mut a0: Tstrata_kernel_rules_Lookup, mut a3: Arc<Vec<Tstrata_types_RecordId>>, mut a2: Tstrata_types_ObjectTypeId, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_8e5aa5ab {
let mut x_2: Tstrata_types_TenantState;
let mut x_3: Tstrata_types_TenantSchema;
let mut x_4: Tstd_Map_8000f1a8;
let mut x_5: Big;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_7: Tstd_Option_c840c1c2;
let mut r_161: Tstrata_types_Result_8e5aa5ab;
let mut r_166: Tstrata_types_Result_8e5aa5ab;
x_2 = a0.f_0.clone();
x_3 = x_2.f_5;
x_4 = x_3.f_1.clone();
x_5 = __nm_bofu((((a3.len() as u64)) as u128));
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_7 = k_std_map_get_72d7be2b_u(t_6, x_4, a2.clone());
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_DomainError;
t_8 = k_strata_kernel_retention_decide_ed997a8e_u_kea1dac0b();
t_9 = k_strata_kernel_retention_decide_ed997a8e_u_k1b6d76fc();
t_10 = k_strata_kernel_retention_decide_ed997a8e_u_k290c050a();
t_11 = __nm_cat(t_10, &*{a2.f_0});
t_12 = k_strata_kernel_retention_refuse_9bfe1053_u(t_8, t_9, t_11);
r_161 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_12)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_13: Tstrata_types_ObjectTypeDef;
v_13 = __f0;
r_161 = k_strata_kernel_retention_decide_ed997a8e_u_o1(v_13, a2, x_5, a3, a0, a1, x_3);
}
_ => {
__nm_trap();
}
}
}
r_166 = r_161;
return r_166;
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_o1(mut v_13: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_ObjectTypeId, mut x_5: Big, mut a3: Arc<Vec<Tstrata_types_RecordId>>, mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut x_3: Tstrata_types_TenantSchema) -> Tstrata_types_Result_8e5aa5ab {
let mut r_160: Tstrata_types_Result_8e5aa5ab;
let mut r_161: Tstrata_types_Result_8e5aa5ab;
{ let __nm_s = v_13.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
let mut t_14: Tstrata_types_ErrorKind;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_DomainError;
t_14 = k_strata_kernel_retention_decide_ed997a8e_u_k7cd5fcc5();
t_15 = k_strata_kernel_retention_decide_ed997a8e_u_k3559c321();
t_16 = k_strata_kernel_retention_decide_ed997a8e_u_k5ec821b0();
t_17 = __nm_cat(a2.f_0, &*{t_16});
t_18 = k_strata_kernel_retention_refuse_9bfe1053_u(t_14, t_15, t_17);
r_160 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_18)) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
r_160 = k_strata_kernel_retention_decide_ed997a8e_u_o2(x_5, a3, a0, a2, v_13, a1, x_3);
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
return r_161;
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_o2(mut x_5: Big, mut a3: Arc<Vec<Tstrata_types_RecordId>>, mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut v_13: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Context, mut x_3: Tstrata_types_TenantSchema) -> Tstrata_types_Result_8e5aa5ab {
let mut t_20: Big;
let mut t_21: u8;
let mut r_159: Tstrata_types_Result_8e5aa5ab;
let mut r_160: Tstrata_types_Result_8e5aa5ab;
t_20 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_21 = __nm_blt(t_20, x_5);
if (t_21) != 0 {
let mut t_22: Tstrata_types_ErrorKind;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Big;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_DomainError;
t_22 = k_strata_kernel_retention_decide_ed997a8e_u_k7cd5fcc5();
t_23 = k_strata_kernel_retention_decide_ed997a8e_u_kf9411381();
t_24 = k_strata_kernel_retention_decide_ed997a8e_u_k96abdcf8();
t_25 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_retention_decide_ed997a8e_u_k74bbe31f();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_retention_refuse_9bfe1053_u(t_22, t_23, t_29);
r_159 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_30)) };
} else {
r_159 = k_strata_kernel_retention_decide_ed997a8e_u_o3(a3, a0, a2, v_13, a1, x_3);
}
r_160 = r_159;
return r_160;
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_o3(mut a3: Arc<Vec<Tstrata_types_RecordId>>, mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut v_13: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Context, mut x_3: Tstrata_types_TenantSchema) -> Tstrata_types_Result_8e5aa5ab {
let mut t_31: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_32: Tstd_Set_bfa29576;
let mut t_33: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_34: Tstrata_types_Result_20cd49ee;
let mut t_35: Tstrata_types_Result_20cd49ee;
let mut t_37: u64;
let mut t_38: u64;
let mut x_133: Tstrata_types_Result_20cd49ee;
let mut r_158: Tstrata_types_Result_8e5aa5ab;
let mut r_159: Tstrata_types_Result_8e5aa5ab;
t_31 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_32 = k_std_set_of_array_fe1d3d68_u(t_31, a3);
t_33 = k_std_set_elements_2ae49379(t_32);
t_34 = k_strata_kernel_retention_decide_ed997a8e_u_k0b589fa3();
t_35 = t_34;
t_37 = 0u64;
t_38 = (t_33.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.retention.decide");
let mut t_36: Tstrata_types_RecordId;
let mut r_132: Tstrata_types_Result_20cd49ee;
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = t_33[__nm_ix(t_37)].clone();
{ let __nm_s = t_35.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_20cd49ee::C0(__f0) => {
let mut v_40: Tstd_Tuple4_0b32b26f;
v_40 = __f0.clone();
r_132 = k_strata_kernel_retention_decide_ed997a8e_u_o4(a0.clone(), a2.clone(), t_36, v_40, v_13.clone(), a1.clone(), x_3.clone());
}
__nm_Tstrata_types_Result_20cd49ee::C1(__f0) => {
r_132 = t_35;
}
_ => {
__nm_trap();
}
}
}
t_35 = r_132;
t_37 = (t_37).wrapping_add(1u64);
}
x_133 = t_35;
{ let __nm_s = x_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_20cd49ee::C0(__f0) => {
let mut v_134: Tstd_Tuple4_0b32b26f;
v_134 = __f0;
r_158 = k_strata_kernel_retention_decide_ed997a8e_u_o5(v_134, a2);
}
__nm_Tstrata_types_Result_20cd49ee::C1(__f0) => {
let mut v_157: Tstrata_types_DomainError;
v_157 = __f0;
r_158 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(v_157)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
return r_159;
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_o4(mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut t_36: Tstrata_types_RecordId, mut v_40: Tstd_Tuple4_0b32b26f, mut v_13: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Context, mut x_3: Tstrata_types_TenantSchema) -> Tstrata_types_Result_20cd49ee {
let mut t_41: Tstrata_types_Result_0fb4ac60;
let mut r_130: Tstrata_types_Result_20cd49ee;
let mut r_132: Tstrata_types_Result_20cd49ee;
t_41 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), a2.clone(), t_36.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_42: Tstd_Option_f8e46209;
let mut r_128: Tstrata_types_Result_20cd49ee;
v_42 = __f0;
{ let __nm_s = v_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_128 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(v_40)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_43: Tstrata_types_Record;
let mut r_45: u8;
let mut r_127: Tstrata_types_Result_20cd49ee;
v_43 = __f0;
{ let __nm_s = v_13.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_45 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_44: u8;
v_44 = __f0.clone();
r_45 = v_44;
}
_ => {
__nm_trap();
}
}
}
if (r_45) != 0 {
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Big;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<Vec<Arc<String>>>;
let mut t_54: Tstd_Tuple4_0b32b26f;
t_46 = k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3();
t_47 = __nm_cat(a2.f_0, &*{t_46});
t_48 = __nm_bofu(((t_36.f_0) as u128));
t_49 = __nm_bdec(t_48);
t_50 = __nm_cat(t_47, &*{t_49});
t_51 = k_strata_kernel_retention_decide_ed997a8e_u_kb0e896b6();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = { let mut __t = v_40.f_3; let __v = t_52; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_54 = Tstd_Tuple4_0b32b26f { f_0: v_40.f_0, f_1: v_40.f_1, f_2: v_40.f_2, f_3: t_53 };
r_127 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_54)) };
} else {
let mut t_55: u8;
let mut t_56: u8;
let mut r_126: Tstrata_types_Result_20cd49ee;
t_55 = k_strata_kernel_retention_ended_a1e8debd_u(v_13.clone(), v_43.clone(), a1.f_3);
t_56 = ((t_55) ^ (1u8));
if (t_56) != 0 {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Big;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<Vec<Arc<String>>>;
let mut t_65: Tstd_Tuple4_0b32b26f;
t_57 = k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3();
t_58 = __nm_cat(a2.f_0, &*{t_57});
t_59 = __nm_bofu(((t_36.f_0) as u128));
t_60 = __nm_bdec(t_59);
t_61 = __nm_cat(t_58, &*{t_60});
t_62 = k_strata_kernel_retention_decide_ed997a8e_u_k0b00da46();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = { let mut __t = v_40.f_3; let __v = t_63; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_65 = Tstd_Tuple4_0b32b26f { f_0: v_40.f_0, f_1: v_40.f_1, f_2: v_40.f_2, f_3: t_64 };
r_126 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_65)) };
} else {
let mut t_66: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
let mut t_67: Tstrata_types_Result_6ca7fa5c;
let mut t_68: Tstrata_types_Result_6ca7fa5c;
let mut t_70: u64;
let mut t_71: u64;
let mut r_125: Tstrata_types_Result_20cd49ee;
t_66 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(x_3, a2.clone());
t_67 = k_strata_kernel_retention_decide_ed997a8e_u_k9b1c23a4();
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.retention.decide");
let mut t_69: Tstd_Tuple3_1c1ab26c;
let mut r_103: Tstrata_types_Result_6ca7fa5c;
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_66[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
let mut v_73: Tstd_Option_ac72a09a;
let mut r_101: Tstrata_types_Result_6ca7fa5c;
v_73 = __f0.clone();
{ let __nm_s = v_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut x_74: Tstrata_types_ObjectTypeId;
let mut x_75: Tstrata_types_FieldId;
let mut t_76: Tstrata_types_Value;
let mut x_77: Tstrata_types_Result_ead41353;
let mut r_99: Tstrata_types_Result_6ca7fa5c;
x_74 = t_69.f_0.f_0;
x_75 = t_69.f_1.f_0;
t_76 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_36.clone())) };
x_77 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_74.clone(), x_75, t_76);
{ let __nm_s = x_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_78: Arc<Vec<Tstrata_types_Record>>;
let mut t_79: Tstd_Option_ac72a09a;
let mut t_80: Tstd_Option_ac72a09a;
let mut t_82: u64;
let mut t_83: u64;
v_78 = __f0;
t_79 = k_strata_kernel_retention_decide_ed997a8e_u_k7f57f9e3();
t_80 = t_79;
t_82 = 0u64;
t_83 = (v_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.retention.decide");
let mut t_81: Tstrata_types_Record;
let mut r_97: Tstd_Option_ac72a09a;
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = v_78[__nm_ix(t_82)].clone();
{ let __nm_s = t_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_85: u8;
let mut t_86: u8;
let mut t_87: u8;
let mut t_88: u8;
let mut r_95: Tstd_Option_ac72a09a;
t_85 = k_strata_types_RecordId_eq_5262f089_u(t_81.f_0.clone(), t_36.clone());
t_86 = k_strata_types_ObjectTypeId_eq_ee014195_u(x_74.clone(), a2.clone());
t_87 = ((t_85) & (t_86));
t_88 = ((t_87) ^ (1u8));
if (t_88) != 0 {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: u64;
let mut t_92: Big;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
t_89 = k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3();
t_90 = __nm_cat(x_74.f_0.clone(), &*{t_89});
t_91 = t_81.f_0.f_0;
t_92 = __nm_bofu(((t_91) as u128));
t_93 = __nm_bdec(t_92);
t_94 = __nm_cat(t_90, &*{t_93});
r_95 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_94)) };
} else {
r_95 = k_strata_kernel_retention_decide_ed997a8e_u_k7f57f9e3();
}
r_97 = r_95;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_97 = t_80;
}
_ => {
__nm_trap();
}
}
}
t_80 = r_97;
t_82 = (t_82).wrapping_add(1u64);
}
r_99 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_80)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_98: Tstrata_types_DomainError;
v_98 = __f0;
r_99 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_101 = t_68;
}
_ => {
__nm_trap();
}
}
}
r_103 = r_101;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
r_103 = t_68;
}
_ => {
__nm_trap();
}
}
}
t_68 = r_103;
t_70 = (t_70).wrapping_add(1u64);
}
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
let mut v_104: Tstd_Option_ac72a09a;
let mut r_123: Tstrata_types_Result_20cd49ee;
v_104 = __f0;
{ let __nm_s = v_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_105: Tstrata_types_DeltaOp;
let mut t_106: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_107: Tstrata_types_Record;
let mut t_108: Tstrata_types_EventBody;
let mut t_109: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_110: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_111: Tstd_Tuple4_0b32b26f;
t_105 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(a2, t_36.clone())) };
t_106 = { let mut __t = v_40.f_0; let __v = t_105; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_107 = k_strata_kernel_retention_without_personal_2fd24d6e_u(v_13, v_43);
t_108 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(t_107)) };
t_109 = { let mut __t = v_40.f_1; let __v = t_108; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_110 = { let mut __t = v_40.f_2; let __v = t_36; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_111 = Tstd_Tuple4_0b32b26f { f_0: t_106, f_1: t_109, f_2: t_110, f_3: v_40.f_3 };
r_123 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_111)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Big;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<Vec<Arc<String>>>;
let mut t_122: Tstd_Tuple4_0b32b26f;
v_112 = __f0;
t_113 = k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3();
t_114 = __nm_cat(a2.f_0, &*{t_113});
t_115 = __nm_bofu(((t_36.f_0) as u128));
t_116 = __nm_bdec(t_115);
t_117 = __nm_cat(t_114, &*{t_116});
t_118 = k_strata_kernel_retention_decide_ed997a8e_u_kff452f97();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_cat(t_119, &*{v_112});
t_121 = { let mut __t = v_40.f_3; let __v = t_120; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_122 = Tstd_Tuple4_0b32b26f { f_0: v_40.f_0, f_1: v_40.f_1, f_2: v_40.f_2, f_3: t_121 };
r_123 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_122)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_123;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
let mut v_124: Tstrata_types_DomainError;
v_124 = __f0;
r_125 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C1(v_124)) };
}
_ => {
__nm_trap();
}
}
}
r_126 = r_125;
}
r_127 = r_126;
}
r_128 = r_127;
}
_ => {
__nm_trap();
}
}
}
r_130 = r_128;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_129: Tstrata_types_DomainError;
v_129 = __f0;
r_130 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C1(v_129)) };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_130;
return r_132;
}

pub fn k_strata_kernel_retention_decide_ed997a8e_u_o5(mut v_134: Tstd_Tuple4_0b32b26f, mut a2: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_8e5aa5ab {
let mut t_135: Arc<Vec<Tstrata_types_Check>>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Tstrata_types_Check;
let mut t_139: Arc<Vec<Tstrata_types_Check>>;
let mut t_140: Arc<String>;
let mut t_141: Big;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Big;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Tstrata_types_Check;
let mut t_154: Arc<Vec<Tstrata_types_Check>>;
let mut t_155: Tstrata_types_Output;
let mut t_156: Tstrata_kernel_retention_Expiry;
let mut r_158: Tstrata_types_Result_8e5aa5ab;
t_135 = k_strata_kernel_retention_decide_ed997a8e_u_kc6ec4d8f();
t_136 = k_strata_kernel_retention_decide_ed997a8e_u_k970a4cc7();
t_137 = k_strata_kernel_retention_decide_ed997a8e_u_k25594d8b();
t_138 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_136, t_137);
t_139 = { let mut __t = t_135; let __v = t_138; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_140 = k_strata_kernel_retention_decide_ed997a8e_u_k936a70f9();
t_141 = __nm_bofu((((v_134.f_2.len() as u64)) as u128));
t_142 = __nm_bdec(t_141);
t_143 = k_strata_kernel_retention_decide_ed997a8e_u_k72fec864();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = __nm_cat(t_144, &*{a2.f_0.clone()});
t_146 = k_strata_kernel_retention_decide_ed997a8e_u_ke9032d8d();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = __nm_bofu((((v_134.f_3.len() as u64)) as u128));
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(t_147, &*{t_149});
t_151 = k_strata_kernel_retention_decide_ed997a8e_u_k55f7e519();
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_140, t_152);
t_154 = { let mut __t = t_139; let __v = t_153; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_155 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C10(a2, v_134.f_2, v_134.f_3)) };
t_156 = Tstrata_kernel_retention_Expiry { f_0: v_134.f_0, f_1: v_134.f_1, f_2: t_154, f_3: t_155 };
r_158 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C0(t_156)) };
return r_158;
}

pub fn k_strata_kernel_retention_ended_a1e8debd_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Timestamp) -> u8 {
let mut r_5: u8;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
let mut v_0: Tstrata_types_RetentionRule;
let mut t_1: Tstd_Option_960e8fd3;
let mut r_4: u8;
v_0 = __f0;
t_1 = k_strata_kernel_retention_start_of_e3f43516_u(v_0.clone(), a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_2: i64;
let mut t_3: i64;
v_2 = __f0;
t_3 = k_strata_kernel_retention_cutoff_c18b6553_u(v_0, a2);
r_4 = (((v_2) <= (t_3)) as u8);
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

pub fn k_strata_kernel_retention_refuse_9bfe1053_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = k_strata_kernel_retention_refuse_9bfe1053_u_k2f2226d4();
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.retention.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

fn k_strata_kernel_retention_refuse_9bfe1053_u_k2f2226d4__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_retention_refuse_9bfe1053_u_k2f2226d4() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(12918201150551337629u64, "k_strata_kernel_retention_refuse_9bfe1053_u_k2f2226d4", k_strata_kernel_retention_refuse_9bfe1053_u_k2f2226d4__nm_init) }

pub fn k_strata_kernel_retention_start_of_e3f43516_u(mut a0: Tstrata_types_RetentionRule, mut a1: Tstrata_types_Record) -> Tstd_Option_960e8fd3 {
let mut r_11: Tstd_Option_960e8fd3;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
let mut t_0: i64;
t_0 = a1.f_4.f_0;
r_11 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_0)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
let mut t_1: i64;
t_1 = a1.f_5.f_0;
r_11 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
let mut v_2: Tstrata_types_FieldId;
let mut t_3: Tstrata_types_Value;
let mut r_10: Tstd_Option_960e8fd3;
v_2 = __f0;
t_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, v_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_7: i64;
v_7 = __f0;
r_10 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_7)) };
}
_ => {
r_10 = k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5();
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

fn k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5__nm_init() -> Tstd_Option_960e8fd3 {
return Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}

pub fn k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5() -> Tstd_Option_960e8fd3 { __nm_konst(14602349388223009356u64, "k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5", k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5__nm_init) }

pub fn k_strata_kernel_retention_without_personal_2fd24d6e_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Tstrata_types_Record {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_1: Tstd_Tuple2_d5b17545;
let mut t_2: Tstd_Tuple2_d5b17545;
let mut t_4: u64;
let mut t_5: u64;
let mut x_15: Tstd_Tuple2_d5b17545;
let mut x_16: Tstd_Map_53439446;
let mut x_17: u8;
let mut r_19: Tstrata_types_Record;
t_0 = k_std_map_entries_c5154c12(a0.f_2);
t_1 = Tstd_Tuple2_d5b17545 { f_0: a1.f_6, f_1: 0u8 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.retention.without_personal");
let mut t_3: Tstd_Tuple2_0a298ea2;
let mut t_7: Tstd_Option_d492c3dc;
let mut r_14: Tstd_Tuple2_d5b17545;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_1.f_7;
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_14 = Tstd_Tuple2_d5b17545 { f_0: t_2.f_0, f_1: t_2.f_1 };
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_8: Tstrata_types_PersonalDeclaration;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_10: Tstd_Map_53439446;
let mut r_12: u8;
let mut t_13: u8;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_map_remove_2e3a8cee_u(t_9, t_2.f_0, t_3.f_0);
{ let __nm_s = v_8.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_12 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_13 = ((t_2.f_1) | (r_12));
r_14 = Tstd_Tuple2_d5b17545 { f_0: t_10, f_1: t_13 };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
x_15 = t_2;
x_16 = x_15.f_0;
x_17 = x_15.f_1;
if (x_17) != 0 {
let mut t_18: Tstd_Option_1e1b3699;
t_18 = k_strata_kernel_retention_without_personal_2fd24d6e_u_k1558a46a();
r_19 = Tstrata_types_Record { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: t_18, f_4: a1.f_4, f_5: a1.f_5, f_6: x_16 };
} else {
r_19 = Tstrata_types_Record { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4, f_5: a1.f_5, f_6: x_16 };
}
return r_19;
}

fn k_strata_kernel_retention_without_personal_2fd24d6e_u_k1558a46a__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_retention_without_personal_2fd24d6e_u_k1558a46a() -> Tstd_Option_1e1b3699 { __nm_konst(9414386126180568786u64, "k_strata_kernel_retention_without_personal_2fd24d6e_u_k1558a46a", k_strata_kernel_retention_without_personal_2fd24d6e_u_k1558a46a__nm_init) }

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

pub fn k_strata_kernel_settings_resolve_93b8e592_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Map_86853304;
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_with_e4981bfc_u(a0, a1, a2, t_0);
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_Principal, mut a3: Tstd_Map_86853304) -> Tstrata_types_SettingResolution {
let mut x_0: Tstrata_types_SettingId;
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut x_2: Tstd_Option_796ac884;
let mut r_46: Tstd_Option_78fcc30a;
let mut x_47: Tstd_Option_78fcc30a;
let mut r_63: Tstd_Option_78fcc30a;
let mut x_64: Tstd_Option_78fcc30a;
let mut r_92: Tstd_Option_78fcc30a;
let mut x_93: Tstd_Option_78fcc30a;
let mut r_97: Tstd_Tuple3_a67ea9f3;
let mut x_98: Tstd_Tuple3_a67ea9f3;
let mut r_100: u64;
let mut t_101: u64;
x_0 = a1.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_c51762f0_u(t_1, a3, x_0.clone());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_3: Tstrata_types_PrincipalId;
v_3 = __f0;
r_46 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o0(a1.clone(), a0.clone(), x_0.clone(), v_3);
}
_ => {
r_46 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
}
}
x_47 = r_46;
{ let __nm_s = x_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
r_63 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o1(a1.clone(), a0.clone(), x_0.clone());
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
r_63 = x_47;
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
r_92 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o2(a1.clone(), x_2.clone());
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
r_92 = x_64;
}
_ => {
__nm_trap();
}
}
}
x_93 = r_92;
{ let __nm_s = x_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78fcc30a::C0 => {
let mut t_94: Tstrata_types_SettingSource;
let mut t_95: Tstd_Option_55a4d743;
t_94 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630();
t_95 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
r_97 = Tstd_Tuple3_a67ea9f3 { f_0: t_94, f_1: t_95, f_2: a1.f_3 };
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
let mut v_96: Tstd_Tuple3_a67ea9f3;
v_96 = __f0;
r_97 = v_96;
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_796ac884::C0 => {
r_100 = 0u64;
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
let mut v_99: Tstrata_kernel_settings_PlatformLevel;
v_99 = __f0;
r_100 = v_99.f_1;
}
_ => {
__nm_trap();
}
}
}
t_101 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, x_0.clone());
return Tstrata_types_SettingResolution { f_0: x_0, f_1: x_98.f_2, f_2: x_98.f_0, f_3: x_98.f_1, f_4: r_100, f_5: t_101 };
}

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7() -> Tstrata_types_SettingLevel { __nm_konst(8591030167542018845u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d() -> Arc<String> { __nm_konst(15843652889406554300u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C2) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75() -> Tstrata_types_SettingSource { __nm_konst(16888800018177775080u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66() -> Tstrata_types_SettingLevel { __nm_konst(15931888420734620114u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907() -> Tstrata_types_SettingLevel { __nm_konst(6383900990370036212u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C4) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f() -> Tstrata_types_SettingSource { __nm_konst(9135873083940609920u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603() -> Tstrata_types_SettingLevel { __nm_konst(10773940628153465063u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C1) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61() -> Tstrata_types_SettingSource { __nm_konst(16113075333767347477u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13__nm_init() -> Tstd_Option_78fcc30a {
return Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13() -> Tstd_Option_78fcc30a { __nm_konst(4520545302249758228u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca__nm_init() -> Tstd_Option_deb35bda {
return Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca() -> Tstd_Option_deb35bda { __nm_konst(5043635894018928981u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630() -> Tstrata_types_SettingSource { __nm_konst(14306845445165203367u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422__nm_init() -> Tstrata_types_SettingSource {
return Tstrata_types_SettingSource { v: Arc::new(__nm_Tstrata_types_SettingSource::C3) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422() -> Tstrata_types_SettingSource { __nm_konst(12983879942379846727u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422__nm_init) }

fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638__nm_init() -> Tstd_Option_55a4d743 {
return Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638() -> Tstd_Option_55a4d743 { __nm_konst(1089303901081848252u64, "k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638", k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638__nm_init) }

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o0(mut a1: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut x_0: Tstrata_types_SettingId, mut v_3: Tstrata_types_PrincipalId) -> Tstd_Option_78fcc30a {
let mut t_4: Tstrata_types_SettingLevel;
let mut t_5: u8;
let mut r_16: Tstd_Option_78fcc30a;
let mut x_17: Tstd_Option_78fcc30a;
let mut r_45: Tstd_Option_78fcc30a;
let mut r_46: Tstd_Option_78fcc30a;
t_4 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7();
t_5 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_4);
if (t_5) != 0 {
let mut r_10: Tstd_Option_deb35bda;
let mut r_15: Tstd_Option_78fcc30a;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_10 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_6: Tstrata_types_SettingValues;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_SettingLevel;
let mut t_9: Arc<String>;
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7();
t_9 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_8, v_3.f_0.clone());
r_10 = k_std_map_get_13336c4e_u(t_7, v_6.f_0, t_9);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_15 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_11: Tstrata_types_SettingOverride;
let mut t_12: Tstrata_types_SettingSource;
let mut t_13: Tstd_Option_55a4d743;
let mut t_14: Tstd_Tuple3_a67ea9f3;
v_11 = __f0;
t_12 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k4b5e779f();
t_13 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
t_14 = Tstd_Tuple3_a67ea9f3 { f_0: t_12, f_1: t_13, f_2: v_11.f_3 };
r_15 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
} else {
r_16 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
x_17 = r_16;
{ let __nm_s = x_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
let mut t_18: Tstrata_types_SettingLevel;
let mut t_19: u8;
let mut r_43: Tstd_Option_78fcc30a;
t_18 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66();
t_19 = k_strata_kernel_settings_is_open_4b796051_u(a1, t_18);
if (t_19) != 0 {
let mut t_20: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_21: Tstd_Option_78fcc30a;
let mut t_22: Tstd_Option_78fcc30a;
let mut t_24: u64;
let mut t_25: u64;
t_20 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.f_5);
t_21 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.settings.resolve_definition");
let mut t_23: Tstrata_types_TeamDef;
let mut r_42: Tstd_Option_78fcc30a;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
let mut t_27: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_28: u8;
let mut r_40: Tstd_Option_78fcc30a;
t_27 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_28 = k_std_set_has_f7dc0dff_u(t_27, t_23.f_2, v_3.clone());
if (t_28) != 0 {
let mut x_29: Arc<String>;
let mut r_34: Tstd_Option_deb35bda;
let mut r_39: Tstd_Option_78fcc30a;
x_29 = t_23.f_0.f_0.clone();
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_34 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_30: Tstrata_types_SettingValues;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Tstrata_types_SettingLevel;
let mut t_33: Arc<String>;
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66();
t_33 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_32, x_29);
r_34 = k_std_map_get_13336c4e_u(t_31, v_30.f_0, t_33);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_39 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_35: Tstrata_types_SettingOverride;
let mut t_36: Tstrata_types_SettingSource;
let mut t_37: Tstd_Option_55a4d743;
let mut t_38: Tstd_Tuple3_a67ea9f3;
v_35 = __f0;
t_36 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdcc81422();
t_37 = Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C1(t_23.f_0)) };
t_38 = Tstd_Tuple3_a67ea9f3 { f_0: t_36, f_1: t_37, f_2: v_35.f_3 };
r_39 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
} else {
r_40 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_42 = r_40;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
r_42 = t_22;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_42;
t_24 = (t_24).wrapping_add(1u64);
}
r_43 = t_22;
} else {
r_43 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_45 = r_43;
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
r_45 = x_17;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
return r_46;
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o1(mut a1: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut x_0: Tstrata_types_SettingId) -> Tstd_Option_78fcc30a {
let mut t_48: Tstrata_types_SettingLevel;
let mut t_49: u8;
let mut r_61: Tstd_Option_78fcc30a;
let mut r_63: Tstd_Option_78fcc30a;
t_48 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907();
t_49 = k_strata_kernel_settings_is_open_4b796051_u(a1, t_48);
if (t_49) != 0 {
let mut r_55: Tstd_Option_deb35bda;
let mut r_60: Tstd_Option_78fcc30a;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_50: Tstrata_types_SettingValues;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_52: Tstrata_types_SettingLevel;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907();
t_53 = a0.f_0.f_0;
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0, t_52, t_53);
r_55 = k_std_map_get_13336c4e_u(t_51, v_50.f_0, t_54);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_60 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_56: Tstrata_types_SettingOverride;
let mut t_57: Tstrata_types_SettingSource;
let mut t_58: Tstd_Option_55a4d743;
let mut t_59: Tstd_Tuple3_a67ea9f3;
v_56 = __f0;
t_57 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k22f3de75();
t_58 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
t_59 = Tstd_Tuple3_a67ea9f3 { f_0: t_57, f_1: t_58, f_2: v_56.f_3 };
r_60 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
} else {
r_61 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_63 = r_61;
return r_63;
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u_o2(mut a1: Tstrata_types_SettingDef, mut x_2: Tstd_Option_796ac884) -> Tstd_Option_78fcc30a {
let mut t_65: Tstrata_types_SettingLevel;
let mut t_66: u8;
let mut r_90: Tstd_Option_78fcc30a;
let mut r_92: Tstd_Option_78fcc30a;
t_65 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603();
t_66 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_65);
if (t_66) != 0 {
let mut r_89: Tstd_Option_78fcc30a;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_796ac884::C0 => {
r_89 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
let mut v_67: Tstrata_kernel_settings_PlatformLevel;
let mut r_88: Tstd_Option_78fcc30a;
v_67 = __f0;
{ let __nm_s = v_67.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_88 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_68: Tstrata_types_Value;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: u8;
let mut r_79: Tstrata_types_Value;
let mut x_80: Tstrata_types_Value;
let mut t_81: Arc<String>;
let mut t_82: Tstd_Option_01f6520e;
let mut r_87: Tstd_Option_78fcc30a;
v_68 = __f0;
t_69 = a1.f_2.f_0.clone();
t_70 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d();
t_71 = __nm_seq(&*{t_69}, &*{t_70});
if (t_71) != 0 {
let mut r_78: Tstrata_types_Value;
{ let __nm_s = v_68.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_73: i64;
v_73 = __f0.clone();
r_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_73)) };
}
_ => {
r_78 = v_68;
}
}
}
r_79 = r_78;
} else {
r_79 = v_68;
}
x_80 = r_79;
t_81 = a1.f_2.f_0;
t_82 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_81, x_80.clone());
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
let mut t_83: Tstrata_types_SettingSource;
let mut t_84: Tstd_Option_55a4d743;
let mut t_85: Tstd_Tuple3_a67ea9f3;
t_83 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61();
t_84 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
t_85 = Tstd_Tuple3_a67ea9f3 { f_0: t_83, f_1: t_84, f_2: x_80 };
r_87 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_85)) };
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
r_87 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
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
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
r_90 = r_89;
} else {
r_90 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
r_92 = r_90;
return r_92;
}

pub fn k_strata_kernel_settings_resolve_with_e4981bfc_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Option_81423e43;
let mut r_4: Tstrata_types_Result_f4719800;
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_1: Tstrata_types_DomainError;
t_1 = k_strata_kernel_settings_unknown_setting_dde98487(a2);
r_4 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_1)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_2: Tstrata_types_SettingDef;
let mut t_3: Tstrata_types_SettingResolution;
v_2 = __f0;
t_3 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(a0, v_2, a1, a3);
r_4 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C0(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487(mut a0: Tstrata_types_SettingId) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
let mut t_4: Arc<Vec<Tstrata_types_Check>>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_Check;
let mut t_9: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_settings_unknown_setting_dde98487_k90db2066();
t_1 = k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17();
t_2 = __nm_cat(t_1, &*{a0.f_0.clone()});
t_3 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, t_2);
t_4 = k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c();
t_5 = k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8();
t_6 = k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17();
t_7 = __nm_cat(t_6, &*{a0.f_0});
t_8 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_5, t_7);
t_9 = { let mut __t = t_4; let __v = t_8; __nm_push("strata.kernel.settings.unknown_setting", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_3, t_9);
}

fn k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17__nm_init() -> Arc<String> {
return Arc::new(String::from("no setting "));
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17() -> Arc<String> { __nm_konst(2208327896448904799u64, "k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17", k_strata_kernel_settings_unknown_setting_dde98487_k27f1aa17__nm_init) }

fn k_strata_kernel_settings_unknown_setting_dde98487_k90db2066__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_k90db2066() -> Tstrata_types_ErrorKind { __nm_konst(17342933960842293692u64, "k_strata_kernel_settings_unknown_setting_dde98487_k90db2066", k_strata_kernel_settings_unknown_setting_dde98487_k90db2066__nm_init) }

fn k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:is_defined"));
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8() -> Arc<String> { __nm_konst(13940189168656570027u64, "k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8", k_strata_kernel_settings_unknown_setting_dde98487_kccd945a8__nm_init) }

fn k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(9926310458492590457u64, "k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c", k_strata_kernel_settings_unknown_setting_dde98487_kf0ae471c__nm_init) }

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

pub fn k_strata_kernel_transition_Draft_new_92826f61_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_rules_Lookup) -> Tstrata_kernel_transition_Draft {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_2: Arc<Vec<Tstrata_types_Effect>>;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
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

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o28(mut a0: Tstrata_types_State, mut v_380: Arc<Vec<Tstrata_types_LedgerPostingRequest>>, mut a2: Tstrata_types_Context, mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_381: Tstrata_types_Result_cbcfbeac;
let mut r_394: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_381 = k_strata_kernel_ledger_decide_intent_5ed19a96_u(a0, v_380, a2.clone());
{ let __nm_s = t_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_382: Tstrata_kernel_ledger_Decided;
let mut t_383: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_384: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_385: Arc<Vec<Tstrata_types_Check>>;
let mut t_386: Tstrata_kernel_transition_Draft;
let mut t_387: Tstrata_types_TransitionResult;
let mut t_388: Tstrata_types_Result_738e0f60;
let mut r_392: Tstrata_types_Result_0c0a3f10;
v_382 = __f0;
t_383 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_382.f_0);
t_384 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_382.f_1);
t_385 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_382.f_2);
t_386 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_383, f_4: t_384, f_5: x_146.f_5, f_6: t_385, f_7: x_146.f_7 };
t_387 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_386, v_382.f_3);
t_388 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_387);
{ let __nm_s = t_388;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_389: Tstrata_types_TransitionResult;
let mut t_390: Tstd_Tuple2_4c634254;
v_389 = __f0;
t_390 = Tstd_Tuple2_4c634254 { f_0: v_389, f_1: a3 };
r_392 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_390)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_391: Tstrata_types_DomainError;
v_391 = __f0;
r_392 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_391)) };
}
_ => {
__nm_trap();
}
}
}
r_394 = r_392;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_393: Tstrata_types_DomainError;
v_393 = __f0;
r_394 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_393)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_394;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o29(mut a0: Tstrata_types_State, mut v_395: Tstrata_types_LedgerTransaction, mut a2: Tstrata_types_Context, mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_396: Tstrata_types_Result_cbcfbeac;
let mut r_409: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_396 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u(a0, v_395, a2.clone());
{ let __nm_s = t_396;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_397: Tstrata_kernel_ledger_Decided;
let mut t_398: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_399: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_400: Arc<Vec<Tstrata_types_Check>>;
let mut t_401: Tstrata_kernel_transition_Draft;
let mut t_402: Tstrata_types_TransitionResult;
let mut t_403: Tstrata_types_Result_738e0f60;
let mut r_407: Tstrata_types_Result_0c0a3f10;
v_397 = __f0;
t_398 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_397.f_0);
t_399 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_397.f_1);
t_400 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_397.f_2);
t_401 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_398, f_4: t_399, f_5: x_146.f_5, f_6: t_400, f_7: x_146.f_7 };
t_402 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_401, v_397.f_3);
t_403 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_402);
{ let __nm_s = t_403;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_404: Tstrata_types_TransitionResult;
let mut t_405: Tstd_Tuple2_4c634254;
v_404 = __f0;
t_405 = Tstd_Tuple2_4c634254 { f_0: v_404, f_1: a3 };
r_407 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_405)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_406: Tstrata_types_DomainError;
v_406 = __f0;
r_407 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_406)) };
}
_ => {
__nm_trap();
}
}
}
r_409 = r_407;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_408: Tstrata_types_DomainError;
v_408 = __f0;
r_409 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_408)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_409;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o30(mut a0: Tstrata_types_State, mut v_410: Tstrata_types_LedgerUnit, mut v_411: Tstrata_types_Timestamp, mut a2: Tstrata_types_Context, mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_412: Tstrata_types_Result_cbcfbeac;
let mut r_425: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_412 = k_strata_kernel_ledger_expiry_decide_3899c10b_u(a0, v_410, v_411, a2.clone());
{ let __nm_s = t_412;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_413: Tstrata_kernel_ledger_Decided;
let mut t_414: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_415: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_416: Arc<Vec<Tstrata_types_Check>>;
let mut t_417: Tstrata_kernel_transition_Draft;
let mut t_418: Tstrata_types_TransitionResult;
let mut t_419: Tstrata_types_Result_738e0f60;
let mut r_423: Tstrata_types_Result_0c0a3f10;
v_413 = __f0;
t_414 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_413.f_0);
t_415 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_413.f_1);
t_416 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_413.f_2);
t_417 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_414, f_4: t_415, f_5: x_146.f_5, f_6: t_416, f_7: x_146.f_7 };
t_418 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_417, v_413.f_3);
t_419 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_418);
{ let __nm_s = t_419;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_420: Tstrata_types_TransitionResult;
let mut t_421: Tstd_Tuple2_4c634254;
v_420 = __f0;
t_421 = Tstd_Tuple2_4c634254 { f_0: v_420, f_1: a3 };
r_423 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_421)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_422: Tstrata_types_DomainError;
v_422 = __f0;
r_423 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_422)) };
}
_ => {
__nm_trap();
}
}
}
r_425 = r_423;
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_424: Tstrata_types_DomainError;
v_424 = __f0;
r_425 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_424)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_425;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o31(mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut v_426: Tstrata_types_ObjectTypeId, mut v_427: Arc<Vec<Tstrata_types_RecordId>>, mut x_146: Tstrata_kernel_transition_Draft, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_428: Tstrata_types_Result_8e5aa5ab;
let mut r_441: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_428 = k_strata_kernel_retention_decide_ed997a8e_u(x_145.clone(), a2.clone(), v_426, v_427);
{ let __nm_s = t_428;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e5aa5ab::C0(__f0) => {
let mut v_429: Tstrata_kernel_retention_Expiry;
let mut t_430: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_431: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_432: Arc<Vec<Tstrata_types_Check>>;
let mut t_433: Tstrata_kernel_transition_Draft;
let mut t_434: Tstrata_types_TransitionResult;
let mut t_435: Tstrata_types_Result_738e0f60;
let mut r_439: Tstrata_types_Result_0c0a3f10;
v_429 = __f0;
t_430 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_429.f_0);
t_431 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_429.f_1);
t_432 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_429.f_2);
t_433 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_430, f_4: t_431, f_5: x_146.f_5, f_6: t_432, f_7: x_146.f_7 };
t_434 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_433, v_429.f_3);
t_435 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_434);
{ let __nm_s = t_435;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_436: Tstrata_types_TransitionResult;
let mut t_437: Tstd_Tuple2_4c634254;
v_436 = __f0;
t_437 = Tstd_Tuple2_4c634254 { f_0: v_436, f_1: a3 };
r_439 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_437)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_438: Tstrata_types_DomainError;
v_438 = __f0;
r_439 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_438)) };
}
_ => {
__nm_trap();
}
}
}
r_441 = r_439;
}
__nm_Tstrata_types_Result_8e5aa5ab::C1(__f0) => {
let mut v_440: Tstrata_types_DomainError;
v_440 = __f0;
r_441 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_440)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_441;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o32(mut x_145: Tstrata_kernel_rules_Lookup, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut v_442: Tstrata_types_ObjectTypeId, mut v_443: Tstd_Option_9c2dd50d, mut x_146: Tstrata_kernel_transition_Draft, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_444: Tstrata_types_Result_c341a8c7;
let mut r_460: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_444 = k_strata_kernel_computed_decide_refresh_04657cd8_u(x_145.clone(), v_101.f_5, a2.clone(), v_442, v_443);
{ let __nm_s = t_444;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c341a8c7::C0(__f0) => {
let mut v_445: Tstrata_kernel_computed_Refresh;
let mut t_446: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_447: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_448: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_449: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_450: Arc<Vec<Tstrata_types_Check>>;
let mut t_451: Arc<Vec<Tstrata_types_Check>>;
let mut t_452: Tstrata_kernel_transition_Draft;
let mut t_453: Tstrata_types_TransitionResult;
let mut t_454: Tstrata_types_Result_738e0f60;
let mut r_458: Tstrata_types_Result_0c0a3f10;
v_445 = __f0;
t_446 = v_445.f_0.f_0.clone();
t_447 = k_std_array_concat_a6e108f0_u(x_146.f_3, t_446);
t_448 = v_445.f_0.f_1.clone();
t_449 = k_std_array_concat_9aadabf5_u(x_146.f_4, t_448);
t_450 = v_445.f_0.f_2;
t_451 = k_std_array_concat_a022c4f7_u(x_146.f_6, t_450);
t_452 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_447, f_4: t_449, f_5: x_146.f_5, f_6: t_451, f_7: x_146.f_7 };
t_453 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_452, v_445.f_1);
t_454 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_453);
{ let __nm_s = t_454;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_455: Tstrata_types_TransitionResult;
let mut t_456: Tstd_Tuple2_4c634254;
v_455 = __f0;
t_456 = Tstd_Tuple2_4c634254 { f_0: v_455, f_1: a3 };
r_458 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_456)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_457: Tstrata_types_DomainError;
v_457 = __f0;
r_458 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_457)) };
}
_ => {
__nm_trap();
}
}
}
r_460 = r_458;
}
__nm_Tstrata_types_Result_c341a8c7::C1(__f0) => {
let mut v_459: Tstrata_types_DomainError;
v_459 = __f0;
r_460 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_459)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_460;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o33(mut x_146: Tstrata_kernel_transition_Draft, mut v_479: Tstrata_types_PrincipalId, mut v_480: Tstrata_types_RoleId, mut v_481: Tstrata_types_ObjectTypeId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_482: Tstd_Tuple2_a1f209cb;
let mut r_491: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_482 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u(x_146, v_479, v_480, v_481);
{ let __nm_s = t_482.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_483: Tstrata_types_Output;
let mut t_484: Tstrata_types_TransitionResult;
let mut t_485: Tstrata_types_Result_738e0f60;
let mut r_489: Tstrata_types_Result_0c0a3f10;
v_483 = __f0;
t_484 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_482.f_1, v_483);
t_485 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_484);
{ let __nm_s = t_485;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_486: Tstrata_types_TransitionResult;
let mut t_487: Tstd_Tuple2_4c634254;
v_486 = __f0;
t_487 = Tstd_Tuple2_4c634254 { f_0: v_486, f_1: a3 };
r_489 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_487)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_488: Tstrata_types_DomainError;
v_488 = __f0;
r_489 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_488)) };
}
_ => {
__nm_trap();
}
}
}
r_491 = r_489;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_490: Tstrata_types_DomainError;
v_490 = __f0;
r_491 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_491;
return r_492;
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

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_43: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k0ba9f0e6();
t_1 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k1d30a3c4();
t_2 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_TenantState;
let mut t_7: Tstd_Map_d57eb5a3;
let mut t_8: u8;
let mut t_9: u8;
let mut r_40: Tstd_Tuple2_a1f209cb;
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
t_10 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kb8f1d1f8();
t_11 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k397870d1();
t_12 = __nm_cat(t_11, &*{a2.f_0});
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_12);
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
r_40 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_3.f_1 };
} else {
let mut t_15: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_16: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_17: Tstd_Tuple2_3701589a;
let mut r_39: Tstd_Tuple2_a1f209cb;
t_15 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k057f728f();
t_16 = { let mut __t = t_15; let __v = a2.clone(); __nm_push("strata.kernel.transition.revoke_scoped_role", &mut __t, __v); __t };
t_17 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_16);
{ let __nm_s = t_17.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_19: Tstrata_types_TenantState;
let mut t_20: Tstd_Option_7beab53f;
let mut r_36: Tstd_Tuple2_a1f209cb;
t_19 = t_17.f_1.f_0.clone();
t_20 = k_strata_kernel_scoped_without_one_97ca4600_u(t_19.f_5, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
let mut t_21: Tstrata_types_ErrorKind;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_DomainError;
let mut t_29: Tstrata_types_Result_a3dd50c8;
t_21 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k72667a99();
t_22 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_ka7390496();
t_23 = __nm_cat(a1.f_0, &*{t_22});
t_24 = __nm_cat(t_23, &*{a2.f_0});
t_25 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_cat(t_26, &*{a3.f_0});
t_28 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_17.f_1.clone(), t_21, t_27);
t_29 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_28)) };
r_36 = Tstd_Tuple2_a1f209cb { f_0: t_29, f_1: t_17.f_1 };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_30: Tstrata_types_TenantSchema;
let mut t_31: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_32: Tstrata_types_DeltaOp;
let mut t_33: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_34: Tstrata_kernel_transition_Draft;
let mut t_35: Tstrata_types_Result_a3dd50c8;
v_30 = __f0;
t_31 = t_17.f_1.f_3.clone();
t_32 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_30)) };
t_33 = { let mut __t = t_31; let __v = t_32; __nm_push("strata.kernel.transition.revoke_scoped_role", &mut __t, __v); __t };
x_34 = Tstrata_kernel_transition_Draft { f_3: t_33, ..t_17.f_1 };
t_35 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k16cb1a8f();
r_36 = Tstd_Tuple2_a1f209cb { f_0: t_35, f_1: x_34 };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_36;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_37: Tstrata_types_DomainError;
let mut t_38: Tstrata_types_Result_a3dd50c8;
v_37 = __f0;
t_38 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_37)) };
r_39 = Tstd_Tuple2_a1f209cb { f_0: t_38, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
r_43 = r_40;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_41: Tstrata_types_DomainError;
let mut t_42: Tstrata_types_Result_a3dd50c8;
v_41 = __f0;
t_42 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_41)) };
r_43 = Tstd_Tuple2_a1f209cb { f_0: t_42, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k057f728f__nm_init() -> Arc<Vec<Tstrata_types_RoleId>> {
return Arc::new(Vec::<Tstrata_types_RoleId>::new());
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k057f728f() -> Arc<Vec<Tstrata_types_RoleId>> { __nm_konst(17458261350374079153u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k057f728f", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k057f728f__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k0ba9f0e6__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k0ba9f0e6() -> Tstrata_types_Action { __nm_konst(18389867110517548796u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k0ba9f0e6", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k0ba9f0e6__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k16cb1a8f__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k16cb1a8f() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(10241187541535330553u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k16cb1a8f", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k16cb1a8f__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k1d30a3c4__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k1d30a3c4() -> Tstrata_types_Resource { __nm_konst(3477789634931118786u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k1d30a3c4", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k1d30a3c4__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k397870d1__nm_init() -> Arc<String> {
return Arc::new(String::from("no role "));
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k397870d1() -> Arc<String> { __nm_konst(2277090203114272003u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k397870d1", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k397870d1__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k72667a99__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k72667a99() -> Tstrata_types_ErrorKind { __nm_konst(13611684188656829168u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k72667a99", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k72667a99__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_ka7390496__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds no scoped role "));
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_ka7390496() -> Arc<String> { __nm_konst(8951697043770355355u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_ka7390496", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_ka7390496__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kb8f1d1f8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kb8f1d1f8() -> Tstrata_types_ErrorKind { __nm_konst(7776895592156001167u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kb8f1d1f8", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kb8f1d1f8__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0() -> Tstrata_kernel_rules_Subject { __nm_konst(8681605180598453781u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a() -> Arc<String> { __nm_konst(17341378792777892529u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a__nm_init) }

