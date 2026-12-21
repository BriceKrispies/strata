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
use nmv_strata_fn::*;
use nmv_strata_kernel_activation::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_agents_cyc_4::*;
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
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

#[derive(Clone)]
pub struct Tstd_Map_70813393 {
pub f_0: Arc<Vec<Tstd_Tuple2_5136176b>>,
}

impl Tstd_Map_70813393 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_86853304 {
pub f_0: Arc<Vec<Tstd_Tuple2_8bd67f02>>,
}

impl Tstd_Map_86853304 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_86853304 { f_0: Arc::new(Vec::new()) } }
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
pub enum __nm_Tstd_Option_35bbee93 {
C0,
C1(Tstrata_kernel_summary_Recount),
}
#[derive(Clone)]
pub struct Tstd_Option_35bbee93 { pub v: Arc<__nm_Tstd_Option_35bbee93> }

impl Tstd_Option_35bbee93 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C0) } }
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
pub enum __nm_Tstd_Option_f4e30456 {
C0,
C1(Tstrata_kernel_summary_Acc),
}
#[derive(Clone)]
pub struct Tstd_Option_f4e30456 { pub v: Arc<__nm_Tstd_Option_f4e30456> }

impl Tstd_Option_f4e30456 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5136176b {
pub f_0: Arc<Vec<Tstrata_types_Value>>,
pub f_1: Tstrata_kernel_summary_Acc,
}

impl Tstd_Tuple2_5136176b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5136176b { f_0: Arc::new(Vec::new()), f_1: Tstrata_kernel_summary_Acc { f_0: 0i128, f_1: 0i128, f_2: 0i128, f_3: Tstd_Map_787012b6 { f_0: Arc::new(Vec::new()) } } } }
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
pub struct Tstd_Tuple2_5c771781 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstd_Map_70813393,
}

impl Tstd_Tuple2_5c771781 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5c771781 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstd_Tuple2_adeac801 {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_summary_Declared,
}

impl Tstd_Tuple2_adeac801 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_adeac801 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } } }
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
pub struct Tstrata_kernel_summary_Declared {
pub f_0: Tstrata_types_QueryDef,
pub f_1: Tstrata_types_AggregateDef,
pub f_2: Tstrata_types_SummaryDecl,
}

impl Tstrata_kernel_summary_Declared {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_summary_Recount {
pub f_0: Tstrata_kernel_summary_Declared,
pub f_1: Tstd_Map_a09e0c29,
pub f_2: Tstd_Map_70813393,
pub f_3: u64,
pub f_4: Big,
}

impl Tstrata_kernel_summary_Recount {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Recount { f_0: Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } }, f_1: Tstd_Map_a09e0c29 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) }, f_3: 0u64, f_4: Big::default() } }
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
pub enum __nm_Tstrata_types_Result_b549d27f {
C0(Tstd_Map_70813393),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_b549d27f { pub v: Arc<__nm_Tstrata_types_Result_b549d27f> }

impl Tstrata_types_Result_b549d27f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) })) } }
}

pub fn k_std_array_bsearch_1d853553_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<String>) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_b831b94c_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_5987092e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ec0dc7fe_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_be78482c_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>, mut a2: Arc<Vec<Tstd_Tuple2_8bd67f02>>, mut a3: Tstrata_types_SettingId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_cbd8acdc_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_b831b94c_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_adeac801;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut tcp_a3: Arc<String>;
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

pub fn k_std_array_bsearch_go_ec0dc7fe_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_5136176b;
let mut t_8: Arc<Vec<Tstrata_types_Value>>;
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut tcp_a3: Arc<Vec<Tstrata_types_Value>>;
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

pub fn k_std_array_concat_224a322d_u(mut a0: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a1: Arc<Vec<Tstd_Tuple2_adeac801>>) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_adeac801;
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

pub fn k_std_array_concat_f118d8b3_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_5136176b;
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

pub fn k_std_array_filter_778c3f36_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_filter_778c3f36_u_k8affa752();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
let mut t_2: Tstd_Tuple2_5136176b;
let mut t_6: u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_5136176b>>;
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

fn k_std_array_filter_778c3f36_u_k8affa752__nm_init() -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
}

pub fn k_std_array_filter_778c3f36_u_k8affa752() -> Arc<Vec<Tstd_Tuple2_5136176b>> { __nm_konst(13500020670133093899u64, "k_std_array_filter_778c3f36_u_k8affa752", k_std_array_filter_778c3f36_u_k8affa752__nm_init) }

pub fn k_std_array_insert_at_3af9d128_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Big, mut a2: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_5136176b>>;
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
return k_std_array_concat_f118d8b3_u(t_3, t_7);
}

pub fn k_std_array_insert_at_8541543f_u(mut a0: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a1: Big, mut a2: Tstd_Tuple2_adeac801) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_adeac801>>;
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
return k_std_array_concat_224a322d_u(t_3, t_7);
}

pub fn k_std_fst_0cc6cba2(mut a0: Tstd_Tuple2_adeac801) -> Arc<String> {
return a0.f_0;
}

pub fn k_std_fst_330401c4(mut a0: Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId {
return a0.f_0;
}

pub fn k_std_fst_bbfb9977(mut a0: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>> {
return a0.f_0;
}

fn k_std_map_empty_5253eb1d__nm_init() -> Tstd_Map_e838bb02 {
return k_std_map_empty_5253eb1d_kedb6eb4e();
}

pub fn k_std_map_empty_5253eb1d() -> Tstd_Map_e838bb02 { __nm_konst(3079773689915884543u64, "k_std_map_empty_5253eb1d", k_std_map_empty_5253eb1d__nm_init) }

fn k_std_map_empty_5253eb1d_kedb6eb4e__nm_init() -> Tstd_Map_e838bb02 {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_adeac801>::new());
return Tstd_Map_e838bb02 { f_0: t_0 };
}

pub fn k_std_map_empty_5253eb1d_kedb6eb4e() -> Tstd_Map_e838bb02 { __nm_konst(11563431798875986350u64, "k_std_map_empty_5253eb1d_kedb6eb4e", k_std_map_empty_5253eb1d_kedb6eb4e__nm_init) }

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

fn k_std_map_empty_dce0a4cc__nm_init() -> Tstd_Map_70813393 {
return k_std_map_empty_dce0a4cc_k8a86f1f5();
}

pub fn k_std_map_empty_dce0a4cc() -> Tstd_Map_70813393 { __nm_konst(2588874292376350614u64, "k_std_map_empty_dce0a4cc", k_std_map_empty_dce0a4cc__nm_init) }

fn k_std_map_empty_dce0a4cc_k8a86f1f5__nm_init() -> Tstd_Map_70813393 {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
return Tstd_Map_70813393 { f_0: t_0 };
}

pub fn k_std_map_empty_dce0a4cc_k8a86f1f5() -> Tstd_Map_70813393 { __nm_konst(11527204088322661292u64, "k_std_map_empty_dce0a4cc_k8a86f1f5", k_std_map_empty_dce0a4cc_k8a86f1f5__nm_init) }

pub fn k_std_map_entries_0733fae9(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
return a0.f_0;
}

pub fn k_std_map_entries_3d74ce94(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return a0.f_0;
}

pub fn k_std_map_entries_6b513e65(mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstd_Tuple2_8bd67f02>> {
return a0.f_0;
}

pub fn k_std_map_get_22c543c1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_f4e30456 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_f4e30456;
x_0 = k_std_map_search_1e9c4c68_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_5136176b;
t_3 = k_std_map_entries_3d74ce94(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_22c543c1_u_k2c1e3cee();
}
return r_6;
}

fn k_std_map_get_22c543c1_u_k2c1e3cee__nm_init() -> Tstd_Option_f4e30456 {
return Tstd_Option_f4e30456 { v: Arc::new(__nm_Tstd_Option_f4e30456::C0) };
}

pub fn k_std_map_get_22c543c1_u_k2c1e3cee() -> Tstd_Option_f4e30456 { __nm_konst(12901757403310169762u64, "k_std_map_get_22c543c1_u_k2c1e3cee", k_std_map_get_22c543c1_u_k2c1e3cee__nm_init) }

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

pub fn k_std_map_get_fde456ee_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> Tstd_Option_0802e22f {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_0802e22f;
x_0 = k_std_map_search_a86fbae0_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_adeac801;
t_3 = k_std_map_entries_0733fae9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_fde456ee_u_kf2e2bf85();
}
return r_6;
}

fn k_std_map_get_fde456ee_u_kf2e2bf85__nm_init() -> Tstd_Option_0802e22f {
return Tstd_Option_0802e22f { v: Arc::new(__nm_Tstd_Option_0802e22f::C0) };
}

pub fn k_std_map_get_fde456ee_u_kf2e2bf85() -> Tstd_Option_0802e22f { __nm_konst(8441619119791064161u64, "k_std_map_get_fde456ee_u_kf2e2bf85", k_std_map_get_fde456ee_u_kf2e2bf85__nm_init) }

pub fn k_std_map_has_0cafb61a_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = k_std_map_search_a86fbae0_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_0cc4fda7_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_kernel_summary_Acc) -> Tstd_Map_70813393 {
let mut x_0: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_5136176b>>;
x_0 = k_std_map_entries_3d74ce94(a1.clone());
x_1 = k_std_map_search_1e9c4c68_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_5136176b;
let mut t_5: Big;
t_4 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_5136176b;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3af9d128_u(x_0, t_8, t_9);
}
return Tstd_Map_70813393 { f_0: r_10 };
}

pub fn k_std_map_insert_72ef31d5_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>, mut a3: Tstrata_kernel_summary_Declared) -> Tstd_Map_e838bb02 {
let mut x_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_adeac801>>;
x_0 = k_std_map_entries_0733fae9(a1.clone());
x_1 = k_std_map_search_a86fbae0_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_adeac801;
let mut t_5: Big;
t_4 = Tstd_Tuple2_adeac801 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_adeac801;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_adeac801 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_8541543f_u(x_0, t_8, t_9);
}
return Tstd_Map_e838bb02 { f_0: r_10 };
}

pub fn k_std_map_keys_de534487(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_entries_0733fae9(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<String> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>) };
t_2 = Arc::new(Vec::<Arc<String>>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_search_1e9c4c68_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { k_std_fst_bbfb9977(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>) };
t_1 = k_std_map_entries_3d74ce94(a1);
return k_std_array_bsearch_5987092e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_7c291d80_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Tstd_Map_86853304, mut a2: Tstrata_types_SettingId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_8bd67f02>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_8bd67f02| -> Tstrata_types_SettingId { k_std_fst_330401c4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_8bd67f02) -> Tstrata_types_SettingId>) };
t_1 = k_std_map_entries_6b513e65(a1);
return k_std_array_bsearch_be78482c_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_a86fbae0_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_adeac801>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<String> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>) };
t_1 = k_std_map_entries_0733fae9(a1);
return k_std_array_bsearch_1d853553_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_69493af4(mut a0: Tstd_Map_e838bb02) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
t_0 = k_std_map_entries_0733fae9(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Set_284063f7;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
let mut r_16: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), a1.clone());
t_1 = k_std_set_elements_d9bfcab4(t_0);
t_2 = k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.recheck");
let mut t_4: Arc<String>;
let mut r_9: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
v_8 = __f0;
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_8)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_9;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u(a0, a1, a2);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95();
t_12 = k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9();
t_13 = __nm_cat(t_12, &*{v_10});
t_14 = __nm_cat(a1.f_0, &*{t_13});
t_15 = __nm_cat(t_11, &*{t_14});
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

fn k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95__nm_init() -> Arc<String> {
return Arc::new(String::from("the agent "));
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95() -> Arc<String> { __nm_konst(8145031340816651300u64, "k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95", k_strata_kernel_agents_recheck_7d5b1f0e_u_k9cb55d95__nm_init) }

fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9() -> Tstd_Option_ac72a09a { __nm_konst(4601663182118872470u64, "k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9", k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9__nm_init) }

fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds an administration power: "));
}

pub fn k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9() -> Arc<String> { __nm_konst(16514585892775269748u64, "k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9", k_strata_kernel_agents_recheck_7d5b1f0e_u_kfcc6ccf9__nm_init) }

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

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_43: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>;
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>>;
t_43 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(a0.f_6);
return k_std_array_any_ffc70134_u(t_43, t_44);
}

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut r_42: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
r_42 = 1u8;
}
_ => {
r_42 = 0u8;
}
}
}
return r_42;
}

fn k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:requester_authority"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe() -> Arc<String> { __nm_konst(13623327347439612658u64, "k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe", k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3__nm_init() -> Tstrata_types_HoldDecision {
return Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3() -> Tstrata_types_HoldDecision { __nm_konst(7394230416639821098u64, "k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3", k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52__nm_init() -> Arc<String> {
return Arc::new(String::from(" needs the permission "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52() -> Arc<String> { __nm_konst(6503862081687161159u64, "k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52", k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C1) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a() -> Tstrata_types_HoldState { __nm_konst(13552170250358327045u64, "k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a", k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11__nm_init() -> Arc<String> {
return Arc::new(String::from("the change no longer applies as "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11() -> Arc<String> { __nm_konst(5194534701897684657u64, "k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11", k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k221209e7__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k221209e7() -> Tstrata_types_HoldState { __nm_konst(10438103274718222701u64, "k_strata_kernel_holds_decide_2123c8c5_u_k221209e7", k_strata_kernel_holds_decide_2123c8c5_u_k221209e7__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k23b35884__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k23b35884() -> Tstrata_types_ErrorKind { __nm_konst(10503639297974031323u64, "k_strata_kernel_holds_decide_2123c8c5_u_k23b35884", k_strata_kernel_holds_decide_2123c8c5_u_k23b35884__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb__nm_init() -> Arc<String> {
return Arc::new(String::from(" at revision "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb() -> Arc<String> { __nm_konst(13159536953520325742u64, "k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb", k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a__nm_init() -> Arc<String> {
return Arc::new(String::from("only a signed-in person decides a held operation"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a() -> Arc<String> { __nm_konst(13709066888909883011u64, "k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a", k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1__nm_init() -> Tstd_Option_a1cfebd0 {
return Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1() -> Tstd_Option_a1cfebd0 { __nm_konst(10126628560045236809u64, "k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1", k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k50053f90__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C31) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k50053f90() -> Tstrata_types_ErrorKind { __nm_konst(13885620190061713188u64, "k_strata_kernel_holds_decide_2123c8c5_u_k50053f90", k_strata_kernel_holds_decide_2123c8c5_u_k50053f90__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k5398562b__nm_init() -> Arc<String> {
return Arc::new(String::from("the state "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k5398562b() -> Arc<String> { __nm_konst(12360037037989195076u64, "k_strata_kernel_holds_decide_2123c8c5_u_k5398562b", k_strata_kernel_holds_decide_2123c8c5_u_k5398562b__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k5558f534__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C32) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k5558f534() -> Tstrata_types_ErrorKind { __nm_konst(15185581724141567670u64, "k_strata_kernel_holds_decide_2123c8c5_u_k5558f534", k_strata_kernel_holds_decide_2123c8c5_u_k5558f534__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3__nm_init() -> Arc<String> {
return Arc::new(String::from(" filed "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3() -> Arc<String> { __nm_konst(7599887982539068221u64, "k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3", k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k646abc70__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:expiry"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k646abc70() -> Arc<String> { __nm_konst(5146482855189696220u64, "k_strata_kernel_holds_decide_2123c8c5_u_k646abc70", k_strata_kernel_holds_decide_2123c8c5_u_k646abc70__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(11929353352447046654u64, "k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b", k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c() -> Tstrata_types_ErrorKind { __nm_konst(11329856122398618678u64, "k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c", k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:agent_ceiling"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e() -> Arc<String> { __nm_konst(9404354463776934902u64, "k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e", k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9() -> Tstd_Option_fe180200 { __nm_konst(2389603716830911505u64, "k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9", k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592() -> Arc<String> { __nm_konst(3920865182736505359u64, "k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592", k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58() -> Tstrata_types_ErrorKind { __nm_konst(2472087502099363644u64, "k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58", k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:self-approval"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c() -> Arc<String> { __nm_konst(15999093301725879209u64, "k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c", k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2() -> Tstrata_types_ErrorKind { __nm_konst(3959528860354365372u64, "k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2", k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0__nm_init() -> Tstd_Option_e85340a8 {
return Tstd_Option_e85340a8 { v: Arc::new(__nm_Tstd_Option_e85340a8::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0() -> Tstd_Option_e85340a8 { __nm_konst(1598861359792160158u64, "k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0", k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C33) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd() -> Tstrata_types_ErrorKind { __nm_konst(2403874011904129585u64, "k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd", k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:input_hash"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b() -> Arc<String> { __nm_konst(5706723843584045346u64, "k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b", k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e__nm_init() -> Arc<String> {
return Arc::new(String::from(" or is the person it acts for"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e() -> Arc<String> { __nm_konst(1543863421036766983u64, "k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e", k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:approver_permission"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c() -> Arc<String> { __nm_konst(10724962523206626656u64, "k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c", k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:revision"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb() -> Arc<String> { __nm_konst(5831966363212356368u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb", k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c__nm_init() -> Arc<String> {
return Arc::new(String::from("deciding "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c() -> Arc<String> { __nm_konst(15808452998773102900u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c", k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1() -> Tstd_Option_6699705b { __nm_konst(4825862858654245587u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1", k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:not_the_requester"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4() -> Arc<String> { __nm_konst(2198902127640073825u64, "k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4", k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf__nm_init() -> Tstrata_types_HoldDecision {
return Tstrata_types_HoldDecision { v: Arc::new(__nm_Tstrata_types_HoldDecision::C1) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf() -> Tstrata_types_HoldDecision { __nm_konst(8664903207781617390u64, "k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf", k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb__nm_init() -> Arc<String> {
return Arc::new(String::from(" no longer applies: "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb() -> Arc<String> { __nm_konst(10595717686222698820u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb", k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a__nm_init() -> Arc<String> {
return Arc::new(String::from(" expired at "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a() -> Arc<String> { __nm_konst(9186713007011128377u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a", k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd5257847__nm_init() -> Arc<String> {
return Arc::new(String::from("the approver is neither the actor of the held transaction nor the person it was made for"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd5257847() -> Arc<String> { __nm_konst(7299294793813420550u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd5257847", k_strata_kernel_holds_decide_2123c8c5_u_kd5257847__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kd922e117__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kd922e117() -> Arc<String> { __nm_konst(5973751711554512124u64, "k_strata_kernel_holds_decide_2123c8c5_u_kd922e117", k_strata_kernel_holds_decide_2123c8c5_u_kd922e117__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a__nm_init() -> Arc<String> {
return Arc::new(String::from(", not pending at revision "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a() -> Arc<String> { __nm_konst(13451767796939348292u64, "k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a", k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kdd069717__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C2) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kdd069717() -> Tstrata_types_HoldState { __nm_konst(16590679382502868245u64, "k_strata_kernel_holds_decide_2123c8c5_u_kdd069717", k_strata_kernel_holds_decide_2123c8c5_u_kdd069717__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46__nm_init() -> Arc<String> {
return Arc::new(String::from(" read has changed since it was filed"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46() -> Arc<String> { __nm_konst(980535310939724381u64, "k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46", k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:decider_is_a_person"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03() -> Arc<String> { __nm_konst(13481178939081745600u64, "k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03", k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:exists"));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45() -> Arc<String> { __nm_konst(1535515176034532047u64, "k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45", k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb() -> Tstd_Option_ac72a09a { __nm_konst(11954744053611054880u64, "k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb", k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb__nm_init) }

fn k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3__nm_init() -> Arc<String> {
return Arc::new(String::from("no held operation "));
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3() -> Arc<String> { __nm_konst(7746167743239397703u64, "k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3", k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3__nm_init) }

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o10(mut v_11: Tstrata_types_HeldOperation, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut x_131: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_738e0f60 {
let mut t_134: u64;
let mut t_135: Tstrata_types_HoldState;
let mut t_136: Tstd_Option_1e1b3699;
let mut t_137: Tstd_Option_b2614e51;
let mut x_138: Tstrata_types_HeldOperation;
let mut t_139: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_140: Tstd_Option_8d0e0e39;
let mut r_142: Tstd_Map_1df81b76;
let mut t_143: Tstd_Map_1df81b76;
let mut t_144: Tstd_Option_8d0e0e39;
let mut t_145: Tstrata_types_TenantSchema;
let mut t_146: Tstrata_types_HoldState;
let mut t_147: u64;
let mut t_148: Tstrata_types_Output;
let mut t_149: Tstrata_types_TransitionResult;
let mut r_282: Tstrata_types_Result_738e0f60;
t_134 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_134) < (v_11.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_135 = k_strata_kernel_holds_decide_2123c8c5_u_kdd069717();
t_136 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_22)) };
t_137 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_138 = Tstrata_types_HeldOperation { f_0: v_11.f_0.clone(), f_1: v_11.f_1, f_2: v_11.f_2, f_3: v_11.f_3, f_4: v_11.f_4, f_5: v_11.f_5, f_6: v_11.f_6, f_7: v_11.f_7, f_8: v_11.f_8, f_9: t_134, f_10: t_135, f_11: t_136, f_12: t_137, f_13: a7, f_14: v_11.f_14 };
t_139 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_140 = a1.f_5.f_23.clone();
{ let __nm_s = t_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_142 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_141: Tstd_Map_1df81b76;
v_141 = __f0;
r_142 = v_141;
}
_ => {
__nm_trap();
}
}
}
t_143 = k_std_map_insert_391452eb_u(t_139, r_142, v_11.f_0.clone(), x_138);
t_144 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_143)) };
t_145 = Tstrata_types_TenantSchema { f_23: t_144, ..a1.f_5.clone() };
t_146 = k_strata_kernel_holds_decide_2123c8c5_u_kdd069717();
t_147 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_147) < (v_11.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_148 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_11.f_0, t_146, t_147)) };
t_149 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_145, x_131, t_148);
r_282 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_149)) };
return r_282;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o6(mut v_11: Tstrata_types_HeldOperation, mut a6: u64, mut a4: Tstrata_types_HeldOperationId, mut x_68: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_738e0f60 {
let mut t_75: Tstrata_types_ErrorKind;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Big;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Big;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Tstrata_types_DomainError;
let mut r_292: Tstrata_types_Result_738e0f60;
t_75 = k_strata_kernel_holds_decide_2123c8c5_u_k73d5ce1c();
t_76 = k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb();
t_77 = k_strata_kernel_holds_decide_2123c8c5_u_kd922e117();
t_78 = k_strata_kernel_debug_types_HoldState_b4a637c5(v_11.f_10);
t_79 = k_strata_kernel_holds_decide_2123c8c5_u_k3843d3fb();
t_80 = __nm_bofu(((v_11.f_9) as u128));
t_81 = __nm_bdec(t_80);
t_82 = k_strata_kernel_holds_decide_2123c8c5_u_kdbf2160a();
t_83 = __nm_bofu(((a6) as u128));
t_84 = __nm_bdec(t_83);
t_85 = __nm_cat(t_82, &*{t_84});
t_86 = __nm_cat(t_81, &*{t_85});
t_87 = __nm_cat(t_79, &*{t_86});
t_88 = __nm_cat(t_78, &*{t_87});
t_89 = __nm_cat(t_77, &*{t_88});
t_90 = __nm_cat(a4.f_0, &*{t_89});
t_91 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_68, t_75, t_76, t_90);
r_292 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_91)) };
return r_292;
}

pub fn k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_HeldChange) -> u8 {
let mut r_30: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut t_3: Tstd_Option_3723395b;
let mut r_9: u8;
v_0 = __f0;
t_3 = a0.f_5.f_12;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_4: Tstd_Map_4319e4a8;
let mut t_5: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_6: Tstd_Option_113152d7;
let mut r_8: u8;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_086d788b_u(t_5, v_4, v_0);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_7: Tstrata_types_TenantOperationDef;
v_7 = __f0;
r_8 = k_strata_kernel_definitions_posts_ledger_t_a4030f28(v_7);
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
r_30 = r_9;
}
_ => {
r_30 = 0u8;
}
}
}
return r_30;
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

pub fn k_strata_kernel_ledger_entry_by_key_023798ef_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerAccountId, mut a3: Arc<String>) -> Tstrata_types_Result_dbc2092e {
let mut t_0: Tstd_Option_7a827052;
let mut t_1: Tstd_Option_7a827052;
let mut t_3: u64;
let mut t_4: u64;
let mut x_35: Tstd_Option_7a827052;
let mut r_56: Tstrata_types_Result_dbc2092e;
t_0 = k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.entry_by_key");
let mut t_2: Tstrata_types_DeltaOp;
let mut r_34: Tstd_Option_7a827052;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
let mut r_32: Tstd_Option_7a827052;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
let mut v_19: Tstrata_types_LedgerDelta;
let mut r_30: Tstd_Option_7a827052;
v_19 = __f0;
{ let __nm_s = v_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
let mut v_21: Tstrata_types_LedgerEntry;
let mut t_22: u8;
let mut t_23: u8;
let mut t_24: u8;
let mut r_25: Tstd_Option_7a827052;
v_21 = __f0;
t_22 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_21.f_0.clone(), a2.clone());
t_23 = __nm_seq(&*{v_21.f_3.clone()}, &*{a3.clone()});
t_24 = ((t_22) & (t_23));
if (t_24) != 0 {
r_25 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_21)) };
} else {
r_25 = k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd();
}
r_30 = r_25;
}
_ => {
r_30 = k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd();
}
}
}
r_32 = r_30;
}
_ => {
r_32 = k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd();
}
}
}
r_34 = r_32;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
r_34 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_34;
t_3 = (t_3).wrapping_add(1u64);
}
x_35 = t_1;
{ let __nm_s = x_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
let mut t_36: Tstrata_types_LedgerNeed;
let mut t_37: Tstrata_types_Result_bf6b37d9;
let mut r_53: Tstrata_types_Result_dbc2092e;
t_36 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(a2.clone(), a3.clone())) };
t_37 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_36);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut r_51: Tstd_Option_7a827052;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_51 = k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_39: Tstrata_types_TenantState;
let mut t_40: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_41: Tstd_Option_7a827052;
let mut t_42: Tstd_Option_7a827052;
let mut t_44: u64;
let mut t_45: u64;
v_39 = __f0;
t_40 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_39, a2);
t_41 = k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd();
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.ledger.entry_by_key");
let mut t_43: Tstrata_types_LedgerEntry;
let mut r_50: Tstd_Option_7a827052;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
{ let __nm_s = t_42.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
let mut t_47: u8;
let mut r_48: Tstd_Option_7a827052;
t_47 = __nm_seq(&*{t_43.f_3.clone()}, &*{a3.clone()});
if (t_47) != 0 {
r_48 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_43)) };
} else {
r_48 = k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd();
}
r_50 = r_48;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
r_50 = t_42;
}
_ => {
__nm_trap();
}
}
}
t_42 = r_50;
t_44 = (t_44).wrapping_add(1u64);
}
r_51 = t_42;
}
_ => {
__nm_trap();
}
}
}
r_53 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(r_51)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_52: Tstrata_types_DomainError;
v_52 = __f0;
r_53 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_53;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_54: Tstrata_types_LedgerEntry;
let mut t_55: Tstd_Option_7a827052;
v_54 = __f0;
t_55 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_54)) };
r_56 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_55)) };
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

fn k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd__nm_init() -> Tstd_Option_7a827052 {
return Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}

pub fn k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd() -> Tstd_Option_7a827052 { __nm_konst(5673783555222475405u64, "k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd", k_strata_kernel_ledger_entry_by_key_023798ef_u_k8b9f3ccd__nm_init) }

pub fn k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(mut a0: u8) -> u32 {
return 100u32;
}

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

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Arc<String>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut r_64: Tstrata_types_Result_e2eba7b7;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k032098c9();
t_1 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k60f47d14();
t_2 = k_strata_kernel_ledger_reverse_after_464f7c88_u_ke6af892c();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_64 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
let mut t_5: Arc<String>;
let mut x_6: Tstrata_types_LedgerAccountId;
let mut t_7: Tstrata_types_Result_dbc2092e;
let mut r_63: Tstrata_types_Result_e2eba7b7;
v_4 = __f0.clone();
t_5 = k_strata_kernel_ledger_scope_text_dc8db58d(a2.f_6.clone());
x_6 = k_strata_kernel_ledger_account_id_baae09fe_u(v_4.f_0, a2.f_0.clone(), a2.f_1.clone(), t_5);
t_7 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a0.clone(), a1.clone(), x_6.clone(), a3.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
let mut v_8: Tstd_Option_7a827052;
let mut r_61: Tstrata_types_Result_e2eba7b7;
v_8 = __f0;
{ let __nm_s = v_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
let mut t_9: Arc<Vec<Tstrata_types_Check>>;
let mut t_10: Tstrata_types_ErrorKind;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_DomainError;
t_9 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k51d4bd41();
t_10 = k_strata_kernel_ledger_reverse_after_464f7c88_u_kd4dfcc2a();
t_11 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k52721ee1();
t_12 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k305bd611();
t_13 = __nm_cat(t_12, &*{a3});
t_14 = k_strata_kernel_ledger_refused_831dfb7b_u(t_9, t_10, t_11, t_13);
r_61 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_14)) };
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_15: Tstrata_types_LedgerEntry;
let mut x_16: u64;
let mut x_17: Tstrata_types_LedgerAmount;
let mut t_18: Tstrata_types_Result_dbc2092e;
let mut r_60: Tstrata_types_Result_e2eba7b7;
v_15 = __f0;
x_16 = v_15.f_1;
x_17 = v_15.f_2;
t_18 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a0.clone(), a1.clone(), x_6, a2.f_3.clone());
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
let mut v_19: Tstd_Option_7a827052;
let mut r_21: u8;
let mut r_58: Tstrata_types_Result_e2eba7b7;
v_19 = __f0;
{ let __nm_s = v_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
r_21 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_21) != 0 {
let mut t_22: Arc<Vec<Tstrata_types_Check>>;
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Big;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Tstrata_types_DomainError;
t_22 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k51d4bd41();
t_23 = k_strata_kernel_ledger_reverse_after_464f7c88_u_kfad1fdda();
t_24 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k720d5894();
t_25 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k8744784e();
t_26 = __nm_cat(t_25, &*{a3});
t_27 = k_strata_kernel_ledger_reverse_after_464f7c88_u_ke5fb76e2();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_bofu(((x_16) as u128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(t_28, &*{t_30});
t_32 = k_strata_kernel_ledger_reverse_after_464f7c88_u_kbba0c198();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_ledger_refused_831dfb7b_u(t_22, t_23, t_24, t_33);
r_58 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_34)) };
} else {
let mut t_35: Arc<Vec<Tstrata_types_Check>>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Big;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Tstrata_types_Check;
let mut x_47: Arc<Vec<Tstrata_types_Check>>;
let mut t_48: i64;
let mut t_49: Tstrata_types_LedgerAmount;
let mut t_50: Tstd_Option_dc91a3d8;
let mut t_51: Tstrata_types_LedgerPostingRequest;
let mut t_52: Tstrata_types_Result_e2eba7b7;
let mut r_57: Tstrata_types_Result_e2eba7b7;
t_35 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k51d4bd41();
t_36 = k_strata_kernel_ledger_reverse_after_464f7c88_u_kb7227c71();
t_37 = k_strata_kernel_ledger_reverse_after_464f7c88_u_ka0f5ff2e();
t_38 = __nm_bofu(((x_16) as u128));
t_39 = __nm_bdec(t_38);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k2b9645a8();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = __nm_cat(t_42, &*{a3});
t_44 = k_strata_kernel_ledger_reverse_after_464f7c88_u_k80eaebd3();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_36, t_45);
x_47 = { let mut __t = t_35; let __v = t_46; __nm_push("strata.kernel.ledger.reverse_after", &mut __t, __v); __t };
t_48 = ((0u64 as i64)).wrapping_sub(x_17.f_0);
t_49 = Tstrata_types_LedgerAmount { f_0: t_48 };
t_50 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_16)) };
t_51 = Tstrata_types_LedgerPostingRequest { f_0: a2.f_0, f_1: a2.f_1, f_2: t_49, f_3: a2.f_3, f_4: a2.f_4, f_5: t_50, f_6: a2.f_6 };
t_52 = k_strata_kernel_ledger_post_after_999b81e7_u(a0, a1, t_51, a4);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
let mut v_53: Tstrata_kernel_ledger_Posted;
let mut t_54: Arc<Vec<Tstrata_types_Check>>;
let mut t_55: Tstrata_kernel_ledger_Posted;
v_53 = __f0;
t_54 = k_std_array_concat_a022c4f7_u(x_47, v_53.f_3);
t_55 = Tstrata_kernel_ledger_Posted { f_0: v_53.f_0, f_1: v_53.f_1, f_2: v_53.f_2, f_3: t_54 };
r_57 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(t_55)) };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
let mut v_56: Tstrata_types_DomainError;
v_56 = __f0;
r_57 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
let mut v_59: Tstrata_types_DomainError;
v_59 = __f0;
r_60 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_59)) };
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
r_63 = r_61;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
let mut v_62: Tstrata_types_DomainError;
v_62 = __f0;
r_63 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
return r_64;
}

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k032098c9__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k032098c9() -> Tstrata_types_ErrorKind { __nm_konst(2633687877920696425u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k032098c9", k_strata_kernel_ledger_reverse_after_464f7c88_u_k032098c9__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k2b9645a8__nm_init() -> Arc<String> {
return Arc::new(String::from(" under the key "));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k2b9645a8() -> Arc<String> { __nm_konst(9653423725179239562u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k2b9645a8", k_strata_kernel_ledger_reverse_after_464f7c88_u_k2b9645a8__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k305bd611__nm_init() -> Arc<String> {
return Arc::new(String::from("the account holds no posting under the key "));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k305bd611() -> Arc<String> { __nm_konst(391935542477738103u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k305bd611", k_strata_kernel_ledger_reverse_after_464f7c88_u_k305bd611__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k51d4bd41__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k51d4bd41() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17228564636989738991u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k51d4bd41", k_strata_kernel_ledger_reverse_after_464f7c88_u_k51d4bd41__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k52721ee1__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:no-such-posting"));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k52721ee1() -> Arc<String> { __nm_konst(10564966263777701890u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k52721ee1", k_strata_kernel_ledger_reverse_after_464f7c88_u_k52721ee1__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k60f47d14__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k60f47d14() -> Arc<String> { __nm_konst(8319570881150106706u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k60f47d14", k_strata_kernel_ledger_reverse_after_464f7c88_u_k60f47d14__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k720d5894__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:already-reversed"));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k720d5894() -> Arc<String> { __nm_konst(13519951649855584986u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k720d5894", k_strata_kernel_ledger_reverse_after_464f7c88_u_k720d5894__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k80eaebd3__nm_init() -> Arc<String> {
return Arc::new(String::from(" is reversed once"));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k80eaebd3() -> Arc<String> { __nm_konst(18173037077108356630u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k80eaebd3", k_strata_kernel_ledger_reverse_after_464f7c88_u_k80eaebd3__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k8744784e__nm_init() -> Arc<String> {
return Arc::new(String::from("the posting under the key "));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_k8744784e() -> Arc<String> { __nm_konst(14283720240646765804u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_k8744784e", k_strata_kernel_ledger_reverse_after_464f7c88_u_k8744784e__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_ka0f5ff2e__nm_init() -> Arc<String> {
return Arc::new(String::from("entry "));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_ka0f5ff2e() -> Arc<String> { __nm_konst(12659188432715998162u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_ka0f5ff2e", k_strata_kernel_ledger_reverse_after_464f7c88_u_ka0f5ff2e__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kb7227c71__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:reversal"));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kb7227c71() -> Arc<String> { __nm_konst(10493734453611553396u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_kb7227c71", k_strata_kernel_ledger_reverse_after_464f7c88_u_kb7227c71__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kbba0c198__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kbba0c198() -> Arc<String> { __nm_konst(72456125916781405u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_kbba0c198", k_strata_kernel_ledger_reverse_after_464f7c88_u_kbba0c198__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kd4dfcc2a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kd4dfcc2a() -> Tstrata_types_ErrorKind { __nm_konst(10349248332852725100u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_kd4dfcc2a", k_strata_kernel_ledger_reverse_after_464f7c88_u_kd4dfcc2a__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_ke5fb76e2__nm_init() -> Arc<String> {
return Arc::new(String::from(" was reversed already (entry "));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_ke5fb76e2() -> Arc<String> { __nm_konst(10134291748001839813u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_ke5fb76e2", k_strata_kernel_ledger_reverse_after_464f7c88_u_ke5fb76e2__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_ke6af892c__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_ke6af892c() -> Arc<String> { __nm_konst(6307384420212580842u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_ke6af892c", k_strata_kernel_ledger_reverse_after_464f7c88_u_ke6af892c__nm_init) }

fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kfad1fdda__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_ledger_reverse_after_464f7c88_u_kfad1fdda() -> Tstrata_types_ErrorKind { __nm_konst(3825379079905738098u64, "k_strata_kernel_ledger_reverse_after_464f7c88_u_kfad1fdda", k_strata_kernel_ledger_reverse_after_464f7c88_u_kfad1fdda__nm_init) }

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

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u(mut a0: Tstrata_types_Principal, mut a1: Tstrata_types_PrincipalId, mut a2: Tstd_Option_1e1b3699) -> Tstd_Option_6699705b {
let mut r_10: Tstd_Option_6699705b;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: u8;
let mut r_3: u8;
let mut x_4: u8;
let mut r_9: Tstd_Option_6699705b;
v_0 = __f0;
t_1 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0.clone(), a1);
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_2: Tstrata_types_PrincipalId;
v_2 = __f0;
r_3 = k_strata_types_PrincipalId_eq_f32e258b_u(v_2, v_0);
}
_ => {
__nm_trap();
}
}
}
x_4 = ((t_1) | (r_3));
if (x_4) != 0 {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
t_5 = k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b();
t_6 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2();
t_7 = k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32();
t_8 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_5, t_6, t_7);
r_9 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_8)) };
} else {
r_9 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4();
}
r_10 = r_9;
}
_ => {
r_10 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4();
}
}
}
return r_10;
}

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32__nm_init() -> Arc<String> {
return Arc::new(String::from("a held transaction is not approved by its actor or by the person it was made for"));
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32() -> Arc<String> { __nm_konst(5036643719339096599u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32", k_strata_kernel_ledger_transaction_approva_8343325b_u_k50741a32__nm_init) }

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b() -> Tstrata_types_ErrorKind { __nm_konst(13072318511892042681u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b", k_strata_kernel_ledger_transaction_approva_8343325b_u_k7bd5e77b__nm_init) }

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:self-approval"));
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2() -> Arc<String> { __nm_konst(4383168044338320881u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2", k_strata_kernel_ledger_transaction_approva_8343325b_u_kaddb4fe2__nm_init) }

fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4() -> Tstd_Option_6699705b { __nm_konst(18391697104368573607u64, "k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4", k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4__nm_init) }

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

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Big, mut a2: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a3: Arc<String>, mut a4: Tstrata_types_TenantId, mut a5: Tstrata_types_Context, mut a6: Arc<String>, mut a7: Arc<String>, mut a8: Tstrata_types_LedgerTransaction, mut a9: Arc<Vec<Tstrata_types_DeltaOp>>, mut a10: Tstrata_types_State, mut a11: Big, mut a12: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Result_cbcfbeac {
'l_tail: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
let mut t_0: u8;
let mut r_155: Tstrata_types_Result_cbcfbeac;
t_0 = __nm_blt(a11.clone(), a1.clone());
if (t_0) != 0 {
let mut t_1: Tstrata_types_LedgerPostingRequest;
let mut t_2: Arc<String>;
let mut x_3: Tstrata_types_LedgerAccountId;
let mut x_4: Tstrata_types_Result_dbc2092e;
let mut r_21: Tstrata_types_Result_cbcfbeac;
t_1 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a8.clone(), a11.clone());
t_2 = k_strata_kernel_ledger_scope_text_dc8db58d(t_1.f_6);
x_3 = k_strata_kernel_ledger_account_id_baae09fe_u(a4.clone(), t_1.f_0, t_1.f_1, t_2);
x_4 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a10.clone(), a9.clone(), x_3, t_1.f_3);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
let mut v_5: Tstd_Option_7a827052;
let mut r_19: Tstrata_types_Result_cbcfbeac;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_DomainError;
t_6 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded();
t_7 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b();
t_8 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c();
t_9 = __nm_cat(t_8, &*{a3});
t_10 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_bdec(a11);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a0, t_6, t_7, t_13);
r_19 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_14)) };
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_15: Tstrata_types_LedgerEntry;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut tcp_a0: Arc<Vec<Tstrata_types_Check>>;
let mut tcp_a1: Big;
let mut tcp_a2: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut tcp_a3: Arc<String>;
let mut tcp_a4: Tstrata_types_TenantId;
let mut tcp_a5: Tstrata_types_Context;
let mut tcp_a6: Arc<String>;
let mut tcp_a7: Arc<String>;
let mut tcp_a8: Tstrata_types_LedgerTransaction;
let mut tcp_a9: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut tcp_a10: Tstrata_types_State;
let mut tcp_a11: Big;
let mut tcp_a12: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_15 = __f0;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a11, t_16);
t_18 = { let mut __t = a12; let __v = v_15; __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut __t, __v); __t };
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
tcp_a11 = t_17;
tcp_a12 = t_18;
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
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
let mut v_20: Tstrata_types_DomainError;
v_20 = __f0;
r_21 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_21;
} else {
r_155 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_o0(a8, a7, a4, a9, a10, a12, a6, a3, a0, a2, a5);
}
return r_155;
}
}

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:transaction-not-found"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b() -> Arc<String> { __nm_konst(16637048894490541415u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k0545408b__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds an entry for leg "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1() -> Arc<String> { __nm_konst(17158685402199128622u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k1ad398b1__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:overdraft"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825() -> Arc<String> { __nm_konst(17221522833379639640u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c__nm_init() -> Arc<String> {
return Arc::new(String::from("no transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c() -> Arc<String> { __nm_konst(16039018069606111131u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k456e083c__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f__nm_init() -> Arc<String> {
return Arc::new(String::from("the transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f() -> Arc<String> { __nm_konst(6245714119169241839u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9__nm_init() -> Arc<String> {
return Arc::new(String::from(" are reversed once"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9() -> Arc<String> { __nm_konst(1666835127120691105u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249__nm_init() -> Arc<String> {
return Arc::new(String::from(" entries of the transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249() -> Arc<String> { __nm_konst(13498050045574365183u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:already-reversed"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649() -> Arc<String> { __nm_konst(15431684977737002806u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:below-floor"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854() -> Arc<String> { __nm_konst(10540139677417910662u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21__nm_init() -> Arc<String> {
return Arc::new(String::from("reversing the transaction under the key "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21() -> Arc<String> { __nm_konst(1378791860702622270u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21", k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c__nm_init() -> Arc<String> {
return Arc::new(String::from(" was reversed already"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c() -> Arc<String> { __nm_konst(7970538994103710819u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c", k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0() -> Tstrata_types_ErrorKind { __nm_konst(10116519418661101543u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0", k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:reversal"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183() -> Arc<String> { __nm_konst(17585909625349273841u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558__nm_init() -> Arc<String> {
return Arc::new(String::from(" would take a balance below its floor: "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558() -> Arc<String> { __nm_konst(12652560317423966545u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded() -> Tstrata_types_ErrorKind { __nm_konst(10677797016459831951u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kefd7aded__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9__nm_init() -> Arc<String> {
return Arc::new(String::from("the "));
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9() -> Arc<String> { __nm_konst(4625489156485506057u64, "k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9", k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9__nm_init) }

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_101(mut cp_102: Arc<Vec<Tstrata_types_LedgerLeg>>, mut cp_105: Arc<Vec<Tstrata_types_LedgerEntry>>, mut a0: Big) -> Tstrata_types_LedgerLeg {
let mut t_103: Big;
let mut x_104: Tstrata_types_LedgerLeg;
let mut t_106: Big;
let mut x_107: Tstrata_types_LedgerEntry;
let mut t_108: i64;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: i64;
let mut t_112: Tstrata_types_LedgerAmount;
t_103 = __nm_bofu((((cp_102.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_103, a0.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_104 = {cp_102}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_106 = __nm_bofu((((cp_105.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_106, a0.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_107 = {cp_105}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
t_108 = x_107.f_2.f_0;
t_109 = __nm_bofs(((t_108) as i128));
t_110 = __nm_bneg(t_109);
if (((__nm_blt(t_110.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_110.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_111 = ((__nm_btos(t_110)) as i64);
t_112 = Tstrata_types_LedgerAmount { f_0: t_111 };
return Tstrata_types_LedgerLeg { f_0: x_104.f_0, f_1: x_104.f_1, f_2: t_112, f_3: x_104.f_3 };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_116(mut a0: Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(a0.f_1)) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_138(mut a0: Tstrata_types_Check) -> u8 {
return a0.f_1;
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_o0(mut a8: Tstrata_types_LedgerTransaction, mut a7: Arc<String>, mut a4: Tstrata_types_TenantId, mut a9: Arc<Vec<Tstrata_types_DeltaOp>>, mut a10: Tstrata_types_State, mut a12: Arc<Vec<Tstrata_types_LedgerEntry>>, mut a6: Arc<String>, mut a3: Arc<String>, mut a0: Arc<Vec<Tstrata_types_Check>>, mut a2: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut x_22: Tstrata_types_LedgerTransaction;
let mut t_23: Big;
let mut t_24: Tstrata_types_LedgerPostingRequest;
let mut t_25: Arc<String>;
let mut x_26: Tstrata_types_LedgerAccountId;
let mut t_27: u8;
let mut t_29: u64;
let mut t_30: u64;
let mut x_58: u8;
let mut x_59: Tstrata_types_Result_dbc2092e;
let mut t_60: Big;
let mut t_61: Big;
let mut x_62: Tstrata_types_LedgerEntry;
let mut x_63: u64;
let mut x_64: Tstrata_types_LedgerAmount;
let mut r_154: Tstrata_types_Result_cbcfbeac;
let mut r_155: Tstrata_types_Result_cbcfbeac;
x_22 = Tstrata_types_LedgerTransaction { f_0: a8.f_0.clone(), f_1: a7.clone(), f_2: a8.f_2.clone(), f_3: a8.f_3.clone(), f_4: a8.f_4.clone() };
t_23 = Big::S(0i64);
t_24 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(x_22, t_23);
t_25 = k_strata_kernel_ledger_scope_text_dc8db58d(t_24.f_6);
x_26 = k_strata_kernel_ledger_account_id_baae09fe_u(a4, t_24.f_0, t_24.f_1, t_25);
t_27 = 0u8;
t_29 = 0u64;
t_30 = (a9.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
let mut t_28: Tstrata_types_DeltaOp;
let mut r_57: u8;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = a9[__nm_ix(t_29)].clone();
if (t_27) != 0 {
r_57 = 1u8;
} else {
let mut r_56: u8;
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
let mut v_45: Tstrata_types_LedgerDelta;
let mut r_54: u8;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
let mut v_47: Tstrata_types_LedgerEntry;
let mut t_48: u8;
let mut t_49: u8;
v_47 = __f0;
t_48 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_47.f_0, x_26.clone());
t_49 = __nm_seq(&*{v_47.f_3}, &*{t_24.f_3.clone()});
r_54 = ((t_48) & (t_49));
}
_ => {
r_54 = 0u8;
}
}
}
r_56 = r_54;
}
_ => {
r_56 = 0u8;
}
}
}
r_57 = r_56;
}
t_27 = r_57;
t_29 = (t_29).wrapping_add(1u64);
}
x_58 = t_27;
x_59 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a10.clone(), a9.clone(), x_26, t_24.f_3);
t_60 = Big::S(0i64);
t_61 = __nm_bofu((((a12.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_ble(t_61, t_60.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.reverse_after/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_62 = a12[__nm_ix(((__nm_btos(t_60)) as u64))].clone();
x_63 = x_62.f_1;
x_64 = x_62.f_2;
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
let mut v_65: Tstd_Option_7a827052;
v_65 = __f0;
r_154 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_o1(v_65, x_58, a6, x_63, x_64, a3, a0, a12, a2, a8, a7, a10, a9, a5);
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
let mut v_153: Tstrata_types_DomainError;
v_153 = __f0;
r_154 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
return r_155;
}

pub fn k_strata_kernel_ledger_transaction_reverse_814782e9_u_o1(mut v_65: Tstd_Option_7a827052, mut x_58: u8, mut a6: Arc<String>, mut x_63: u64, mut x_64: Tstrata_types_LedgerAmount, mut a3: Arc<String>, mut a0: Arc<Vec<Tstrata_types_Check>>, mut a12: Arc<Vec<Tstrata_types_LedgerEntry>>, mut a2: Arc<Vec<Tstrata_types_LedgerLeg>>, mut a8: Tstrata_types_LedgerTransaction, mut a7: Arc<String>, mut a10: Tstrata_types_State, mut a9: Arc<Vec<Tstrata_types_DeltaOp>>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_79: u8;
let mut x_80: u8;
let mut r_152: Tstrata_types_Result_cbcfbeac;
let mut r_154: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = v_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_66: Tstrata_types_LedgerEntry;
let mut t_67: u8;
let mut t_68: u8;
let mut r_70: u8;
let mut t_71: i64;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: u8;
let mut t_76: u8;
let mut t_77: u8;
let mut t_78: u8;
v_66 = __f0;
t_67 = ((x_58) ^ (1u8));
t_68 = __nm_seq(&*{v_66.f_4}, &*{a6.clone()});
{ let __nm_s = v_66.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_70 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_69: u64;
v_69 = __f0;
r_70 = (((v_69) == (x_63)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_71 = v_66.f_2.f_0;
t_72 = __nm_bofs(((t_71) as i128));
t_73 = __nm_bofs(((x_64.f_0) as i128));
t_74 = __nm_bneg(t_73);
t_75 = __nm_beq(t_72, t_74);
t_76 = ((r_70) & (t_75));
t_77 = ((t_68) & (t_76));
t_78 = ((t_67) & (t_77));
r_79 = ((t_78) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
if (x_80) != 0 {
let mut t_81: Tstrata_types_ErrorKind;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_DomainError;
t_81 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0();
t_82 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649();
t_83 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f();
t_84 = __nm_cat(t_83, &*{a3});
t_85 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a0, t_81, t_82, t_86);
r_152 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_87)) };
} else {
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Big;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Tstrata_types_Check;
let mut x_99: Arc<Vec<Tstrata_types_Check>>;
let mut t_100: Big;
let mut t_113: Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg>;
let mut t_114: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut x_115: Tstrata_types_LedgerTransaction;
let mut t_117: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8>;
let mut t_118: Arc<Vec<Tstd_Option_dc91a3d8>>;
let mut t_119: u64;
let mut t_120: u64;
let mut x_122: Arc<Vec<Tstd_Option_dc91a3d8>>;
let mut t_123: Tstrata_types_Result_cbcfbeac;
let mut r_151: Tstrata_types_Result_cbcfbeac;
t_88 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kce392183();
t_89 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kfc7c13a9();
t_90 = __nm_bofu((((a12.len() as u64)) as u128));
t_91 = __nm_bdec(t_90);
t_92 = __nm_cat(t_89, &*{t_91});
t_93 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k65fc6249();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = __nm_cat(t_94, &*{a3.clone()});
t_96 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k5b370db9();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_88, t_97);
x_99 = { let mut __t = a0; let __v = t_98; __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut __t, __v); __t };
t_100 = __nm_bofu((((a2.len() as u64)) as u128));
t_113 = { let __c0 = a2; let __c1 = a12.clone(); (Arc::new(move |_a0: Big| -> Tstrata_types_LedgerLeg { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_101(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg>) };
t_114 = k_std_array_tabulate_27efa9fe_u(t_100, t_113);
x_115 = Tstrata_types_LedgerTransaction { f_0: a8.f_0, f_1: a7, f_2: a6, f_3: a8.f_3, f_4: t_114 };
t_117 = { (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstd_Option_dc91a3d8 { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_116(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8>) };
t_118 = Arc::new(Vec::<Tstd_Option_dc91a3d8>::new());
t_119 = 0u64;
t_120 = (a12.len() as u64);
'l_L_121: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
if ((((t_119) >= (t_120)) as u8)) != 0 {
break 'l_L_121;
} else {
}
{ let __v = (&*(t_117.clone()))(a12[__nm_ix(t_119)].clone()); __nm_push("strata.kernel.ledger_transaction.reverse_after/loop0", &mut t_118, __v); }
t_119 = (t_119).wrapping_add(1u64);
}
x_122 = t_118;
t_123 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(a10, a9, x_115, x_122, a5);
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_124: Tstrata_kernel_ledger_Decided;
let mut t_125: Arc<Vec<Tstrata_types_Check>>;
let mut t_126: Tstrata_kernel_ledger_Decided;
v_124 = __f0;
t_125 = k_std_array_concat_a022c4f7_u(x_99, v_124.f_2);
t_126 = Tstrata_kernel_ledger_Decided { f_0: v_124.f_0, f_1: v_124.f_1, f_2: t_125, f_3: v_124.f_3 };
r_151 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_126)) };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_127: Tstrata_types_DomainError;
let mut t_128: u8;
let mut t_130: u64;
let mut t_131: u64;
let mut x_137: u8;
let mut r_150: Tstrata_types_Result_cbcfbeac;
v_127 = __f0;
t_128 = 0u8;
t_130 = 0u64;
t_131 = (v_127.f_2.len() as u64);
'l_L_132: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
let mut t_129: Tstrata_types_Check;
let mut t_133: u8;
let mut t_134: Arc<String>;
let mut t_135: u8;
let mut t_136: u8;
if ((((t_130) >= (t_131)) as u8)) != 0 {
break 'l_L_132;
} else {
}
t_129 = v_127.f_2[__nm_ix(t_130)].clone();
t_133 = ((t_129.f_1) ^ (1u8));
t_134 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k6adf3854();
t_135 = __nm_seq(&*{t_129.f_0}, &*{t_134});
t_136 = ((t_133) & (t_135));
t_128 = ((t_128) | (t_136));
t_130 = (t_130).wrapping_add(1u64);
}
x_137 = t_128;
if (x_137) != 0 {
let mut t_139: Arc<dyn Fn(Tstrata_types_Check) -> u8>;
let mut t_140: Arc<Vec<Tstrata_types_Check>>;
let mut t_141: Arc<Vec<Tstrata_types_Check>>;
let mut t_142: Tstrata_types_ErrorKind;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Tstrata_types_DomainError;
t_139 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_transaction_reverse_814782e9_u_l_138(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_140 = k_std_array_filter_14da5d95_u(t_139, v_127.f_2);
t_141 = k_std_array_concat_a022c4f7_u(x_99, t_140);
t_142 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0();
t_143 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k39add825();
t_144 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k9ae11a21();
t_145 = __nm_cat(t_144, &*{a3});
t_146 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_kda5c1558();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = __nm_cat(t_147, &*{v_127.f_1});
t_149 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(t_141, t_142, t_143, t_148);
r_150 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_149)) };
} else {
r_150 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_127)) };
}
r_151 = r_150;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
}
r_154 = r_152;
return r_154;
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Arc<String>, mut a4: Arc<String>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut r_12: Tstrata_types_Result_cbcfbeac;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115();
t_1 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3();
t_2 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_12 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
let mut x_5: Tstrata_types_TenantId;
let mut x_6: Arc<String>;
let mut x_7: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut x_8: Big;
let mut x_9: Arc<Vec<Tstrata_types_Check>>;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_4 = __f0.clone();
x_5 = v_4.f_0;
x_6 = a2.f_1.clone();
x_7 = a2.f_4.clone();
x_8 = __nm_bofu((((x_7.len() as u64)) as u128));
x_9 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea();
t_10 = Big::S(0i64);
t_11 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb();
r_12 = k_strata_kernel_ledger_transaction_reverse_814782e9_u(x_9, x_8, x_7, x_6, x_5, a5, a4, a3, a2, a1, a0, t_10, t_11);
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(5402745647085776299u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k03bd77cb__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115() -> Tstrata_types_ErrorKind { __nm_konst(4525981519915953602u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3() -> Arc<String> { __nm_konst(5826129373502759965u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17485186715939466050u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k881b68ea__nm_init) }

fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462() -> Arc<String> { __nm_konst(16994136728063992091u64, "k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462", k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462__nm_init) }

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

pub fn k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_kernel_ledger_Decided) -> Tstrata_kernel_operations_Run {
let mut r_40: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut x_41: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_42: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_43: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_44: Arc<Vec<Tstrata_types_Check>>;
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Output::C9(__f0) => {
let mut v_24: Arc<Vec<Tstrata_types_LedgerPostingResult>>;
let mut t_26: Arc<dyn Fn(Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry>;
let mut t_27: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_28: u64;
let mut t_29: u64;
v_24 = __f0;
t_26 = { (Arc::new(move |_a0: Tstrata_types_LedgerPostingResult| -> Tstrata_types_LedgerEntry { k_strata_kernel_operations_Run_absorb_tran_a918e34a_u_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry>) };
t_27 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_28 = 0u64;
t_29 = (v_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.operations.Run.absorb_transaction");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
{ let __v = (&*(t_26.clone()))(v_24[__nm_ix(t_28)].clone()); __nm_push("strata.kernel.operations.Run.absorb_transaction", &mut t_27, __v); }
t_28 = (t_28).wrapping_add(1u64);
}
r_40 = k_std_array_concat_da9859ec_u(a0.f_16, t_27);
}
_ => {
r_40 = a0.f_16;
}
}
}
x_41 = r_40;
t_42 = k_std_array_concat_a6e108f0_u(a0.f_10, a1.f_0);
t_43 = k_std_array_concat_9aadabf5_u(a0.f_11, a1.f_1);
t_44 = k_std_array_concat_a022c4f7_u(a0.f_12, a1.f_2);
return Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_42, f_11: t_43, f_12: t_44, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: x_41 };
}

pub fn k_strata_kernel_operations_Run_absorb_tran_a918e34a_u_l_25(mut a0: Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry {
return a0.f_0;
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_BranchTest, mut a3: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a4: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstd_Tuple2_5c75fa23 {
let mut r_120: Tstrata_types_Result_c4a3b3f7;
let mut x_121: Tstrata_types_Result_c4a3b3f7;
let mut r_194: Tstd_Tuple2_5c75fa23;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_c822ccc5;
let mut r_116: Tstrata_types_Result_c4a3b3f7;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_ede6dc89_u(t_1, a0.f_7.clone(), v_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_116 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_3: Tstrata_types_Value;
let mut r_115: Tstrata_types_Result_c4a3b3f7;
v_3 = __f0;
{ let __nm_s = v_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_115 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_115 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8();
}
_ => {
let mut t_5: Tstrata_types_ErrorKind;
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
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_DomainError;
t_5 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995();
t_6 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_7 = a0.f_2.f_0.clone();
t_8 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_9 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_10 = __nm_cat(a1.clone(), &*{t_9});
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(t_7, &*{t_11});
t_13 = __nm_cat(t_6, &*{t_12});
t_14 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351();
t_15 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871();
t_16 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3();
t_17 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_18 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = __nm_cat(t_16, &*{t_19});
t_21 = __nm_cat(v_0, &*{t_20});
t_22 = __nm_cat(t_15, &*{t_21});
t_23 = __nm_cat(a1.clone(), &*{t_22});
t_24 = __nm_cat(t_14, &*{t_23});
t_25 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_5, t_13, t_24);
r_115 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_25)) };
}
}
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
r_120 = r_116;
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
let mut v_117: Tstrata_types_Expr;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
v_117 = __f0;
t_118 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_119 = __nm_cat(a1.clone(), &*{t_118});
r_120 = k_strata_kernel_operations_Run_holds_68773a95_u(a0.clone(), t_119, v_117);
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
{ let __nm_s = x_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_122: u8;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut r_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Tstrata_types_Check;
let mut t_136: Arc<Vec<Tstrata_types_Check>>;
let mut x_137: Tstrata_kernel_operations_Run;
let mut r_138: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_139: Tstrata_types_Result_bf6b37d9;
let mut t_140: Tstd_Tuple2_5c75fa23;
let mut t_141: Tstd_Tuple2_5c75fa23;
let mut t_143: u64;
let mut t_144: u64;
let mut x_157: Tstd_Tuple2_5c75fa23;
let mut r_191: Tstd_Tuple2_5c75fa23;
v_122 = __f0;
t_123 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_124 = a0.f_2.f_0.clone();
t_125 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_126 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_127 = __nm_cat(a1.clone(), &*{t_126});
t_128 = __nm_cat(t_125, &*{t_127});
t_129 = __nm_cat(t_124, &*{t_128});
t_130 = __nm_cat(t_123, &*{t_129});
t_131 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88();
if (v_122) != 0 {
r_132 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420();
} else {
r_132 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa();
}
t_133 = __nm_cat(t_131, &*{r_132});
t_134 = __nm_cat(a1, &*{t_133});
t_135 = Tstrata_types_Check { f_0: t_130, f_1: 1u8, f_2: t_134 };
t_136 = { let mut __t = a0.f_12; let __v = t_135; __nm_push("strata.kernel.operations.Run.branch", &mut __t, __v); __t };
x_137 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7.clone(), f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: t_136, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
if (v_122) != 0 {
r_138 = a3;
} else {
r_138 = a4;
}
t_139 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d();
t_140 = Tstd_Tuple2_5c75fa23 { f_0: t_139, f_1: x_137 };
t_141 = t_140;
t_143 = 0u64;
t_144 = (r_138.len() as u64);
'l_L_145: loop {
__nm_tick("strata.kernel.operations.Run.branch");
let mut t_142: Tstrata_types_TenantOperationStep;
let mut r_156: Tstd_Tuple2_5c75fa23;
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = r_138[__nm_ix(t_143)].clone();
{ let __nm_s = t_141.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_147: Tstd_Tuple2_5c75fa23;
let mut r_154: Tstd_Tuple2_5c75fa23;
t_147 = k_strata_kernel_operations_Run_step_4a55c8be_u(t_141.f_1, t_142.clone());
{ let __nm_s = t_147.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_149: Tstrata_types_Result_bf6b37d9;
t_149 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d();
r_154 = Tstd_Tuple2_5c75fa23 { f_0: t_149, f_1: t_147.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_150: Tstrata_types_DomainError;
let mut t_151: Arc<String>;
let mut t_152: Tstrata_types_DomainError;
let mut t_153: Tstrata_types_Result_bf6b37d9;
v_150 = __f0;
t_151 = k_strata_kernel_operations_step_id_655837f6(t_142);
t_152 = k_strata_kernel_operations_Run_refused_79d8c18d_u(t_147.f_1.clone(), t_151, v_150);
t_153 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_152)) };
r_154 = Tstd_Tuple2_5c75fa23 { f_0: t_153, f_1: t_147.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_154;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_156 = t_141;
}
_ => {
__nm_trap();
}
}
}
t_141 = r_156;
t_143 = (t_143).wrapping_add(1u64);
}
x_157 = t_141;
{ let __nm_s = x_157.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_159: Tstrata_types_Result_bf6b37d9;
let mut t_160: Tstrata_types_Context;
let mut t_161: Tstrata_types_TenantOperationDef;
let mut t_162: Tstrata_types_TenantOperationId;
let mut t_163: Tstrata_types_PrincipalId;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Set_a4e5261e;
let mut t_166: Tstd_Option_f8e46209;
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_174: Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8>;
let mut t_175: Tstd_Map_7ba94ddd;
let mut t_176: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_177: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_178: Tstd_Map_7ba94ddd;
let mut t_179: Tstrata_types_TenantState;
let mut t_180: Tstrata_types_Coverage;
let mut t_181: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_182: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_183: Arc<Vec<Tstrata_types_Check>>;
let mut t_184: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_185: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_186: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_187: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_188: Tstrata_kernel_operations_Run;
t_159 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d();
t_160 = x_157.f_1.f_0.clone();
t_161 = x_157.f_1.f_1.clone();
t_162 = x_157.f_1.f_2.clone();
t_163 = x_157.f_1.f_3.clone();
t_164 = x_157.f_1.f_4.clone();
t_165 = x_157.f_1.f_5.clone();
t_166 = x_157.f_1.f_6.clone();
t_167 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = { let __c0 = a0.f_7; (Arc::new(move |_a0: Tstd_Tuple2_21f6e423| -> u8 { k_strata_kernel_operations_Run_branch_92dcbb42_u_l_168(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8>) };
t_175 = x_157.f_1.f_7.clone();
t_176 = k_std_map_entries_a322c2ae(t_175);
t_177 = k_std_array_filter_46c624f8_u(t_174, t_176);
t_178 = k_std_map_of_entries_2a251d8e_u(t_167, t_177);
t_179 = x_157.f_1.f_8.clone();
t_180 = x_157.f_1.f_9.clone();
t_181 = x_157.f_1.f_10.clone();
t_182 = x_157.f_1.f_11.clone();
t_183 = x_157.f_1.f_12.clone();
t_184 = x_157.f_1.f_13.clone();
t_185 = x_157.f_1.f_14.clone();
t_186 = x_157.f_1.f_15.clone();
t_187 = x_157.f_1.f_16;
t_188 = Tstrata_kernel_operations_Run { f_0: t_160, f_1: t_161, f_2: t_162, f_3: t_163, f_4: t_164, f_5: t_165, f_6: t_166, f_7: t_178, f_8: t_179, f_9: t_180, f_10: t_181, f_11: t_182, f_12: t_183, f_13: t_184, f_14: t_185, f_15: t_186, f_16: t_187 };
r_191 = Tstd_Tuple2_5c75fa23 { f_0: t_159, f_1: t_188 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_189: Tstrata_types_DomainError;
let mut t_190: Tstrata_types_Result_bf6b37d9;
v_189 = __f0;
t_190 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_189)) };
r_191 = Tstd_Tuple2_5c75fa23 { f_0: t_190, f_1: x_157.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_194 = r_191;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_192: Tstrata_types_DomainError;
let mut t_193: Tstrata_types_Result_bf6b37d9;
v_192 = __f0;
t_193 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_192)) };
r_194 = Tstd_Tuple2_5c75fa23 { f_0: t_193, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_194;
}

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351__nm_init() -> Arc<String> {
return Arc::new(String::from("step "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351() -> Arc<String> { __nm_konst(17397881307409262572u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351", k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(9642221324724877126u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d", k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871__nm_init() -> Arc<String> {
return Arc::new(String::from(" tests "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871() -> Arc<String> { __nm_konst(5028528373328359646u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871", k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa__nm_init() -> Arc<String> {
return Arc::new(String::from("unmatched"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa() -> Arc<String> { __nm_konst(3376734439888948458u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa", k_strata_kernel_operations_Run_branch_92dcbb42_u_k48c84dfa__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995() -> Tstrata_types_ErrorKind { __nm_konst(13454888081740134094u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995", k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3() -> Arc<String> { __nm_konst(15487307575807755863u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3", k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88() -> Arc<String> { __nm_konst(13032567478983006930u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88", k_strata_kernel_operations_Run_branch_92dcbb42_u_k7f53df88__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(13545011931090981990u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8", k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(3683978017199405347u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111", k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad() -> Arc<String> { __nm_konst(12675317908350510303u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad", k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc() -> Arc<String> { __nm_konst(4491667580956219619u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc", k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052__nm_init() -> Arc<String> {
return Arc::new(String::from(".test"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052() -> Arc<String> { __nm_konst(3884756776250638936u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052", k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a found record"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1() -> Arc<String> { __nm_konst(3170279481403974892u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1", k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1__nm_init) }

fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420__nm_init() -> Arc<String> {
return Arc::new(String::from("matched"));
}

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420() -> Arc<String> { __nm_konst(4671703473887894526u64, "k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420", k_strata_kernel_operations_Run_branch_92dcbb42_u_kdc80c420__nm_init) }

pub fn k_strata_kernel_operations_Run_branch_92dcbb42_u_l_168(mut cp_171: Tstd_Map_7ba94ddd, mut a0: Tstd_Tuple2_21f6e423) -> u8 {
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_170: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_172: Arc<Vec<Arc<String>>>;
let mut t_173: Tstd_Set_284063f7;
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_172 = k_std_map_keys_28cb092c(cp_171);
t_173 = k_std_set_of_array_7ceb5b19_u(t_170, t_172);
return k_std_set_has_d3ea80de_u(t_169, t_173, a0.f_0);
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

pub fn k_strata_kernel_operations_Run_find_493ed76d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut x_0: Tstrata_types_Timestamp;
let mut x_1: Tstrata_types_Principal;
let mut x_2: Tstrata_kernel_rules_Lookup;
let mut x_3: Tstrata_types_TenantSchema;
let mut x_4: Tstd_Map_8000f1a8;
let mut x_5: Tstrata_types_Result_ead41353;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: u8;
let mut r_151: Tstd_Tuple2_5c75fa23;
x_0 = a0.f_0.f_3.clone();
x_1 = a0.f_0.f_1.clone();
x_2 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
x_3 = a0.f_8.f_5.clone();
x_4 = x_3.f_1;
x_5 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(x_2.clone(), a2.clone());
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_has_603daa88_u(t_6, x_4, a2.clone());
if (t_7) != 0 {
r_151 = k_strata_kernel_operations_Run_find_493ed76d_u_o0(x_5, x_2, x_1, x_0, a0, a3, a1, a2, a4);
} else {
r_151 = k_strata_kernel_operations_Run_find_493ed76d_u_o4(a0, a1, a2);
}
return r_151;
}

fn k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d() -> Tstrata_types_ErrorKind { __nm_konst(931569340141408896u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d", k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k10362183__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k10362183() -> Tstrata_types_Value { __nm_konst(2675029342180287052u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k10362183", k_strata_kernel_operations_Run_find_493ed76d_u_k10362183__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b() -> Arc<String> { __nm_konst(14384695879419387935u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b", k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce() -> Tstrata_types_ErrorKind { __nm_konst(2924187714786460751u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce", k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632__nm_init() -> Arc<String> {
return Arc::new(String::from(" matches "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632() -> Arc<String> { __nm_konst(6845665126038172141u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632", k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941__nm_init() -> Arc<String> {
return Arc::new(String::from(".predicate"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941() -> Arc<String> { __nm_konst(6535125190634172857u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941", k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6() -> Tstrata_types_ErrorKind { __nm_konst(12185074841566023616u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6", k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(2320956481530894567u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf", k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d() -> Arc<String> { __nm_konst(6152452555326361677u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d", k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a__nm_init() -> Tstrata_types_Result_ef3e8f43 {
let mut t_0: Arc<Vec<Tstrata_types_RecordId>>;
t_0 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
return Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(t_0)) };
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a() -> Tstrata_types_Result_ef3e8f43 { __nm_konst(10204315047852418285u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a", k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae() -> Arc<String> { __nm_konst(4387284882763528225u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae", k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4__nm_init() -> Arc<String> {
return Arc::new(String::from(".predicate: "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4() -> Arc<String> { __nm_konst(16696312325456724794u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4", k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5__nm_init() -> Arc<String> {
return Arc::new(String::from(" records match step "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5() -> Arc<String> { __nm_konst(18020223133890507010u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5", k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57() -> Arc<String> { __nm_konst(16183447834260515926u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57", k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11() -> Arc<String> { __nm_konst(13634828013082519379u64, "k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11", k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8__nm_init() -> Arc<String> {
return Arc::new(String::from(", where at most one may"));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8() -> Arc<String> { __nm_konst(12715644028706640361u64, "k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8", k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8__nm_init) }

fn k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf() -> Arc<String> { __nm_konst(15528891596325360420u64, "k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf", k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf__nm_init) }

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o0(mut x_5: Tstrata_types_Result_ead41353, mut x_2: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_Principal, mut x_0: Tstrata_types_Timestamp, mut a0: Tstrata_kernel_operations_Run, mut a3: Tstrata_types_Expr, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut r_139: Tstd_Tuple2_5c75fa23;
let mut r_151: Tstd_Tuple2_5c75fa23;
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_8: Arc<Vec<Tstrata_types_Record>>;
v_8 = __f0;
r_139 = k_strata_kernel_operations_Run_find_493ed76d_u_o1(v_8, x_2, x_1, x_0, a0, a3, a1, a2, a4);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_137: Tstrata_types_DomainError;
let mut t_138: Tstrata_types_Result_bf6b37d9;
v_137 = __f0;
t_138 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_137)) };
r_139 = Tstd_Tuple2_5c75fa23 { f_0: t_138, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_139;
return r_151;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o1(mut v_8: Arc<Vec<Tstrata_types_Record>>, mut x_2: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_Principal, mut x_0: Tstrata_types_Timestamp, mut a0: Tstrata_kernel_operations_Run, mut a3: Tstrata_types_Expr, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_9: Tstrata_types_Result_ef3e8f43;
let mut t_10: Tstrata_types_Result_ef3e8f43;
let mut t_12: u64;
let mut t_13: u64;
let mut r_136: Tstd_Tuple2_5c75fa23;
let mut r_139: Tstd_Tuple2_5c75fa23;
t_9 = k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.operations.Run.find");
let mut t_11: Tstrata_types_Record;
let mut r_57: Tstrata_types_Result_ef3e8f43;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef3e8f43::C0(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_RecordId>>;
v_15 = __f0.clone();
r_57 = k_strata_kernel_operations_Run_find_493ed76d_u_o2(x_2.clone(), x_1.clone(), t_11, x_0.clone(), a0.clone(), a3.clone(), v_15, a1.clone());
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
r_57 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_57;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ef3e8f43::C0(__f0) => {
let mut v_58: Arc<Vec<Tstrata_types_RecordId>>;
v_58 = __f0;
r_136 = k_strata_kernel_operations_Run_find_493ed76d_u_o3(v_58, a0, a1, a2, a4);
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
let mut v_134: Tstrata_types_DomainError;
let mut t_135: Tstrata_types_Result_bf6b37d9;
v_134 = __f0;
t_135 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_134)) };
r_136 = Tstd_Tuple2_5c75fa23 { f_0: t_135, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_136;
return r_139;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o2(mut x_2: Tstrata_kernel_rules_Lookup, mut x_1: Tstrata_types_Principal, mut t_11: Tstrata_types_Record, mut x_0: Tstrata_types_Timestamp, mut a0: Tstrata_kernel_operations_Run, mut a3: Tstrata_types_Expr, mut v_15: Arc<Vec<Tstrata_types_RecordId>>, mut a1: Arc<String>) -> Tstrata_types_Result_ef3e8f43 {
let mut t_16: Tstrata_types_Result_c4a3b3f7;
let mut r_55: Tstrata_types_Result_ef3e8f43;
let mut r_57: Tstrata_types_Result_ef3e8f43;
t_16 = k_strata_kernel_read_visible_in_a16c2a52_u(x_2.clone(), x_1.clone(), t_11.clone(), x_0.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_17: u8;
let mut r_53: Tstrata_types_Result_ef3e8f43;
v_17 = __f0;
if (v_17) != 0 {
let mut t_18: Tstd_Option_f8e46209;
let mut t_19: Tstd_Option_f8e46209;
let mut t_20: Tstd_Option_f8e46209;
let mut t_21: Tstd_Option_af2ab5ca;
let mut t_22: Tstrata_kernel_expr_Env;
let mut t_23: Tstrata_types_Result_f9bc265d;
let mut r_52: Tstrata_types_Result_ef3e8f43;
t_18 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_19 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_20 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_21 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2.clone())) };
t_22 = Tstrata_kernel_expr_Env { f_0: t_18, f_1: t_19, f_2: t_20, f_3: a0.f_7.clone(), f_4: x_0.clone(), f_5: x_1.clone(), f_6: a0.f_5.clone(), f_7: t_21 };
t_23 = k_strata_kernel_expr_holds_7b3c8b1f_u(a3.clone(), t_22);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_24: u8;
let mut r_26: Tstrata_types_Result_ef3e8f43;
v_24 = __f0;
if (v_24) != 0 {
let mut t_25: Arc<Vec<Tstrata_types_RecordId>>;
t_25 = { let mut __t = v_15; let __v = t_11.f_0; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
r_26 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(t_25)) };
} else {
r_26 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(v_15)) };
}
r_52 = r_26;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_27: Tstrata_types_EvalError;
let mut t_28: Tstd_Option_f8e46209;
let mut t_29: Tstd_Option_f8e46209;
let mut t_30: Tstd_Option_f8e46209;
let mut t_31: Tstd_Option_af2ab5ca;
let mut t_32: Tstrata_kernel_expr_Env;
let mut t_33: Tstd_Option_6699705b;
let mut r_51: Tstrata_types_DomainError;
v_27 = __f0;
t_28 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_29 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_30 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11)) };
t_31 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2)) };
t_32 = Tstrata_kernel_expr_Env { f_0: t_28, f_1: t_29, f_2: t_30, f_3: a0.f_7.clone(), f_4: x_0, f_5: x_1, f_6: a0.f_5.clone(), f_7: t_31 };
t_33 = k_strata_kernel_rules_missing_error_4c4b271b_u(a3.clone(), t_32);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_34: Tstrata_types_ErrorKind;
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
let mut t_49: Arc<String>;
t_34 = k_strata_kernel_operations_Run_find_493ed76d_u_k2f1ee6f6();
t_35 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_36 = a0.f_2.f_0.clone();
t_37 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_38 = k_strata_kernel_operations_Run_find_493ed76d_u_k1e213941();
t_39 = __nm_cat(a1.clone(), &*{t_38});
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = __nm_cat(t_36, &*{t_40});
t_42 = __nm_cat(t_35, &*{t_41});
t_43 = k_strata_kernel_operations_Run_find_493ed76d_u_k6eb851e4();
t_44 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(a3);
t_45 = k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11();
t_46 = __nm_cat(t_45, &*{v_27.f_0});
t_47 = __nm_cat(t_44, &*{t_46});
t_48 = __nm_cat(t_43, &*{t_47});
t_49 = __nm_cat(a1, &*{t_48});
r_51 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_34, t_42, t_49);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_50: Tstrata_types_DomainError;
v_50 = __f0;
r_51 = v_50;
}
_ => {
__nm_trap();
}
}
}
r_52 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C1(r_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(v_15)) };
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_54: Tstrata_types_DomainError;
v_54 = __f0;
r_55 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
return r_57;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o3(mut v_58: Arc<Vec<Tstrata_types_RecordId>>, mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: u8;
let mut r_133: Tstd_Tuple2_5c75fa23;
let mut r_136: Tstd_Tuple2_5c75fa23;
t_59 = __nm_bofu((((v_58.len() as u64)) as u128));
t_60 = Big::S(0i64);
t_61 = __nm_beq(t_59, t_60);
if (t_61) != 0 {
let mut t_62: Tstrata_types_Result_bf6b37d9;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Tstrata_types_Value;
let mut t_65: Tstd_Map_7ba94ddd;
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
let mut t_77: Tstrata_types_Check;
let mut t_78: Arc<Vec<Tstrata_types_Check>>;
let mut t_79: Tstrata_kernel_operations_Run;
t_62 = k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf();
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_operations_Run_find_493ed76d_u_k10362183();
t_65 = k_std_map_insert_6f72ce72_u(t_63, a0.f_7, a1.clone(), t_64);
t_66 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_67 = a0.f_2.f_0.clone();
t_68 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_69 = __nm_cat(t_68, &*{a1.clone()});
t_70 = __nm_cat(t_67, &*{t_69});
t_71 = __nm_cat(t_66, &*{t_70});
t_72 = k_strata_kernel_operations_Run_find_493ed76d_u_k12be726b();
t_73 = k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632();
t_74 = __nm_cat(t_73, &*{a1});
t_75 = __nm_cat(a2.f_0, &*{t_74});
t_76 = __nm_cat(t_72, &*{t_75});
t_77 = Tstrata_types_Check { f_0: t_71, f_1: 1u8, f_2: t_76 };
t_78 = { let mut __t = a0.f_12; let __v = t_77; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
t_79 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: t_65, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: t_78, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
r_133 = Tstd_Tuple2_5c75fa23 { f_0: t_62, f_1: t_79 };
} else {
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: u8;
let mut r_132: Tstd_Tuple2_5c75fa23;
t_80 = __nm_bofu((((v_58.len() as u64)) as u128));
t_81 = Big::S(1i64);
t_82 = __nm_beq(t_80, t_81);
if (t_82) != 0 {
let mut t_83: Tstrata_types_Result_bf6b37d9;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Tstrata_types_RecordId;
let mut t_88: Tstrata_types_Value;
let mut t_89: Tstd_Map_7ba94ddd;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Big;
let mut t_98: Big;
let mut t_99: Tstrata_types_RecordId;
let mut t_100: Big;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_types_Check;
let mut t_108: Arc<Vec<Tstrata_types_Check>>;
let mut t_109: Tstrata_kernel_operations_Run;
t_83 = k_strata_kernel_operations_Run_find_493ed76d_u_k3278faaf();
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = Big::S(0i64);
t_86 = __nm_bofu((((v_58.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.find", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_87 = v_58[__nm_ix(((__nm_btos(t_85)) as u64))].clone();
t_88 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_87)) };
t_89 = k_std_map_insert_6f72ce72_u(t_84, a0.f_7, a1.clone(), t_88);
t_90 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_91 = a0.f_2.f_0.clone();
t_92 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_93 = __nm_cat(t_92, &*{a1.clone()});
t_94 = __nm_cat(t_91, &*{t_93});
t_95 = __nm_cat(t_90, &*{t_94});
t_96 = k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57();
t_97 = Big::S(0i64);
t_98 = __nm_bofu((((v_58.len() as u64)) as u128));
if (((__nm_blt(t_97.clone(), Big::S(0i64))) | (__nm_ble(t_98, t_97.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.find", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_99 = {v_58}[__nm_ix(((__nm_btos(t_97)) as u64))].clone();
t_100 = __nm_bofu(((t_99.f_0) as u128));
t_101 = __nm_bdec(t_100);
t_102 = k_strata_kernel_operations_Run_find_493ed76d_u_k1b34b632();
t_103 = __nm_cat(t_102, &*{a1});
t_104 = __nm_cat(t_101, &*{t_103});
t_105 = __nm_cat(t_96, &*{t_104});
t_106 = __nm_cat(a2.f_0, &*{t_105});
t_107 = Tstrata_types_Check { f_0: t_95, f_1: 1u8, f_2: t_106 };
t_108 = { let mut __t = a0.f_12; let __v = t_107; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
t_109 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: t_89, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: t_108, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
r_132 = Tstd_Tuple2_5c75fa23 { f_0: t_83, f_1: t_109 };
} else {
let mut t_110: Tstrata_types_ErrorKind;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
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
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Tstrata_types_DomainError;
let mut t_131: Tstrata_types_Result_bf6b37d9;
t_110 = k_strata_kernel_operations_Run_find_493ed76d_u_k07358f7d();
t_111 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_112 = a0.f_2.f_0.clone();
t_113 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_114 = __nm_cat(t_113, &*{a1.clone()});
t_115 = __nm_cat(t_112, &*{t_114});
t_116 = __nm_cat(t_111, &*{t_115});
t_117 = k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11();
t_118 = __nm_bofu(((({v_58}.len() as u64)) as u128));
t_119 = __nm_bdec(t_118);
t_120 = k_strata_kernel_operations_Run_find_493ed76d_u_k75f96d57();
t_121 = k_strata_kernel_operations_Run_find_493ed76d_u_k7077cef5();
t_122 = k_strata_kernel_operations_Run_find_493ed76d_u_kb609b6d8();
t_123 = __nm_cat(a1, &*{t_122});
t_124 = __nm_cat(t_121, &*{t_123});
t_125 = __nm_cat(a2.f_0, &*{t_124});
t_126 = __nm_cat(t_120, &*{t_125});
t_127 = __nm_cat(t_119, &*{t_126});
t_128 = __nm_cat(t_117, &*{t_127});
t_129 = __nm_cat(a4, &*{t_128});
t_130 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_110, t_116, t_129);
t_131 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_130)) };
r_132 = Tstd_Tuple2_5c75fa23 { f_0: t_131, f_1: a0 };
}
r_133 = r_132;
}
r_136 = r_133;
return r_136;
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u_o4(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_5c75fa23 {
let mut t_140: Tstrata_types_ErrorKind;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Tstrata_types_DomainError;
let mut t_150: Tstrata_types_Result_bf6b37d9;
let mut r_151: Tstd_Tuple2_5c75fa23;
t_140 = k_strata_kernel_operations_Run_find_493ed76d_u_k14e455ce();
t_141 = k_strata_kernel_operations_Run_find_493ed76d_u_k4debf2ae();
t_142 = a0.f_2.f_0.clone();
t_143 = k_strata_kernel_operations_Run_find_493ed76d_u_k32c3b76d();
t_144 = __nm_cat(t_143, &*{a1});
t_145 = __nm_cat(t_142, &*{t_144});
t_146 = __nm_cat(t_141, &*{t_145});
t_147 = k_strata_kernel_operations_Run_find_493ed76d_u_kc44447bf();
t_148 = __nm_cat(t_147, &*{a2.f_0});
t_149 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_140, t_146, t_148);
t_150 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_149)) };
r_151 = Tstd_Tuple2_5c75fa23 { f_0: t_150, f_1: a0 };
return r_151;
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_TenantState) -> Tstrata_types_TransitionResult {
let mut x_0: u64;
let mut t_1: Big;
let mut t_2: u64;
let mut t_3: u64;
let mut x_4: Tstrata_types_StateRevision;
let mut t_5: Big;
let mut t_6: u64;
let mut x_7: u64;
let mut t_8: Big;
let mut t_21: Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>;
let mut x_22: Arc<Vec<Tstrata_types_DomainEvent>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>;
let mut t_25: Arc<Vec<Tstrata_types_Effect>>;
let mut t_26: u64;
let mut t_27: u64;
let mut x_29: Arc<Vec<Tstrata_types_Effect>>;
let mut t_30: Tstd_Option_41bef1c5;
let mut t_31: u64;
let mut t_32: Big;
let mut t_33: u64;
let mut t_34: u64;
let mut x_35: Tstrata_types_StateDelta;
let mut t_36: Tstrata_types_Output;
x_0 = a1.f_2.f_0.clone();
t_1 = Big::S(1i64);
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_2 = ((__nm_btos(t_1)) as u64);
t_3 = (x_0).wrapping_add(t_2);
x_4 = Tstrata_types_StateRevision { f_0: t_3 };
t_5 = Big::S(1i64);
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_6 = ((__nm_btos(t_5)) as u64);
x_7 = (a1.f_4.clone()).wrapping_add(t_6);
t_8 = __nm_bofu((((a0.f_11.len() as u64)) as u128));
t_21 = { let __c0 = a1.f_0.clone(); let __c1 = x_7; let __c2 = x_4.clone(); let __c3 = a0.f_0.f_3.clone(); let __c4 = a0.f_0.f_1.clone(); let __c5 = a0.f_0.f_4.clone(); let __c6 = a0.f_11; (Arc::new(move |_a0: Big| -> Tstrata_types_DomainEvent { k_strata_kernel_operations_Run_finish_8c83633b_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>) };
x_22 = k_std_array_tabulate_baa081a8_u(t_8, t_21);
t_24 = { (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { k_strata_kernel_operations_Run_finish_8c83633b_u_l_23(_a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>) };
t_25 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_26 = 0u64;
t_27 = (x_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.operations.Run.finish");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
{ let __v = (&*(t_24.clone()))(x_22[__nm_ix(t_26)].clone()); __nm_push("strata.kernel.operations.Run.finish", &mut t_25, __v); }
t_26 = (t_26).wrapping_add(1u64);
}
x_29 = t_25;
t_30 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(a1.f_2)) };
t_31 = a0.f_8.f_3;
t_32 = __nm_bofu((((x_22.len() as u64)) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_32.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_33 = ((__nm_btos(t_32)) as u64);
t_34 = (a1.f_4).wrapping_add(t_33);
x_35 = Tstrata_types_StateDelta { f_0: a1.f_0, f_1: t_30, f_2: x_4, f_3: t_31, f_4: t_34, f_5: a0.f_10 };
t_36 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C8(a0.f_2, a0.f_13, a0.f_14, a0.f_15, a0.f_16)) };
return Tstrata_types_TransitionResult { f_0: x_35, f_1: x_22, f_2: x_29, f_3: a0.f_12, f_4: t_36 };
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u_l_23(mut a0: Tstrata_types_DomainEvent) -> Tstrata_types_Effect {
return Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(a0.f_1)) };
}

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u_l_9(mut cp_10: Tstrata_types_TenantId, mut cp_11: u64, mut cp_14: Tstrata_types_StateRevision, mut cp_15: Tstrata_types_Timestamp, mut cp_16: Tstrata_types_Principal, mut cp_17: Arc<String>, mut cp_18: Arc<Vec<Tstrata_types_EventBody>>, mut a0: Big) -> Tstrata_types_DomainEvent {
let mut t_12: u64;
let mut t_13: u64;
let mut t_19: Big;
let mut t_20: Tstrata_types_EventBody;
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_12 = ((__nm_btos(a0.clone())) as u64);
t_13 = (cp_11).wrapping_add(t_12);
t_19 = __nm_bofu((((cp_18.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_19, a0.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.finish", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_20 = {cp_18}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
return Tstrata_types_DomainEvent { f_0: cp_10, f_1: t_13, f_2: cp_14, f_3: cp_15, f_4: cp_16, f_5: cp_17, f_6: t_20 };
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_c4a3b3f7 {
let mut x_0: Tstrata_types_Timestamp;
let mut x_1: Tstrata_types_Principal;
let mut x_2: Tstrata_kernel_rules_Lookup;
let mut t_3: Tstd_Option_af2ab5ca;
let mut x_4: Tstrata_kernel_expr_Env;
let mut x_5: Tstrata_types_Result_f9bc265d;
let mut r_26: Tstrata_types_Result_c4a3b3f7;
x_0 = a0.f_0.f_3.clone();
x_1 = a0.f_0.f_1.clone();
x_2 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
t_3 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2)) };
x_4 = Tstrata_kernel_expr_Env { f_0: a0.f_6.clone(), f_1: a0.f_6.clone(), f_2: a0.f_6.clone(), f_3: a0.f_7.clone(), f_4: x_0, f_5: x_1, f_6: a0.f_5.clone(), f_7: t_3 };
x_5 = k_strata_kernel_expr_holds_7b3c8b1f_u(a2.clone(), x_4.clone());
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_6: u8;
v_6 = __f0;
r_26 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_6)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_7: Tstrata_types_EvalError;
let mut t_8: Tstd_Option_6699705b;
let mut r_25: Tstrata_types_Result_c4a3b3f7;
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
let mut t_23: Tstrata_types_DomainError;
t_9 = k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7();
t_10 = k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab();
t_11 = a0.f_2.f_0.clone();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{a1.clone()});
t_16 = k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2();
t_17 = __nm_cat(a1, &*{t_16});
t_18 = k_strata_fn_lang_print_cf1bc3af(a2);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = __nm_cat(t_21, &*{v_7.f_0});
t_23 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_9, t_15, t_22);
r_25 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_23)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_24: Tstrata_types_DomainError;
v_24 = __f0;
r_25 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_24)) };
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
return r_26;
}

fn k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22() -> Arc<String> { __nm_konst(13249255680980772820u64, "k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22", k_strata_kernel_operations_Run_holds_68773a95_u_k016eaf22__nm_init) }

fn k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab() -> Arc<String> { __nm_konst(12975486593993573981u64, "k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab", k_strata_kernel_operations_Run_holds_68773a95_u_k327375ab__nm_init) }

fn k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2() -> Arc<String> { __nm_konst(12352740308610941023u64, "k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2", k_strata_kernel_operations_Run_holds_68773a95_u_k359ef3c2__nm_init) }

fn k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7() -> Tstrata_types_ErrorKind { __nm_konst(2809636850107897452u64, "k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7", k_strata_kernel_operations_Run_holds_68773a95_u_kf7a817e7__nm_init) }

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

pub fn k_strata_kernel_operations_Run_post_4eba9b3e_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_TenantOperationPostingOwner, mut a3: Tstrata_types_LedgerUnit, mut a4: Tstd_Option_28e54c83, mut a5: Tstrata_types_Expr, mut a6: Arc<String>, mut a7: Tstd_Option_28e54c83) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Result_3847f1f4;
let mut r_152: Tstd_Tuple2_5c75fa23;
t_0 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
let mut v_1: Tstrata_types_LedgerOwner;
let mut t_2: Tstrata_types_Result_3b9ac4ba;
let mut r_149: Tstd_Tuple2_5c75fa23;
v_1 = __f0;
t_2 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), a4);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
let mut v_3: Tstd_Option_19a690c6;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_Result_bfc7cff4;
let mut r_146: Tstd_Tuple2_5c75fa23;
v_3 = __f0;
t_4 = k_strata_kernel_operations_Run_post_4eba9b3e_u_kac71bbcc();
t_5 = __nm_cat(a1.clone(), &*{t_4});
t_6 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_5, a5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_7: Tstrata_types_Value;
let mut r_143: Tstd_Tuple2_5c75fa23;
v_7 = __f0;
{ let __nm_s = v_7.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_47: i64;
let mut r_55: Tstrata_types_Result_e830d00b;
let mut r_62: Tstd_Tuple2_5c75fa23;
v_47 = __f0.clone();
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_48: Arc<String>;
t_48 = k_strata_kernel_operations_posting_key_1acdc483_u(a0.f_2.clone(), a0.f_3.clone(), a0.f_4.clone(), a1);
r_55 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_48)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_49: Tstrata_types_Expr;
let mut t_50: Tstrata_types_Result_e830d00b;
let mut r_54: Tstrata_types_Result_e830d00b;
v_49 = __f0;
t_50 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), v_49);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_51: Arc<String>;
let mut t_52: Arc<String>;
v_51 = __f0;
t_52 = k_strata_kernel_operations_reference_key_c7658476_u(a0.f_2.clone(), v_51, a1);
r_54 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_52)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_53: Tstrata_types_DomainError;
v_53 = __f0;
r_54 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_53)) };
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
{ let __nm_s = r_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Tstrata_types_LedgerAmount;
let mut t_58: Tstd_Option_dc91a3d8;
let mut t_59: Tstrata_types_LedgerPostingRequest;
v_56 = __f0;
t_57 = Tstrata_types_LedgerAmount { f_0: v_47 };
t_58 = k_strata_kernel_operations_Run_post_4eba9b3e_u_kc6d52499();
t_59 = Tstrata_types_LedgerPostingRequest { f_0: v_1, f_1: a3, f_2: t_57, f_3: v_56, f_4: a6, f_5: t_58, f_6: v_3 };
r_62 = k_strata_kernel_operations_Run_post_to_led_7da781ea_u(a0, t_59);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_60: Tstrata_types_DomainError;
let mut t_61: Tstrata_types_Result_bf6b37d9;
v_60 = __f0;
t_61 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_60)) };
r_62 = Tstd_Tuple2_5c75fa23 { f_0: t_61, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_62;
}
_ => {
let mut t_8: Tstrata_types_ErrorKind;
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
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_DomainError;
let mut t_26: Tstrata_types_Result_bf6b37d9;
t_8 = k_strata_kernel_operations_Run_post_4eba9b3e_u_k96edd67d();
t_9 = k_strata_kernel_operations_Run_post_4eba9b3e_u_k6a0ee096();
t_10 = a0.f_2.f_0.clone();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_operations_Run_post_4eba9b3e_u_kaa4332e7();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{a1.clone()});
t_15 = k_strata_kernel_operations_Run_post_4eba9b3e_u_kac71bbcc();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_operations_Run_post_4eba9b3e_u_kb85b200f();
t_18 = __nm_cat(t_17, &*{a1});
t_19 = k_strata_kernel_operations_Run_post_4eba9b3e_u_k017367aa();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_types_Value_kind_9a8444fc(v_7);
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_operations_Run_post_4eba9b3e_u_k8217b80e();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_8, t_16, t_24);
t_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_25)) };
r_143 = Tstd_Tuple2_5c75fa23 { f_0: t_26, f_1: a0 };
}
}
}
r_146 = r_143;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_144: Tstrata_types_DomainError;
let mut t_145: Tstrata_types_Result_bf6b37d9;
v_144 = __f0;
t_145 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_144)) };
r_146 = Tstd_Tuple2_5c75fa23 { f_0: t_145, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_146;
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
let mut v_147: Tstrata_types_DomainError;
let mut t_148: Tstrata_types_Result_bf6b37d9;
v_147 = __f0;
t_148 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_147)) };
r_149 = Tstd_Tuple2_5c75fa23 { f_0: t_148, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_149;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
let mut v_150: Tstrata_types_DomainError;
let mut t_151: Tstrata_types_Result_bf6b37d9;
v_150 = __f0;
t_151 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_150)) };
r_152 = Tstd_Tuple2_5c75fa23 { f_0: t_151, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_152;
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

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Arc<Vec<Tstrata_types_TenantOperationLeg>>, mut a3: Arc<String>, mut a4: Tstd_Option_28e54c83) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Result_facc47af;
let mut t_1: Tstrata_types_Result_facc47af;
let mut t_3: u64;
let mut t_4: u64;
let mut r_198: Tstd_Tuple2_5c75fa23;
t_0 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ke270d658();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.operations.Run.post_transaction");
let mut t_2: Tstrata_types_TenantOperationLeg;
let mut r_171: Tstrata_types_Result_facc47af;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_facc47af::C0(__f0) => {
let mut v_6: Tstd_Tuple2_73c56a23;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_Result_bfc7cff4;
let mut r_169: Tstrata_types_Result_facc47af;
v_6 = __f0;
t_7 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k502a7473();
t_8 = __nm_cat(a1.clone(), &*{t_7});
t_9 = __nm_bdec(v_6.f_0.clone());
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_12, t_2.f_3);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_14: Tstrata_types_Value;
let mut r_167: Tstrata_types_Result_facc47af;
v_14 = __f0;
{ let __nm_s = v_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_60: i64;
let mut t_61: Tstrata_types_Result_3847f1f4;
let mut r_74: Tstrata_types_Result_facc47af;
v_60 = __f0.clone();
t_61 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_2.f_0);
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
let mut v_62: Tstrata_types_LedgerOwner;
let mut t_63: Tstrata_types_Result_3b9ac4ba;
let mut r_72: Tstrata_types_Result_facc47af;
v_62 = __f0;
t_63 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_2.f_2);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
let mut v_64: Tstd_Option_19a690c6;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Tstrata_types_LedgerAmount;
let mut t_68: Tstrata_types_LedgerLeg;
let mut t_69: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut t_70: Tstd_Tuple2_73c56a23;
v_64 = __f0;
t_65 = Big::S(1i64);
t_66 = __nm_badd(v_6.f_0, t_65);
t_67 = Tstrata_types_LedgerAmount { f_0: v_60 };
t_68 = Tstrata_types_LedgerLeg { f_0: v_62, f_1: t_2.f_1, f_2: t_67, f_3: v_64 };
t_69 = { let mut __t = v_6.f_1; let __v = t_68; __nm_push("strata.kernel.operations.Run.post_transaction", &mut __t, __v); __t };
t_70 = Tstd_Tuple2_73c56a23 { f_0: t_66, f_1: t_69 };
r_72 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C0(t_70)) };
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
let mut v_71: Tstrata_types_DomainError;
v_71 = __f0;
r_72 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_72;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
let mut v_73: Tstrata_types_DomainError;
v_73 = __f0;
r_74 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_74;
}
_ => {
let mut t_15: Tstrata_types_ErrorKind;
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
let mut t_36: Tstrata_types_DomainError;
t_15 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef();
t_16 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3();
t_17 = a0.f_2.f_0.clone();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = __nm_cat(t_20, &*{a1.clone()});
t_22 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029();
t_25 = __nm_bdec(v_6.f_0);
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(t_28, &*{a1.clone()});
t_30 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_types_Value_kind_9a8444fc(v_14);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_15, t_23, t_35);
r_167 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_36)) };
}
}
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_168: Tstrata_types_DomainError;
v_168 = __f0;
r_169 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_168)) };
}
_ => {
__nm_trap();
}
}
}
r_171 = r_169;
}
__nm_Tstrata_types_Result_facc47af::C1(__f0) => {
let mut v_170: Tstrata_types_DomainError;
v_170 = __f0;
r_171 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(v_170)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_171;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_facc47af::C0(__f0) => {
let mut v_172: Tstd_Tuple2_73c56a23;
let mut r_180: Tstrata_types_Result_e830d00b;
let mut r_195: Tstd_Tuple2_5c75fa23;
v_172 = __f0;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_173: Arc<String>;
t_173 = k_strata_kernel_operations_posting_key_1acdc483_u(a0.f_2.clone(), a0.f_3.clone(), a0.f_4.clone(), a1);
r_180 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_173)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_174: Tstrata_types_Expr;
let mut t_175: Tstrata_types_Result_e830d00b;
let mut r_179: Tstrata_types_Result_e830d00b;
v_174 = __f0;
t_175 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), v_174);
{ let __nm_s = t_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_176: Arc<String>;
let mut t_177: Arc<String>;
v_176 = __f0;
t_177 = k_strata_kernel_operations_reference_key_c7658476_u(a0.f_2.clone(), v_176, a1);
r_179 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_177)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_178: Tstrata_types_DomainError;
v_178 = __f0;
r_179 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_178)) };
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
{ let __nm_s = r_180;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Tstd_Option_1e1b3699;
let mut x_184: Tstrata_types_LedgerTransaction;
let mut t_185: Tstrata_types_State;
let mut t_186: Tstrata_types_Result_cbcfbeac;
let mut r_192: Tstd_Tuple2_5c75fa23;
v_181 = __f0;
t_182 = a0.f_2.f_0.clone();
t_183 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kf18e6a66();
x_184 = Tstrata_types_LedgerTransaction { f_0: t_182, f_1: v_181, f_2: a3, f_3: t_183, f_4: v_172.f_1 };
t_185 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_186 = k_strata_kernel_ledger_transaction_post_9fd77b34_u(t_185, a0.f_10.clone(), x_184, a0.f_0.clone());
{ let __nm_s = t_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_187: Tstrata_kernel_ledger_Decided;
let mut t_188: Tstrata_types_Result_bf6b37d9;
let mut t_189: Tstrata_kernel_operations_Run;
v_187 = __f0;
t_188 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kecd0f12f();
t_189 = k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(a0, v_187);
r_192 = Tstd_Tuple2_5c75fa23 { f_0: t_188, f_1: t_189 };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_190: Tstrata_types_DomainError;
let mut t_191: Tstrata_types_Result_bf6b37d9;
v_190 = __f0;
t_191 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_190)) };
r_192 = Tstd_Tuple2_5c75fa23 { f_0: t_191, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_195 = r_192;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_193: Tstrata_types_DomainError;
let mut t_194: Tstrata_types_Result_bf6b37d9;
v_193 = __f0;
t_194 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_193)) };
r_195 = Tstd_Tuple2_5c75fa23 { f_0: t_194, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_195;
}
__nm_Tstrata_types_Result_facc47af::C1(__f0) => {
let mut v_196: Tstrata_types_DomainError;
let mut t_197: Tstrata_types_Result_bf6b37d9;
v_196 = __f0;
t_197 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_196)) };
r_198 = Tstd_Tuple2_5c75fa23 { f_0: t_197, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_198;
}

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376__nm_init() -> Arc<String> {
return Arc::new(String::from(".amount"));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376() -> Arc<String> { __nm_konst(12410262509705675326u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376", k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029__nm_init() -> Arc<String> {
return Arc::new(String::from("the amount of leg "));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029() -> Arc<String> { __nm_konst(894705455264482977u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029", k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a__nm_init() -> Arc<String> {
return Arc::new(String::from(" of step "));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a() -> Arc<String> { __nm_konst(17530891118130118932u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a", k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k502a7473__nm_init() -> Arc<String> {
return Arc::new(String::from(".legs."));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k502a7473() -> Arc<String> { __nm_konst(6671493007714796620u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_k502a7473", k_strata_kernel_operations_Run_post_transa_471e04c4_u_k502a7473__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d() -> Arc<String> { __nm_konst(11292654720701764400u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d", k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51() -> Arc<String> { __nm_konst(9111465465037539582u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51", k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c__nm_init() -> Arc<String> {
return Arc::new(String::from(", not an int"));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c() -> Arc<String> { __nm_konst(4533806266147874061u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c", k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef() -> Tstrata_types_ErrorKind { __nm_konst(53466146125942156u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef", k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_ke270d658__nm_init() -> Tstrata_types_Result_facc47af {
let mut t_0: Big;
let mut t_1: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut t_2: Tstd_Tuple2_73c56a23;
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstrata_types_LedgerLeg>::new());
t_2 = Tstd_Tuple2_73c56a23 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C0(t_2)) };
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_ke270d658() -> Tstrata_types_Result_facc47af { __nm_konst(1058759952710733206u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_ke270d658", k_strata_kernel_operations_Run_post_transa_471e04c4_u_ke270d658__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kecd0f12f__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kecd0f12f() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(16438092842589890497u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_kecd0f12f", k_strata_kernel_operations_Run_post_transa_471e04c4_u_kecd0f12f__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kf18e6a66__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kf18e6a66() -> Tstd_Option_1e1b3699 { __nm_konst(11456926790393829556u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_kf18e6a66", k_strata_kernel_operations_Run_post_transa_471e04c4_u_kf18e6a66__nm_init) }

fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3() -> Arc<String> { __nm_konst(15814591633643175096u64, "k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3", k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3__nm_init) }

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

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_DomainError) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: u8;
let mut r_20: Tstrata_types_DomainError;
t_0 = k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7();
t_1 = k_strata_types_ErrorKind_eq_2f326402_u(a2.f_0.clone(), t_0);
if (t_1) != 0 {
r_20 = a2;
} else {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_5: Arc<Vec<Tstrata_types_Check>>;
let mut x_6: Arc<Vec<Tstrata_types_Check>>;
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
let mut t_18: Tstrata_types_Check;
let mut t_19: Arc<Vec<Tstrata_types_Check>>;
t_2 = __nm_bofu((((a2.f_2.len() as u64)) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
r_5 = a0.f_12;
} else {
r_5 = a2.f_2;
}
x_6 = r_5;
t_7 = k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2();
t_8 = __nm_cat(t_7, &*{a1.clone()});
t_9 = k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e();
t_10 = __nm_cat(t_9, &*{a2.f_1.clone()});
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6();
t_13 = a0.f_2.f_0;
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{a1});
t_18 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_17, a2.f_1);
t_19 = { let mut __t = x_6; let __v = t_18; __nm_push("strata.kernel.operations.Run.refused", &mut __t, __v); __t };
r_20 = Tstrata_types_DomainError { f_0: a2.f_0, f_1: t_11, f_2: t_19, f_3: a2.f_3 };
}
return r_20;
}

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e() -> Arc<String> { __nm_konst(8499153633276705843u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e", k_strata_kernel_operations_Run_refused_79d8c18d_u_k3718560e__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2__nm_init() -> Arc<String> {
return Arc::new(String::from("step "));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2() -> Arc<String> { __nm_konst(3692902282593600049u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2", k_strata_kernel_operations_Run_refused_79d8c18d_u_k87bd17c2__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7() -> Tstrata_types_ErrorKind { __nm_konst(13666310170503557488u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7", k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674__nm_init() -> Arc<String> {
return Arc::new(String::from(":step:"));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674() -> Arc<String> { __nm_konst(13623831523140319680u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674", k_strata_kernel_operations_Run_refused_79d8c18d_u_ke583c674__nm_init) }

fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6() -> Arc<String> { __nm_konst(8432739852119729371u64, "k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6", k_strata_kernel_operations_Run_refused_79d8c18d_u_ke6fe27c6__nm_init) }

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_2: Tstd_Option_44cd6790;
let mut t_3: Tstd_Option_44cd6790;
let mut t_5: u64;
let mut t_6: u64;
let mut r_104: Tstd_Tuple2_5c75fa23;
t_0 = a0.f_1.f_6.clone();
t_1 = k_strata_kernel_definitions_all_steps_a0492d2e(t_0);
t_2 = k_strata_kernel_operations_Run_reverse_2c634c88_u_kfee6ed3e();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.operations.Run.reverse");
let mut t_4: Tstrata_types_TenantOperationStep;
let mut r_54: Tstd_Option_44cd6790;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_44cd6790::C0 => {
let mut r_52: Tstd_Option_44cd6790;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_18: Arc<String>;
let mut v_19: Tstrata_types_TenantOperationPostingOwner;
let mut v_20: Tstrata_types_LedgerUnit;
let mut v_21: Tstd_Option_28e54c83;
let mut t_25: u8;
let mut r_27: Tstd_Option_44cd6790;
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
t_25 = k_std_eq_str_3d2bf7a2_u(v_18, a2.clone());
if (t_25) != 0 {
let mut t_26: Tstd_Tuple3_16466d56;
t_26 = Tstd_Tuple3_16466d56 { f_0: v_19, f_1: v_20, f_2: v_21 };
r_27 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C1(t_26)) };
} else {
r_27 = k_strata_kernel_operations_Run_reverse_2c634c88_u_kfee6ed3e();
}
r_52 = r_27;
}
_ => {
r_52 = k_strata_kernel_operations_Run_reverse_2c634c88_u_kfee6ed3e();
}
}
}
r_54 = r_52;
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
r_54 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_54;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_44cd6790::C0 => {
let mut t_55: Tstrata_types_ErrorKind;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Tstrata_types_DomainError;
let mut t_72: Tstrata_types_Result_bf6b37d9;
t_55 = k_strata_kernel_operations_Run_reverse_2c634c88_u_kfaed4e35();
t_56 = k_strata_kernel_operations_Run_reverse_2c634c88_u_k9e340530();
t_57 = a0.f_2.f_0.clone();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_operations_Run_reverse_2c634c88_u_k1e737d85();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_cat(t_60, &*{a1.clone()});
t_62 = k_strata_kernel_operations_Run_reverse_2c634c88_u_k51dfac89();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = k_strata_kernel_operations_Run_reverse_2c634c88_u_ke55e0443();
t_65 = __nm_cat(t_64, &*{a1});
t_66 = k_strata_kernel_operations_Run_reverse_2c634c88_u_k899cdbb7();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = __nm_cat(t_67, &*{a2});
t_69 = k_strata_kernel_operations_Run_reverse_2c634c88_u_kd742b9a5();
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_55, t_63, t_70);
t_72 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_71)) };
r_104 = Tstd_Tuple2_5c75fa23 { f_0: t_72, f_1: a0 };
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
let mut v_73: Tstd_Tuple3_16466d56;
let mut t_74: Tstrata_types_Result_3847f1f4;
let mut r_103: Tstd_Tuple2_5c75fa23;
v_73 = __f0;
t_74 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), v_73.f_0);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
let mut v_75: Tstrata_types_LedgerOwner;
let mut t_76: Tstrata_types_Result_3b9ac4ba;
let mut r_100: Tstd_Tuple2_5c75fa23;
v_75 = __f0;
t_76 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), v_73.f_2);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
let mut v_77: Tstd_Option_19a690c6;
let mut t_78: Tstrata_types_Result_e830d00b;
let mut r_97: Tstd_Tuple2_5c75fa23;
v_77 = __f0;
t_78 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1, a3);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_79: Arc<String>;
let mut t_80: Tstrata_types_State;
let mut t_81: Big;
let mut t_82: i64;
let mut t_83: Tstrata_types_LedgerAmount;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Option_dc91a3d8;
let mut t_86: Tstrata_types_LedgerPostingRequest;
let mut t_87: Arc<String>;
let mut t_88: Tstrata_types_Result_e2eba7b7;
let mut r_94: Tstd_Tuple2_5c75fa23;
v_79 = __f0;
t_80 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_81 = Big::S(0i64);
if (((__nm_blt(t_81.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_81.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.reverse", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_82 = ((__nm_btos(t_81)) as i64);
t_83 = Tstrata_types_LedgerAmount { f_0: t_82 };
t_84 = k_strata_kernel_operations_reversal_key_f4f91027_u(a0.f_2.clone(), v_79.clone(), a2.clone());
t_85 = k_strata_kernel_operations_Run_reverse_2c634c88_u_kde844d9f();
t_86 = Tstrata_types_LedgerPostingRequest { f_0: v_75, f_1: v_73.f_1, f_2: t_83, f_3: t_84, f_4: a4, f_5: t_85, f_6: v_77 };
t_87 = k_strata_kernel_operations_reference_key_c7658476_u(a0.f_2.clone(), v_79, a2);
t_88 = k_strata_kernel_ledger_reverse_after_464f7c88_u(t_80, a0.f_10.clone(), t_86, t_87, a0.f_0.clone());
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
let mut v_89: Tstrata_kernel_ledger_Posted;
let mut t_90: Tstrata_types_Result_bf6b37d9;
let mut t_91: Tstrata_kernel_operations_Run;
v_89 = __f0;
t_90 = k_strata_kernel_operations_Run_reverse_2c634c88_u_k4b3d9f9e();
t_91 = k_strata_kernel_operations_Run_absorb_e6ffd4ab_u(a0, v_89);
r_94 = Tstd_Tuple2_5c75fa23 { f_0: t_90, f_1: t_91 };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
let mut v_92: Tstrata_types_DomainError;
let mut t_93: Tstrata_types_Result_bf6b37d9;
v_92 = __f0;
t_93 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_92)) };
r_94 = Tstd_Tuple2_5c75fa23 { f_0: t_93, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_94;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_95: Tstrata_types_DomainError;
let mut t_96: Tstrata_types_Result_bf6b37d9;
v_95 = __f0;
t_96 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_95)) };
r_97 = Tstd_Tuple2_5c75fa23 { f_0: t_96, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_97;
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
let mut v_98: Tstrata_types_DomainError;
let mut t_99: Tstrata_types_Result_bf6b37d9;
v_98 = __f0;
t_99 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_98)) };
r_100 = Tstd_Tuple2_5c75fa23 { f_0: t_99, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_100;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
let mut v_101: Tstrata_types_DomainError;
let mut t_102: Tstrata_types_Result_bf6b37d9;
v_101 = __f0;
t_102 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_101)) };
r_103 = Tstd_Tuple2_5c75fa23 { f_0: t_102, f_1: a0 };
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
return r_104;
}

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k1e737d85__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k1e737d85() -> Arc<String> { __nm_konst(10093321298494779583u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_k1e737d85", k_strata_kernel_operations_Run_reverse_2c634c88_u_k1e737d85__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k4b3d9f9e__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k4b3d9f9e() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(1527692716286564235u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_k4b3d9f9e", k_strata_kernel_operations_Run_reverse_2c634c88_u_k4b3d9f9e__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k51dfac89__nm_init() -> Arc<String> {
return Arc::new(String::from(".posting"));
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k51dfac89() -> Arc<String> { __nm_konst(5342062139990789455u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_k51dfac89", k_strata_kernel_operations_Run_reverse_2c634c88_u_k51dfac89__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k899cdbb7__nm_init() -> Arc<String> {
return Arc::new(String::from(" reverses "));
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k899cdbb7() -> Arc<String> { __nm_konst(5046870891883569320u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_k899cdbb7", k_strata_kernel_operations_Run_reverse_2c634c88_u_k899cdbb7__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k9e340530__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_k9e340530() -> Arc<String> { __nm_konst(16709916120045522834u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_k9e340530", k_strata_kernel_operations_Run_reverse_2c634c88_u_k9e340530__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kd742b9a5__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no posting step of the operation"));
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kd742b9a5() -> Arc<String> { __nm_konst(15250871906677711397u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_kd742b9a5", k_strata_kernel_operations_Run_reverse_2c634c88_u_kd742b9a5__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kde844d9f__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kde844d9f() -> Tstd_Option_dc91a3d8 { __nm_konst(16859980892368416030u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_kde844d9f", k_strata_kernel_operations_Run_reverse_2c634c88_u_kde844d9f__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_ke55e0443__nm_init() -> Arc<String> {
return Arc::new(String::from("step "));
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_ke55e0443() -> Arc<String> { __nm_konst(6677578364064185713u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_ke55e0443", k_strata_kernel_operations_Run_reverse_2c634c88_u_ke55e0443__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kfaed4e35__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kfaed4e35() -> Tstrata_types_ErrorKind { __nm_konst(9571706383278920932u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_kfaed4e35", k_strata_kernel_operations_Run_reverse_2c634c88_u_kfaed4e35__nm_init) }

fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kfee6ed3e__nm_init() -> Tstd_Option_44cd6790 {
return Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}

pub fn k_strata_kernel_operations_Run_reverse_2c634c88_u_kfee6ed3e() -> Tstd_Option_44cd6790 { __nm_konst(6921859236710732731u64, "k_strata_kernel_operations_Run_reverse_2c634c88_u_kfee6ed3e", k_strata_kernel_operations_Run_reverse_2c634c88_u_kfee6ed3e__nm_init) }

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_2: Tstd_Option_3580dc77;
let mut t_3: Tstd_Option_3580dc77;
let mut t_5: u64;
let mut t_6: u64;
let mut r_117: Tstd_Tuple2_5c75fa23;
t_0 = a0.f_1.f_6.clone();
t_1 = k_strata_kernel_definitions_all_steps_a0492d2e(t_0);
t_2 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
let mut t_4: Tstrata_types_TenantOperationStep;
let mut r_53: Tstd_Option_3580dc77;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
let mut r_51: Tstd_Option_3580dc77;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_29: Arc<String>;
let mut v_30: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut t_33: u8;
let mut r_34: Tstd_Option_3580dc77;
v_29 = __f0;
v_30 = __f1;
t_33 = k_std_eq_str_3d2bf7a2_u(v_29, a2.clone());
if (t_33) != 0 {
r_34 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C1(v_30)) };
} else {
r_34 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
r_51 = r_34;
}
_ => {
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
}
}
r_53 = r_51;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
r_53 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_53;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3580dc77::C0 => {
let mut t_54: Tstrata_types_ErrorKind;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstrata_types_DomainError;
let mut t_71: Tstrata_types_Result_bf6b37d9;
t_54 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ka30b7db4();
t_55 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k4ee51912();
t_56 = a0.f_2.f_0.clone();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k01e1167a();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = __nm_cat(t_59, &*{a1.clone()});
t_61 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k11733405();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k14d3b517();
t_64 = __nm_cat(t_63, &*{a1});
t_65 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k3bc96e5e();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = __nm_cat(t_66, &*{a2});
t_68 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kd414b741();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_54, t_62, t_69);
t_71 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_70)) };
r_117 = Tstd_Tuple2_5c75fa23 { f_0: t_71, f_1: a0 };
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
let mut v_72: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut t_73: Tstrata_types_Result_e830d00b;
let mut r_116: Tstd_Tuple2_5c75fa23;
v_72 = __f0;
t_73 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), a3);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_74: Arc<String>;
let mut t_75: Tstrata_types_Result_32aef005;
let mut t_76: Tstrata_types_Result_32aef005;
let mut t_78: u64;
let mut t_79: u64;
let mut r_113: Tstd_Tuple2_5c75fa23;
v_74 = __f0;
t_75 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k8f1f6bcf();
t_76 = t_75;
t_78 = 0u64;
t_79 = (v_72.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
let mut t_77: Tstrata_types_TenantOperationLeg;
let mut r_96: Tstrata_types_Result_32aef005;
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = v_72[__nm_ix(t_78)].clone();
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_32aef005::C0(__f0) => {
let mut v_81: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut t_82: Tstrata_types_Result_3847f1f4;
let mut r_94: Tstrata_types_Result_32aef005;
v_81 = __f0;
t_82 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_77.f_0);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
let mut v_83: Tstrata_types_LedgerOwner;
let mut t_84: Tstrata_types_Result_3b9ac4ba;
let mut r_92: Tstrata_types_Result_32aef005;
v_83 = __f0;
t_84 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_77.f_2);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
let mut v_85: Tstd_Option_19a690c6;
let mut t_86: Big;
let mut t_87: i64;
let mut t_88: Tstrata_types_LedgerAmount;
let mut t_89: Tstrata_types_LedgerLeg;
let mut t_90: Arc<Vec<Tstrata_types_LedgerLeg>>;
v_85 = __f0;
t_86 = Big::S(0i64);
if (((__nm_blt(t_86.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_86.clone())))) != 0 {
__nm_fail("strata.kernel.operations.Run.reverse_transaction", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_87 = ((__nm_btos(t_86)) as i64);
t_88 = Tstrata_types_LedgerAmount { f_0: t_87 };
t_89 = Tstrata_types_LedgerLeg { f_0: v_83, f_1: t_77.f_1, f_2: t_88, f_3: v_85 };
t_90 = { let mut __t = v_81; let __v = t_89; __nm_push("strata.kernel.operations.Run.reverse_transaction", &mut __t, __v); __t };
r_92 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C0(t_90)) };
}
__nm_Tstrata_types_Result_3b9ac4ba::C1(__f0) => {
let mut v_91: Tstrata_types_DomainError;
v_91 = __f0;
r_92 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_3847f1f4::C1(__f0) => {
let mut v_93: Tstrata_types_DomainError;
v_93 = __f0;
r_94 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_32aef005::C1(__f0) => {
let mut v_95: Tstrata_types_DomainError;
v_95 = __f0;
r_96 = Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
t_76 = r_96;
t_78 = (t_78).wrapping_add(1u64);
}
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_32aef005::C0(__f0) => {
let mut v_97: Arc<Vec<Tstrata_types_LedgerLeg>>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Tstd_Option_1e1b3699;
let mut x_101: Tstrata_types_LedgerTransaction;
let mut t_102: Tstrata_types_State;
let mut t_103: Arc<String>;
let mut t_104: Tstrata_types_Result_cbcfbeac;
let mut r_110: Tstd_Tuple2_5c75fa23;
v_97 = __f0;
t_98 = a0.f_2.f_0.clone();
t_99 = k_strata_kernel_operations_reference_key_c7658476_u(a0.f_2.clone(), v_74.clone(), a2.clone());
t_100 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k2bf5bb2b();
x_101 = Tstrata_types_LedgerTransaction { f_0: t_98, f_1: t_99, f_2: a4.clone(), f_3: t_100, f_4: v_97 };
t_102 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_103 = k_strata_kernel_operations_reversal_key_f4f91027_u(a0.f_2.clone(), v_74, a2);
t_104 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u(t_102, a0.f_10.clone(), x_101, t_103, a4, a0.f_0.clone());
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
let mut v_105: Tstrata_kernel_ledger_Decided;
let mut t_106: Tstrata_types_Result_bf6b37d9;
let mut t_107: Tstrata_kernel_operations_Run;
v_105 = __f0;
t_106 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ke8e8967d();
t_107 = k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(a0, v_105);
r_110 = Tstd_Tuple2_5c75fa23 { f_0: t_106, f_1: t_107 };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
let mut v_108: Tstrata_types_DomainError;
let mut t_109: Tstrata_types_Result_bf6b37d9;
v_108 = __f0;
t_109 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_108)) };
r_110 = Tstd_Tuple2_5c75fa23 { f_0: t_109, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_110;
}
__nm_Tstrata_types_Result_32aef005::C1(__f0) => {
let mut v_111: Tstrata_types_DomainError;
let mut t_112: Tstrata_types_Result_bf6b37d9;
v_111 = __f0;
t_112 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_111)) };
r_113 = Tstd_Tuple2_5c75fa23 { f_0: t_112, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_113;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_114: Tstrata_types_DomainError;
let mut t_115: Tstrata_types_Result_bf6b37d9;
v_114 = __f0;
t_115 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_114)) };
r_116 = Tstd_Tuple2_5c75fa23 { f_0: t_115, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
return r_117;
}

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k01e1167a__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k01e1167a() -> Arc<String> { __nm_konst(2057625150188585970u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k01e1167a", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k01e1167a__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k11733405__nm_init() -> Arc<String> {
return Arc::new(String::from(".transaction"));
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k11733405() -> Arc<String> { __nm_konst(45374723137057806u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k11733405", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k11733405__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k14d3b517__nm_init() -> Arc<String> {
return Arc::new(String::from("step "));
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k14d3b517() -> Arc<String> { __nm_konst(12099458963388765305u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k14d3b517", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k14d3b517__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k2bf5bb2b__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k2bf5bb2b() -> Tstd_Option_1e1b3699 { __nm_konst(7442450367935293898u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k2bf5bb2b", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k2bf5bb2b__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k3bc96e5e__nm_init() -> Arc<String> {
return Arc::new(String::from(" reverses "));
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k3bc96e5e() -> Arc<String> { __nm_konst(15502616863275949739u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k3bc96e5e", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k3bc96e5e__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k4ee51912__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k4ee51912() -> Arc<String> { __nm_konst(4487389948866940520u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k4ee51912", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k4ee51912__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k8f1f6bcf__nm_init() -> Tstrata_types_Result_32aef005 {
let mut t_0: Arc<Vec<Tstrata_types_LedgerLeg>>;
t_0 = Arc::new(Vec::<Tstrata_types_LedgerLeg>::new());
return Tstrata_types_Result_32aef005 { v: Arc::new(__nm_Tstrata_types_Result_32aef005::C0(t_0)) };
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k8f1f6bcf() -> Tstrata_types_Result_32aef005 { __nm_konst(2188139133021682406u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k8f1f6bcf", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k8f1f6bcf__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ka30b7db4__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ka30b7db4() -> Tstrata_types_ErrorKind { __nm_konst(8179645432849316326u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ka30b7db4", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ka30b7db4__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kd414b741__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no post-ledger-transaction step of the operation"));
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kd414b741() -> Arc<String> { __nm_konst(4357710122157268285u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kd414b741", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kd414b741__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ke8e8967d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ke8e8967d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(3178807581523924696u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ke8e8967d", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ke8e8967d__nm_init) }

fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2__nm_init() -> Tstd_Option_3580dc77 {
return Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2() -> Tstd_Option_3580dc77 { __nm_konst(14013873836765880029u64, "k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2", k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2__nm_init) }

pub fn k_strata_kernel_operations_Run_step_4a55c8be_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_TenantOperationStep) -> Tstd_Tuple2_5c75fa23 {
let mut r_41: Tstd_Tuple2_5c75fa23;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_0: Arc<String>;
let mut v_1: Tstrata_types_ObjectTypeId;
let mut v_2: Tstd_Map_43abfc77;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_41 = k_strata_kernel_operations_Run_create_f82b0a67_u(a0, v_0, v_1, v_2);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_3: Arc<String>;
let mut v_4: Tstrata_types_ObjectTypeId;
let mut v_5: Tstrata_types_Expr;
let mut v_6: Tstd_Map_43abfc77;
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
v_6 = __f3;
r_41 = k_strata_kernel_operations_Run_update_52cb69fd_u(a0, v_3, v_4, v_5, v_6);
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
let mut v_7: Arc<String>;
let mut v_8: Tstrata_types_ObjectTypeId;
let mut v_9: Tstrata_types_Expr;
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_41 = k_strata_kernel_operations_Run_delete_3da58a39_u(a0, v_7, v_8, v_9);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_10: Arc<String>;
let mut v_11: Tstrata_types_TenantOperationPostingOwner;
let mut v_12: Tstrata_types_LedgerUnit;
let mut v_13: Tstd_Option_28e54c83;
let mut v_14: Tstrata_types_Expr;
let mut v_15: Arc<String>;
let mut v_16: Tstd_Option_28e54c83;
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
v_16 = __f6;
r_41 = k_strata_kernel_operations_Run_post_4eba9b3e_u(a0, v_10, v_11, v_12, v_13, v_14, v_15, v_16);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_17: Arc<String>;
let mut v_18: Arc<String>;
let mut v_19: Tstrata_types_Expr;
let mut v_20: Arc<String>;
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
r_41 = k_strata_kernel_operations_Run_reverse_2c634c88_u(a0, v_17, v_18, v_19, v_20);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_21: Arc<String>;
let mut v_22: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut v_23: Arc<String>;
let mut v_24: Tstd_Option_28e54c83;
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
r_41 = k_strata_kernel_operations_Run_post_transa_471e04c4_u(a0, v_21, v_22, v_23, v_24);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_25: Arc<String>;
let mut v_26: Arc<String>;
let mut v_27: Tstrata_types_Expr;
let mut v_28: Arc<String>;
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
r_41 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(a0, v_25, v_26, v_27, v_28);
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
let mut v_29: Arc<String>;
let mut v_30: Tstrata_types_ObjectTypeId;
let mut v_31: Tstrata_types_Expr;
let mut v_32: Arc<String>;
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
r_41 = k_strata_kernel_operations_Run_find_493ed76d_u(a0, v_29, v_30, v_31, v_32);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
let mut v_33: Arc<String>;
let mut v_34: Tstrata_types_BranchTest;
let mut v_35: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_41 = k_strata_kernel_operations_Run_branch_92dcbb42_u(a0, v_33, v_34, v_35, v_36);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
let mut v_37: Arc<String>;
let mut v_38: Tstrata_types_SettingId;
let mut v_39: Tstrata_types_OperationSettingLevel;
let mut v_40: Tstrata_types_Expr;
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
r_41 = k_strata_kernel_operations_Run_write_setti_8792b78b_u(a0, v_37, v_38, v_39, v_40);
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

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

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_OperationSettingLevel, mut a4: Tstrata_types_Expr) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_Result_bfc7cff4;
let mut r_27: Tstd_Tuple2_5c75fa23;
t_0 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0();
t_1 = __nm_cat(a1, &*{t_0});
t_2 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_1, a4);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
let mut v_3: Tstrata_types_Value;
let mut r_4: Tstrata_types_SettingLevel;
let mut x_5: Tstrata_types_SettingLevel;
let mut x_6: u64;
let mut t_7: Tstd_Option_55a4d743;
let mut t_8: Tstd_Option_c822ccc5;
let mut t_9: Tstrata_types_Result_f661cfd8;
let mut r_24: Tstd_Tuple2_5c75fa23;
v_3 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_4 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_4 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b();
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
x_6 = k_strata_kernel_settings_held_revision_7c92cec4_u(a0.f_8.clone(), a2.clone(), x_5.clone(), a0.f_3.clone());
t_7 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b();
t_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_3)) };
t_9 = k_strata_kernel_settings_write_setting_0e5ebbcf_u(a0.f_8.clone(), a0.f_0.clone(), a2, x_5, t_7, t_8, x_6);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f661cfd8::C0(__f0) => {
let mut v_10: Tstrata_kernel_settings_SettingDecision;
let mut t_11: Tstrata_types_TenantState;
let mut t_13: u64;
let mut t_14: u64;
let mut x_16: Tstrata_types_TenantState;
let mut t_17: Tstrata_types_Result_bf6b37d9;
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_19: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_20: Arc<Vec<Tstrata_types_Check>>;
let mut t_21: Tstrata_kernel_operations_Run;
v_10 = __f0;
t_11 = a0.f_8;
t_13 = 0u64;
t_14 = (v_10.f_0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.operations.Run.write_setting");
let mut t_12: Tstrata_types_DeltaOp;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10.f_0[__nm_ix(t_13)].clone();
t_11 = k_strata_kernel_settings_apply_op_718af6f7_u(t_11, t_12);
t_13 = (t_13).wrapping_add(1u64);
}
x_16 = t_11;
t_17 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df();
t_18 = k_std_array_concat_a6e108f0_u(a0.f_10, v_10.f_0);
t_19 = k_std_array_concat_9aadabf5_u(a0.f_11, v_10.f_1);
t_20 = k_std_array_concat_a022c4f7_u(a0.f_12, v_10.f_2);
t_21 = Tstrata_kernel_operations_Run { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: x_16, f_9: a0.f_9, f_10: t_18, f_11: t_19, f_12: t_20, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16 };
r_24 = Tstd_Tuple2_5c75fa23 { f_0: t_17, f_1: t_21 };
}
__nm_Tstrata_types_Result_f661cfd8::C1(__f0) => {
let mut v_22: Tstrata_types_DomainError;
let mut t_23: Tstrata_types_Result_bf6b37d9;
v_22 = __f0;
t_23 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_22)) };
r_24 = Tstd_Tuple2_5c75fa23 { f_0: t_23, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_24;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
let mut v_25: Tstrata_types_DomainError;
let mut t_26: Tstrata_types_Result_bf6b37d9;
v_25 = __f0;
t_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_25)) };
r_27 = Tstd_Tuple2_5c75fa23 { f_0: t_26, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0__nm_init() -> Arc<String> {
return Arc::new(String::from(".value"));
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0() -> Arc<String> { __nm_konst(12975935518422188565u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b() -> Tstrata_types_SettingLevel { __nm_konst(15189463055443326856u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k66db364b__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b__nm_init() -> Tstd_Option_55a4d743 {
return Tstd_Option_55a4d743 { v: Arc::new(__nm_Tstd_Option_55a4d743::C0) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b() -> Tstd_Option_55a4d743 { __nm_konst(1515258320341858859u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k6761bb3b__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(1234606374816016496u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df", k_strata_kernel_operations_Run_write_setti_8792b78b_u_k9d7200df__nm_init) }

fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099() -> Tstrata_types_SettingLevel { __nm_konst(8249487173558373871u64, "k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099", k_strata_kernel_operations_Run_write_setti_8792b78b_u_kfaabe099__nm_init) }

pub fn k_strata_kernel_operations_invoke_e24596bf_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Coverage, mut a2: Tstrata_types_Context, mut a3: Tstrata_types_TenantOperationId, mut a4: Tstd_Map_7ba94ddd, mut a5: Arc<String>) -> Tstrata_types_Result_738e0f60 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Tstd_Option_113152d7;
let mut r_54: Tstrata_types_Result_738e0f60;
x_0 = a0.f_5.clone();
t_1 = k_strata_kernel_operations_operation_of_668aa93b_u(x_0, a3.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_2 = k_strata_kernel_operations_invoke_e24596bf_u_kccee727c();
t_3 = k_strata_kernel_operations_invoke_e24596bf_u_k28d2295d();
t_4 = k_strata_kernel_operations_invoke_e24596bf_u_ke146ca45();
t_5 = k_strata_kernel_operations_invoke_e24596bf_u_k69224b83();
t_6 = __nm_cat(t_5, &*{a3.f_0});
t_7 = k_strata_kernel_operations_refusal_7ee76be5_u(t_2, t_3, t_4, t_6);
r_54 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_8: Tstrata_types_TenantOperationDef;
let mut x_9: Tstrata_kernel_rules_Lookup;
let mut x_10: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut x_11: Arc<Vec<Tstrata_types_Check>>;
let mut t_12: Tstd_Tuple2_c0967632;
let mut r_53: Tstrata_types_Result_738e0f60;
v_8 = __f0;
x_9 = Tstrata_kernel_rules_Lookup { f_0: a0.clone(), f_1: a1.clone() };
x_10 = v_8.f_6.clone();
x_11 = k_strata_kernel_operations_invoke_e24596bf_u_kccee727c();
t_12 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u(a0.clone(), a2.clone(), a3.clone(), v_8.clone(), a5.clone(), x_11);
{ let __nm_s = t_12.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6e16587e::C0(__f0) => {
let mut v_13: Tstrata_kernel_operations_Invoker;
let mut t_14: Tstd_Tuple2_868c1875;
let mut r_51: Tstrata_types_Result_738e0f60;
v_13 = __f0;
t_14 = k_strata_kernel_operations_stage_inputs_bb45d167_u(a3.clone(), v_8.clone(), a4, t_12.f_1);
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a5566697::C0(__f0) => {
let mut v_15: Tstd_Map_7ba94ddd;
let mut t_16: Tstd_Tuple2_75b16f8d;
let mut r_49: Tstrata_types_Result_738e0f60;
v_15 = __f0;
t_16 = k_strata_kernel_operations_stage_subject_4dc94d13_u(x_9.clone(), a2.clone(), a3.clone(), v_8.clone(), v_15.clone(), t_14.f_1);
{ let __nm_s = t_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_17: Tstd_Option_f8e46209;
let mut t_18: Tstd_Tuple2_4e3a805f;
let mut r_47: Tstrata_types_Result_738e0f60;
v_17 = __f0;
t_18 = k_strata_kernel_operations_stage_condition_fa9352fa_u(x_9, a2.clone(), a3.clone(), v_8.clone(), v_13.f_1.clone(), v_15.clone(), v_17.clone(), t_16.f_1);
{ let __nm_s = t_18.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_20: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_21: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_22: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_23: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_24: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_25: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_26: Tstrata_kernel_operations_Run;
let mut t_27: Tstrata_types_Result_8bc0bff1;
let mut t_28: Tstrata_types_Result_8bc0bff1;
let mut t_30: u64;
let mut t_31: u64;
let mut r_45: Tstrata_types_Result_738e0f60;
t_20 = k_strata_kernel_operations_invoke_e24596bf_u_k4fb02c4a();
t_21 = k_strata_kernel_operations_invoke_e24596bf_u_k2ba2c68a();
t_22 = k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb();
t_23 = k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb();
t_24 = k_strata_kernel_operations_invoke_e24596bf_u_kfec158cb();
t_25 = k_strata_kernel_operations_invoke_e24596bf_u_k36cde2f4();
t_26 = Tstrata_kernel_operations_Run { f_0: a2, f_1: v_8, f_2: a3, f_3: v_13.f_0, f_4: a5, f_5: v_13.f_1, f_6: v_17, f_7: v_15, f_8: a0.clone(), f_9: a1, f_10: t_20, f_11: t_21, f_12: t_18.f_1, f_13: t_22, f_14: t_23, f_15: t_24, f_16: t_25 };
t_27 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(t_26)) };
t_28 = t_27;
t_30 = 0u64;
t_31 = (x_10.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.operations.invoke");
let mut t_29: Tstrata_types_TenantOperationStep;
let mut r_41: Tstrata_types_Result_8bc0bff1;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_10[__nm_ix(t_30)].clone();
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8bc0bff1::C0(__f0) => {
let mut v_33: Tstrata_kernel_operations_Run;
let mut t_34: Tstd_Tuple2_5c75fa23;
let mut r_39: Tstrata_types_Result_8bc0bff1;
v_33 = __f0;
t_34 = k_strata_kernel_operations_Run_step_4a55c8be_u(v_33, t_29.clone());
{ let __nm_s = t_34.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_39 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(t_34.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_36: Tstrata_types_DomainError;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_DomainError;
v_36 = __f0;
t_37 = k_strata_kernel_operations_step_id_655837f6(t_29);
t_38 = k_strata_kernel_operations_Run_refused_79d8c18d_u(t_34.f_1, t_37, v_36);
r_39 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_8bc0bff1::C1(__f0) => {
let mut v_40: Tstrata_types_DomainError;
v_40 = __f0;
r_41 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
t_28 = r_41;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8bc0bff1::C0(__f0) => {
let mut v_42: Tstrata_kernel_operations_Run;
let mut t_43: Tstrata_types_TransitionResult;
v_42 = __f0;
t_43 = k_strata_kernel_operations_Run_finish_8c83633b_u(v_42, a0);
r_45 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_43)) };
}
__nm_Tstrata_types_Result_8bc0bff1::C1(__f0) => {
let mut v_44: Tstrata_types_DomainError;
v_44 = __f0;
r_45 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_46: Tstrata_types_DomainError;
v_46 = __f0;
r_47 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_48: Tstrata_types_DomainError;
v_48 = __f0;
r_49 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_a5566697::C1(__f0) => {
let mut v_50: Tstrata_types_DomainError;
v_50 = __f0;
r_51 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_6e16587e::C1(__f0) => {
let mut v_52: Tstrata_types_DomainError;
v_52 = __f0;
r_53 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_52)) };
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

pub fn k_strata_kernel_operations_operation_of_668aa93b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantOperationId) -> Tstd_Option_113152d7 {
let mut r_2: Tstd_Option_113152d7;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_2 = k_strata_kernel_operations_operation_of_668aa93b_u_ke919600d();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_0: Tstd_Map_4319e4a8;
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_086d788b_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_operations_operation_of_668aa93b_u_ke919600d__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_operations_operation_of_668aa93b_u_ke919600d() -> Tstd_Option_113152d7 { __nm_konst(11776234119821118247u64, "k_strata_kernel_operations_operation_of_668aa93b_u_ke919600d", k_strata_kernel_operations_operation_of_668aa93b_u_ke919600d__nm_init) }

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

pub fn k_strata_kernel_operations_reversal_key_f4f91027_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Arc<String>, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
t_0 = k_strata_kernel_operations_reversal_key_f4f91027_u_k60a6f0f6();
t_1 = k_strata_kernel_operations_reversal_key_f4f91027_u_kdcb63c34();
t_2 = k_strata_kernel_operations_reversal_key_f4f91027_u_kdcb63c34();
t_3 = __nm_cat(t_2, &*{a2});
t_4 = __nm_cat(a1, &*{t_3});
t_5 = __nm_cat(t_1, &*{t_4});
t_6 = __nm_cat(a0.f_0, &*{t_5});
return __nm_cat(t_0, &*{t_6});
}

fn k_strata_kernel_operations_reversal_key_f4f91027_u_k60a6f0f6__nm_init() -> Arc<String> {
return Arc::new(String::from("rev:"));
}

pub fn k_strata_kernel_operations_reversal_key_f4f91027_u_k60a6f0f6() -> Arc<String> { __nm_konst(1655899271206217107u64, "k_strata_kernel_operations_reversal_key_f4f91027_u_k60a6f0f6", k_strata_kernel_operations_reversal_key_f4f91027_u_k60a6f0f6__nm_init) }

fn k_strata_kernel_operations_reversal_key_f4f91027_u_kdcb63c34__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_operations_reversal_key_f4f91027_u_kdcb63c34() -> Arc<String> { __nm_konst(8842478929662035958u64, "k_strata_kernel_operations_reversal_key_f4f91027_u_kdcb63c34", k_strata_kernel_operations_reversal_key_f4f91027_u_kdcb63c34__nm_init) }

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

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId, mut a2: Tstrata_types_SettingLevel, mut a3: Tstrata_types_PrincipalId) -> u64 {
let mut r_15: u64;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C1 => {
let mut r_5: Tstd_Option_deb35bda;
let mut r_7: u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_0: Tstrata_types_SettingValues;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_SettingLevel;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4();
t_3 = a0.f_0.f_0;
t_4 = k_strata_kernel_settings_override_key_33b5d0f9_u(a1, t_2, t_3);
r_5 = k_std_map_get_13336c4e_u(t_1, v_0.f_0, t_4);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_7 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_6: Tstrata_types_SettingOverride;
v_6 = __f0;
r_7 = v_6.f_4;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_7;
}
__nm_Tstrata_types_SettingLevel::C3 => {
let mut r_12: Tstd_Option_deb35bda;
let mut r_14: u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_12 = k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_8: Tstrata_types_SettingValues;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Tstrata_types_SettingLevel;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34();
t_11 = k_strata_kernel_settings_override_key_33b5d0f9_u(a1, t_10, a3.f_0);
r_12 = k_std_map_get_13336c4e_u(t_9, v_8.f_0, t_11);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_14 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_13: Tstrata_types_SettingOverride;
v_13 = __f0;
r_14 = v_13.f_4;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
_ => {
r_15 = 0u64;
}
}
}
return r_15;
}

fn k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34() -> Tstrata_types_SettingLevel { __nm_konst(5242955136459688450u64, "k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34", k_strata_kernel_settings_held_revision_7c92cec4_u_k265adb34__nm_init) }

fn k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4() -> Tstrata_types_SettingLevel { __nm_konst(14078433292934810821u64, "k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4", k_strata_kernel_settings_held_revision_7c92cec4_u_k8c4ee9b4__nm_init) }

fn k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5__nm_init() -> Tstd_Option_deb35bda {
return Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}

pub fn k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5() -> Tstd_Option_deb35bda { __nm_konst(6403704621975874305u64, "k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5", k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5__nm_init) }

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

pub fn k_strata_kernel_summary_DAY_MS_f8ff4cff(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_summary_Declared_key_486709be(mut a0: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_QueryId;
let mut t_1: Tstrata_types_AggregateId;
t_0 = a0.f_0.f_0;
t_1 = a0.f_1.f_0;
return k_strata_kernel_summary_key_fbce29db_u(t_0.f_0, t_1.f_0);
}

pub fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(mut a0: u8) -> Arc<String> {
return k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac();
}

fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac__nm_init() -> Arc<String> {
return Arc::new(String::from("summary-fan-out-exceeded"));
}

pub fn k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac() -> Arc<String> { __nm_konst(3321318088294122844u64, "k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac", k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b_kaf5055ac__nm_init) }

pub fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(mut a0: u8) -> Arc<String> {
return k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d();
}

fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d__nm_init() -> Arc<String> {
return Arc::new(String::from("summary-not-eligible"));
}

pub fn k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d() -> Arc<String> { __nm_konst(9550355441157166288u64, "k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d", k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc_kdda7f44d__nm_init) }

pub fn k_strata_kernel_summary_Recount_add_60caf3e1_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_kernel_summary_Recount {
let mut t_0: Tstrata_kernel_summary_Recount;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.summary.Recount.add");
let mut t_1: Tstrata_types_Record;
let mut x_5: u64;
let mut t_6: Tstrata_types_QueryDef;
let mut t_7: u8;
let mut r_16: Tstrata_kernel_summary_Recount;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
x_5 = (t_0.f_3).wrapping_add(1u64);
t_6 = t_0.f_0.f_0.clone();
t_7 = k_strata_kernel_summary_selected_935e2e75_u(t_6, t_1.clone());
if (t_7) != 0 {
let mut t_8: Tstrata_types_AggregateDef;
let mut x_9: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_10: Big;
let mut x_11: Big;
let mut t_12: Tstrata_types_AggregateDef;
let mut t_13: Big;
let mut t_14: i128;
let mut x_15: Tstd_Map_70813393;
t_8 = t_0.f_0.f_1.clone();
x_9 = k_strata_kernel_summary_group_keys_9c9ebc17_u(t_1.clone(), t_8, t_0.f_1.clone());
t_10 = __nm_bofu((((x_9.len() as u64)) as u128));
x_11 = k_std_int_max_e3d80f03_u(t_0.f_4, t_10);
t_12 = t_0.f_0.f_1.clone();
t_13 = Big::S(1i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Recount.add", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
x_15 = k_strata_kernel_summary_count_in_f7b5c95d_u(t_0.f_2, t_12, t_0.f_1.clone(), t_1, x_9, t_14);
r_16 = Tstrata_kernel_summary_Recount { f_0: t_0.f_0, f_1: t_0.f_1, f_2: x_15, f_3: x_5, f_4: x_11 };
} else {
r_16 = Tstrata_kernel_summary_Recount { f_0: t_0.f_0, f_1: t_0.f_1, f_2: t_0.f_2, f_3: x_5, f_4: t_0.f_4 };
}
t_0 = r_16;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u(mut a0: Tstrata_kernel_summary_Recount, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_SummaryState {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_4: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>;
let mut t_5: Arc<Vec<Tstd_Tuple2_2dbfe524>>;
let mut t_6: u64;
let mut t_7: u64;
let mut t_9: Tstd_Map_37b1562c;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_to_groups_9e5814fd(a0.f_2);
t_4 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_2dbfe524 { k_strata_kernel_summary_Recount_finish_1792b553_u_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>) };
t_5 = Arc::new(Vec::<Tstd_Tuple2_2dbfe524>::new());
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.summary.Recount.finish");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
{ let __v = (&*(t_4.clone()))(t_1[__nm_ix(t_6)].clone()); __nm_push("strata.kernel.summary.Recount.finish", &mut t_5, __v); }
t_6 = (t_6).wrapping_add(1u64);
}
t_9 = k_std_map_of_entries_850b5aae_u(t_0, t_5);
return Tstrata_types_SummaryState { f_0: a1, f_1: 1u8, f_2: t_9 };
}

pub fn k_strata_kernel_summary_Recount_finish_1792b553_u_l_2(mut a0: Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524 {
let mut t_3: Arc<String>;
t_3 = k_strata_kernel_summary_group_id_cddc7b72(a0.f_0.clone());
return Tstd_Tuple2_2dbfe524 { f_0: t_3, f_1: a0 };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_35bbee93 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Map_e838bb02;
let mut t_2: Tstd_Option_0802e22f;
let mut r_8: Tstd_Option_35bbee93;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_2 = k_std_map_get_fde456ee_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_8 = k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1();
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_3: Tstrata_kernel_summary_Declared;
let mut t_4: Tstd_Map_a09e0c29;
let mut t_5: Tstd_Map_70813393;
let mut t_6: Big;
let mut t_7: Tstrata_kernel_summary_Recount;
v_3 = __f0;
t_4 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, v_3.f_0.clone(), v_3.f_1.clone());
t_5 = k_std_map_empty_dce0a4cc();
t_6 = Big::S(0i64);
t_7 = Tstrata_kernel_summary_Recount { f_0: v_3, f_1: t_4, f_2: t_5, f_3: 0u64, f_4: t_6 };
r_8 = Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1__nm_init() -> Tstd_Option_35bbee93 {
return Tstd_Option_35bbee93 { v: Arc::new(__nm_Tstd_Option_35bbee93::C0) };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1() -> Tstd_Option_35bbee93 { __nm_konst(6695528457530964536u64, "k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1", k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1__nm_init) }

pub fn k_strata_kernel_summary_Recount_object_9e8c453a(mut a0: Tstrata_kernel_summary_Recount) -> Tstrata_types_ObjectTypeId {
let mut t_0: Tstrata_types_QueryDef;
t_0 = a0.f_0.f_0;
return t_0.f_1;
}

pub fn k_strata_kernel_summary_admitted_626bdf3f_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId, mut a2: Tstd_Map_a09e0c29) -> Tstd_Option_c822ccc5 {
let mut x_0: Tstrata_types_Value;
let mut t_1: u8;
let mut r_8: Tstd_Option_c822ccc5;
x_0 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, a1.clone());
t_1 = k_strata_kernel_types_Value_is_null_1f043704(x_0.clone());
if (t_1) != 0 {
r_8 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
} else {
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_265ff280;
let mut r_7: Tstd_Option_c822ccc5;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_3a4410c1_u(t_2, a2, a1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_265ff280::C0 => {
r_7 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
let mut v_4: Tstrata_types_FieldType;
let mut t_5: u8;
let mut r_6: Tstd_Option_c822ccc5;
v_4 = __f0;
t_5 = k_strata_kernel_types_FieldType_admits_1f78a871_u(v_4, x_0.clone());
if (t_5) != 0 {
r_6 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_0)) };
} else {
r_6 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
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

fn k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1() -> Tstd_Option_c822ccc5 { __nm_konst(14076517635014201496u64, "k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1", k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1__nm_init) }

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u(mut a0: Tstrata_types_TimeBucket, mut a1: i64) -> i64 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Big;
let mut r_4: Big;
let mut t_5: Big;
let mut x_6: Big;
let mut t_7: Big;
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut x_14: Big;
let mut x_15: i64;
let mut t_16: i64;
let mut x_17: i64;
let mut r_31: i64;
let mut x_32: i64;
let mut x_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut x_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Big;
let mut x_44: Big;
t_0 = Big::S(1440i64);
t_1 = __nm_bneg(t_0);
t_2 = Big::S(1440i64);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_3: i64;
v_3 = __f0;
r_4 = __nm_bofs(((v_3) as i128));
}
_ => {
__nm_trap();
}
}
}
t_5 = k_std_int_min_dc475d91_u(t_2, r_4);
x_6 = k_std_int_max_e3d80f03_u(t_1, t_5);
t_7 = Big::S(60000i64);
x_8 = __nm_bmul(x_6, t_7);
t_9 = k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c();
t_10 = Big::S(9223372036854775807i64);
t_11 = __nm_bofs(((a1) as i128));
t_12 = __nm_badd(t_11, x_8.clone());
t_13 = k_std_int_min_dc475d91_u(t_10, t_12);
x_14 = k_std_int_max_e3d80f03_u(t_9, t_13);
if (((__nm_blt(x_14.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_14.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_15 = ((__nm_btos(x_14)) as i64);
t_16 = k_strata_kernel_summary_DAY_MS_f8ff4cff(0u8);
x_17 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_15, t_16);
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TimeBucketUnit::C0 => {
r_31 = x_17;
}
__nm_Tstrata_types_TimeBucketUnit::C1 => {
let mut x_18: Big;
let mut r_22: Big;
let mut x_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Big;
x_18 = __nm_bofs(((x_17) as i128));
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_22 = Big::S(0i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_19: u32;
let mut t_20: Big;
let mut t_21: Big;
v_19 = __f0;
t_20 = __nm_bofu(((v_19) as u128));
t_21 = Big::S(6i64);
r_22 = k_std_int_min_dc475d91_u(t_20, t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = Big::S(3i64);
t_25 = __nm_badd(x_18.clone(), t_24);
t_26 = __nm_bsub(t_25, x_23);
t_27 = Big::S(7i64);
t_28 = k_std_int_rem_euclid_cb15806e_u(t_26, t_27);
t_29 = __nm_bsub(x_18, t_28);
if (((__nm_blt(t_29.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_31 = ((__nm_btos(t_29)) as i64);
}
__nm_Tstrata_types_TimeBucketUnit::C2 => {
let mut x_30: Tstd_Tuple2_ebe226a8;
x_30 = k_strata_kernel_summary_civil_from_days_7537ac48(x_17);
r_31 = k_strata_kernel_summary_days_from_civil_f9583f43_u(x_30.f_0, x_30.f_1, (1u64 as i64));
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
x_33 = __nm_bofs(((x_32) as i128));
t_34 = k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c();
t_35 = Big::S(9223372036854775807i64);
t_36 = Big::S(86400000i64);
t_37 = __nm_bmul(x_33, t_36);
t_38 = k_std_int_min_dc475d91_u(t_35, t_37);
x_39 = k_std_int_max_e3d80f03_u(t_34, t_38);
t_40 = k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c();
t_41 = Big::S(9223372036854775807i64);
t_42 = __nm_bsub(x_39, x_8);
t_43 = k_std_int_min_dc475d91_u(t_41, t_42);
x_44 = k_std_int_max_e3d80f03_u(t_40, t_43);
if (((__nm_blt(x_44.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_44.clone())))) != 0 {
__nm_fail("strata.kernel.summary.bucket_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
return ((__nm_btos(x_44)) as i64);
}

fn k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c() -> Big { __nm_konst(11730057974536793129u64, "k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c", k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c__nm_init) }

pub fn k_strata_kernel_summary_build_in_commit_be172949_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<String>, mut a3: Tstd_Map_3aa39e81) -> Tstd_Option_00c91c4d {
let mut t_0: Tstd_Option_35bbee93;
let mut r_35: Tstd_Option_00c91c4d;
t_0 = k_strata_kernel_summary_Recount_new_607fe1ea_u(a1.clone(), a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_35bbee93::C0 => {
r_35 = k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a();
}
__nm_Tstd_Option_35bbee93::C1(__f0) => {
let mut v_1: Tstrata_kernel_summary_Recount;
let mut x_2: Tstrata_types_ObjectTypeId;
let mut t_3: Tstrata_types_Result_ead41353;
let mut r_34: Tstd_Option_00c91c4d;
v_1 = __f0;
x_2 = k_strata_kernel_summary_Recount_object_9e8c453a(v_1.clone());
t_3 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, x_2.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_4: Arc<Vec<Tstrata_types_Record>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut x_15: Arc<Vec<Tstrata_types_Record>>;
let mut t_16: Arc<Vec<Tstd_Tuple2_ad008f3c>>;
let mut t_17: Arc<Vec<Tstrata_types_Record>>;
let mut t_18: Arc<Vec<Tstrata_types_Record>>;
let mut t_20: u64;
let mut t_21: u64;
let mut x_28: Arc<Vec<Tstrata_types_Record>>;
let mut t_29: Arc<Vec<Tstrata_types_Record>>;
let mut x_30: Tstrata_kernel_summary_Recount;
let mut t_31: Tstrata_types_SummaryState;
let mut t_32: Tstd_Tuple2_0451acd2;
v_4 = __f0;
t_14 = { let __c0 = a3.clone(); let __c1 = x_2.clone(); (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_summary_build_in_commit_be172949_u_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_15 = k_std_array_filter_7cea53a3_u(t_14, v_4);
t_16 = k_std_map_entries_cec10773(a3);
t_17 = k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6();
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.summary.build_in_commit");
let mut t_19: Tstd_Tuple2_ad008f3c;
let mut t_23: Tstrata_types_ObjectTypeId;
let mut t_24: u8;
let mut r_27: Arc<Vec<Tstrata_types_Record>>;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
t_23 = t_19.f_0.f_0;
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_23, x_2.clone());
if (t_24) != 0 {
let mut r_26: Arc<Vec<Tstrata_types_Record>>;
{ let __nm_s = t_19.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = t_18;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_25: Tstrata_types_Record;
v_25 = __f0;
r_26 = { let mut __t = t_18; let __v = v_25; __nm_push("strata.kernel.summary.build_in_commit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
} else {
r_27 = t_18;
}
t_18 = r_27;
t_20 = (t_20).wrapping_add(1u64);
}
x_28 = t_18;
t_29 = k_std_array_concat_4edfa6b5_u(x_15, x_28);
x_30 = k_strata_kernel_summary_Recount_add_60caf3e1_u(v_1, t_29);
t_31 = k_strata_kernel_summary_Recount_finish_1792b553_u(x_30.clone(), a1.f_0);
t_32 = Tstd_Tuple2_0451acd2 { f_0: t_31, f_1: x_30.f_4 };
r_34 = Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C1(t_32)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
r_34 = k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a();
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(12010599401249822788u64, "k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6", k_strata_kernel_summary_build_in_commit_be172949_u_k587a07d6__nm_init) }

fn k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a__nm_init() -> Tstd_Option_00c91c4d {
return Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) };
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a() -> Tstd_Option_00c91c4d { __nm_konst(8768446969304106392u64, "k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a", k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a__nm_init) }

pub fn k_strata_kernel_summary_build_in_commit_be172949_u_l_5(mut cp_10: Tstd_Map_3aa39e81, mut cp_11: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Record) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_12: Tstd_Tuple2_da862ef4;
let mut t_13: u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_Tuple2_cmp_5f72b2af(t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_9 = (&*(t_7))(t_8);
t_12 = Tstd_Tuple2_da862ef4 { f_0: cp_11, f_1: a0.f_0 };
t_13 = k_std_map_has_f1ddf89c_u(t_9, cp_10, t_12);
return ((t_13) ^ (1u8));
}

pub fn k_strata_kernel_summary_civil_from_days_7537ac48(mut a0: i64) -> Tstd_Tuple2_ebe226a8 {
let mut t_0: i64;
let mut x_1: i64;
let mut x_2: i64;
let mut t_3: i64;
let mut t_4: i64;
let mut x_5: i64;
let mut t_6: i64;
let mut t_7: i64;
let mut t_8: i64;
let mut t_9: i64;
let mut t_10: i64;
let mut t_11: i64;
let mut x_12: i64;
let mut t_13: i64;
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
let mut r_26: i64;
let mut x_27: i64;
let mut t_28: i64;
let mut t_29: i64;
let mut t_30: u8;
let mut r_31: i64;
let mut t_32: i64;
let mut x_33: i64;
t_0 = (a0).wrapping_add((719468u64 as i64));
if ((((((((a0) ^ (t_0))) & ((((719468u64 as i64)) ^ (t_0))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_1 = t_0;
x_2 = k_strata_kernel_summary_floor_div_dc1e7331_u(x_1, (146097u64 as i64));
t_3 = (x_2).wrapping_mul((146097u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_3) / (x_2))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_4 = (x_1).wrapping_sub(t_3);
if ((((((((x_1) ^ (t_3))) & (((x_1) ^ (t_4))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_5 = t_4;
if (((((1460u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((1460u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_6 = ((x_5) / ((1460u64 as i64)));
t_7 = (x_5).wrapping_sub(t_6);
if ((((((((x_5) ^ (t_6))) & (((x_5) ^ (t_7))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((36524u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((36524u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_8 = ((x_5) / ((36524u64 as i64)));
t_9 = (t_7).wrapping_add(t_8);
if ((((((((t_7) ^ (t_9))) & (((t_8) ^ (t_9))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((146096u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_5) == ((9223372036854775808u64 as i64))) as u8)) & (((((146096u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_10 = ((x_5) / ((146096u64 as i64)));
t_11 = (t_9).wrapping_sub(t_10);
if ((((((((t_9) ^ (t_10))) & (((t_9) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((365u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_12 = ((t_11) / ((365u64 as i64)));
t_13 = ((365u64 as i64)).wrapping_mul(x_12);
if (((((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_12) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if (((((365u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_13) / ((365u64 as i64)))) != (x_12)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_14 = ((x_12) / ((4u64 as i64)));
t_15 = (t_13).wrapping_add(t_14);
if ((((((((t_13) ^ (t_15))) & (((t_14) ^ (t_15))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_16 = ((x_12) / ((100u64 as i64)));
t_17 = (t_15).wrapping_sub(t_16);
if ((((((((t_15) ^ (t_16))) & (((t_15) ^ (t_17))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_18 = (x_5).wrapping_sub(t_17);
if ((((((((x_5) ^ (t_17))) & (((x_5) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_19 = t_18;
t_20 = ((5u64 as i64)).wrapping_mul(x_19);
if (((((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_19) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if (((((5u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_20) / ((5u64 as i64)))) != (x_19)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_21 = (t_20).wrapping_add((2u64 as i64));
if ((((((((t_20) ^ (t_21))) & ((((2u64 as i64)) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((153u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_21) == ((9223372036854775808u64 as i64))) as u8)) & (((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_22 = ((t_21) / ((153u64 as i64)));
t_23 = (((x_22) < ((10u64 as i64))) as u8);
if (t_23) != 0 {
let mut t_24: i64;
t_24 = (x_22).wrapping_add((3u64 as i64));
if ((((((((x_22) ^ (t_24))) & ((((3u64 as i64)) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
r_26 = t_24;
} else {
let mut t_25: i64;
t_25 = (x_22).wrapping_sub((9u64 as i64));
if ((((((((x_22) ^ ((9u64 as i64)))) & (((x_22) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
r_26 = t_25;
}
x_27 = r_26;
t_28 = (x_2).wrapping_mul((400u64 as i64));
if ((((((x_2) == ((18446744073709551615u64 as i64))) as u8)) & (((((400u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_2) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_28) / (x_2))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_29 = (x_12).wrapping_add(t_28);
if ((((((((x_12) ^ (t_29))) & (((t_28) ^ (t_29))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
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
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_33 = t_32;
return Tstd_Tuple2_ebe226a8 { f_0: x_33, f_1: x_27 };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: i128, mut a5: Big) -> Tstd_Tuple2_5c771781 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_45: Tstd_Tuple2_5c771781;
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a1.f_0.clone(), a3.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_Result_bf6b37d9;
t_2 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
r_45 = Tstd_Tuple2_5c771781 { f_0: t_2, f_1: a0 };
} else {
let mut x_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_4: Tstd_Option_e029f5cd;
let mut r_44: Tstd_Tuple2_5c771781;
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a3.clone(), a1.f_1.clone(), a2.clone());
t_4 = a1.f_2.f_1.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut t_5: Tstrata_types_Result_bf6b37d9;
let mut t_6: Tstd_Map_70813393;
t_5 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_6 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_44 = Tstd_Tuple2_5c771781 { f_0: t_5, f_1: t_6 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_7: u32;
let mut t_8: Big;
let mut t_9: i128;
let mut t_10: u8;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_43: Tstd_Tuple2_5c771781;
v_7 = __f0;
t_8 = Big::S(0i64);
if (((__nm_blt(t_8.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.summary.contribute", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_9 = ((__nm_btos(t_8)) as i128);
t_10 = (((t_9) < (a4)) as u8);
t_11 = __nm_bofu(((v_7) as u128));
t_12 = __nm_bofu((((x_3.len() as u64)) as u128));
t_13 = __nm_blt(t_11, t_12);
t_14 = __nm_bofu((((x_3.len() as u64)) as u128));
t_15 = __nm_blt(a5, t_14);
t_16 = ((t_13) & (t_15));
t_17 = ((t_10) & (t_16));
if (t_17) != 0 {
let mut t_18: Tstrata_types_ErrorKind;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: u64;
let mut t_22: Big;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Big;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Big;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_DomainError;
let mut t_40: Tstrata_types_Result_bf6b37d9;
t_18 = k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf();
t_19 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_20 = k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e();
t_21 = a3.f_0.f_0;
t_22 = __nm_bofu(((t_21) as u128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_20, &*{t_23});
t_25 = k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_bofu(((({x_3}.len() as u64)) as u128));
t_28 = __nm_bdec(t_27);
t_29 = __nm_cat(t_26, &*{t_28});
t_30 = k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_summary_Declared_key_486709be(a1);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_summary_contribute_d04267b6_u_k319e413b();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_bofu(((v_7) as u128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(t_35, &*{t_37});
t_39 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_18, t_19, t_38);
t_40 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_39)) };
r_43 = Tstd_Tuple2_5c771781 { f_0: t_40, f_1: a0 };
} else {
let mut t_41: Tstrata_types_Result_bf6b37d9;
let mut t_42: Tstd_Map_70813393;
t_41 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_42 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_43 = Tstd_Tuple2_5c771781 { f_0: t_41, f_1: t_42 };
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
return r_45;
}

fn k_strata_kernel_summary_contribute_d04267b6_u_k319e413b__nm_init() -> Arc<String> {
return Arc::new(String::from(", more than its fan-out cap of "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k319e413b() -> Arc<String> { __nm_konst(14632563812126011526u64, "k_strata_kernel_summary_contribute_d04267b6_u_k319e413b", k_strata_kernel_summary_contribute_d04267b6_u_k319e413b__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf() -> Tstrata_types_ErrorKind { __nm_konst(11431179507459793742u64, "k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf", k_strata_kernel_summary_contribute_d04267b6_u_k5204cbdf__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0__nm_init() -> Arc<String> {
return Arc::new(String::from(" counts toward "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0() -> Arc<String> { __nm_konst(14171447011653846089u64, "k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0", k_strata_kernel_summary_contribute_d04267b6_u_k5d03f9b0__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3__nm_init() -> Arc<String> {
return Arc::new(String::from(" groups of summary "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3() -> Arc<String> { __nm_konst(12165030086020196353u64, "k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3", k_strata_kernel_summary_contribute_d04267b6_u_k8323d3f3__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(6146112222984316056u64, "k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d", k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d__nm_init) }

fn k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e__nm_init() -> Arc<String> {
return Arc::new(String::from("record "));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e() -> Arc<String> { __nm_konst(7650768918793057512u64, "k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e", k_strata_kernel_summary_contribute_d04267b6_u_kbba39a7e__nm_init) }

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>, mut a5: i128) -> Tstd_Map_70813393 {
let mut x_0: Tstd_Option_e67dac91;
let mut r_2: Tstd_Option_c822ccc5;
let mut x_3: Tstd_Option_c822ccc5;
let mut x_4: Tstrata_types_AggregateKind;
let mut t_5: Tstd_Map_70813393;
let mut t_7: u64;
let mut t_8: u64;
x_0 = a1.f_2;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_2 = k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_1: Tstrata_types_FieldId;
v_1 = __f0;
r_2 = k_strata_kernel_summary_admitted_626bdf3f_u(a3, v_1, a2);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
x_4 = a1.f_1;
t_5 = a0;
t_7 = 0u64;
t_8 = (a4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.count_in");
let mut t_6: Arc<Vec<Tstrata_types_Value>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_f4e30456;
let mut r_21: Tstrata_kernel_summary_Acc;
let mut x_22: Tstrata_kernel_summary_Acc;
let mut t_23: i128;
let mut x_24: i128;
let mut r_27: i128;
let mut x_28: i128;
let mut r_51: i128;
let mut x_52: i128;
let mut r_83: Tstd_Map_787012b6;
let mut x_84: Tstd_Map_787012b6;
let mut x_85: Tstrata_kernel_summary_Acc;
let mut t_86: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_87: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_11 = k_std_cmp_array_d35884dd(t_10);
t_12 = k_std_map_get_22c543c1_u(t_11, t_5.clone(), t_6.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f4e30456::C0 => {
let mut t_13: Big;
let mut t_14: i128;
let mut t_15: Big;
let mut t_16: i128;
let mut t_17: Big;
let mut t_18: i128;
let mut t_19: Tstd_Map_787012b6;
t_13 = Big::S(0i64);
if (((__nm_blt(t_13.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_14 = ((__nm_btos(t_13)) as i128);
t_15 = Big::S(0i64);
if (((__nm_blt(t_15.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_15.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_16 = ((__nm_btos(t_15)) as i128);
t_17 = Big::S(0i64);
if (((__nm_blt(t_17.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_18 = ((__nm_btos(t_17)) as i128);
t_19 = k_std_map_empty_7a2b7f79();
r_21 = Tstrata_kernel_summary_Acc { f_0: t_14, f_1: t_16, f_2: t_18, f_3: t_19 };
}
__nm_Tstd_Option_f4e30456::C1(__f0) => {
let mut v_20: Tstrata_kernel_summary_Acc;
v_20 = __f0;
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = (x_22.f_0.clone()).wrapping_add(a5);
if ((((((((x_22.f_0.clone()) ^ (t_23))) & (((a5) ^ (t_23))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_24 = t_23;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_27 = x_22.f_1.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut t_26: i128;
t_26 = (x_22.f_1.clone()).wrapping_add(a5);
if ((((((((x_22.f_1.clone()) ^ (t_26))) & (((a5) ^ (t_26))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_27 = t_26;
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_51 = x_22.f_2.clone();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_29: Tstrata_types_Value;
v_29 = __f0.clone();
r_51 = k_strata_kernel_summary_count_in_f7b5c95d_u_o0(x_4.clone(), v_29, a5, x_22.clone());
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_83 = x_22.f_3;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_53: Tstrata_types_Value;
v_53 = __f0.clone();
r_83 = k_strata_kernel_summary_count_in_f7b5c95d_u_o1(x_4.clone(), x_22, v_53, a5);
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
x_85 = Tstrata_kernel_summary_Acc { f_0: x_24, f_1: x_28, f_2: x_52, f_3: x_84 };
t_86 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_87 = k_std_cmp_array_d35884dd(t_86);
t_5 = k_std_map_insert_0cc4fda7_u(t_87, t_5, t_6, x_85);
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

fn k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee() -> Tstd_Option_c822ccc5 { __nm_konst(1043459583269723149u64, "k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee", k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee__nm_init) }

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_o0(mut x_4: Tstrata_types_AggregateKind, mut v_29: Tstrata_types_Value, mut a5: i128, mut x_22: Tstrata_kernel_summary_Acc) -> i128 {
let mut r_50: i128;
let mut r_51: i128;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C1 => {
let mut r_39: i128;
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_31: i64;
let mut t_32: i128;
let mut t_33: i128;
let mut t_34: i128;
v_31 = __f0;
t_32 = ((v_31) as i128);
t_33 = (a5).wrapping_mul(t_32);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_32) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_33) / (a5))) != (t_32)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
} else {
}
}
t_34 = (x_22.f_2.clone()).wrapping_add(t_33);
if ((((((((x_22.f_2) ^ (t_34))) & (((t_33) ^ (t_34))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_39 = t_34;
}
_ => {
r_39 = x_22.f_2;
}
}
}
r_50 = r_39;
}
__nm_Tstrata_types_AggregateKind::C2 => {
let mut r_49: i128;
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_41: i64;
let mut t_42: i128;
let mut t_43: i128;
let mut t_44: i128;
v_41 = __f0;
t_42 = ((v_41) as i128);
t_43 = (a5).wrapping_mul(t_42);
if ((((((a5) == ((340282366920938463463374607431768211455u128 as i128))) as u8)) & ((((t_42) == ((170141183460469231731687303715884105728u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
if ((((a5) != ((0u128 as i128))) as u8)) != 0 {
if ((((((t_43) / (a5))) != (t_42)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
} else {
}
}
t_44 = (x_22.f_2.clone()).wrapping_add(t_43);
if ((((((((x_22.f_2) ^ (t_44))) & (((t_43) ^ (t_44))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
r_49 = t_44;
}
_ => {
r_49 = x_22.f_2;
}
}
}
r_50 = r_49;
}
_ => {
r_50 = x_22.f_2;
}
}
}
r_51 = r_50;
return r_51;
}

pub fn k_strata_kernel_summary_count_in_f7b5c95d_u_o1(mut x_4: Tstrata_types_AggregateKind, mut x_22: Tstrata_kernel_summary_Acc, mut v_53: Tstrata_types_Value, mut a5: i128) -> Tstd_Map_787012b6 {
let mut r_82: Tstd_Map_787012b6;
let mut r_83: Tstd_Map_787012b6;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C3 => {
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_55: Tstd_Option_187c1f22;
let mut r_58: i128;
let mut x_59: i128;
let mut t_60: i128;
let mut x_61: i128;
let mut t_62: Big;
let mut t_63: i128;
let mut t_64: u8;
let mut r_67: Tstd_Map_787012b6;
t_54 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_55 = k_std_map_get_ad644dec_u(t_54, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
let mut t_56: Big;
t_56 = Big::S(0i64);
if (((__nm_blt(t_56.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_58 = ((__nm_btos(t_56)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
let mut v_57: i128;
v_57 = __f0;
r_58 = v_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = (x_59).wrapping_add(a5);
if ((((((((x_59) ^ (t_60))) & (((a5) ^ (t_60))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_61 = t_60;
t_62 = Big::S(0i64);
if (((__nm_blt(t_62.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_62.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_63 = ((__nm_btos(t_62)) as i128);
t_64 = (((x_61) == (t_63)) as u8);
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_65 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_remove_a2a9cecd_u(t_65, x_22.f_3, v_53);
} else {
let mut t_66: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_66 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_insert_a1f5ebd0_u(t_66, x_22.f_3, v_53, x_61);
}
r_82 = r_67;
}
__nm_Tstrata_types_AggregateKind::C4 => {
let mut t_68: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut t_69: Tstd_Option_187c1f22;
let mut r_72: i128;
let mut x_73: i128;
let mut t_74: i128;
let mut x_75: i128;
let mut t_76: Big;
let mut t_77: i128;
let mut t_78: u8;
let mut r_81: Tstd_Map_787012b6;
t_68 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_69 = k_std_map_get_ad644dec_u(t_68, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
let mut t_70: Big;
t_70 = Big::S(0i64);
if (((__nm_blt(t_70.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_70.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_72 = ((__nm_btos(t_70)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
let mut v_71: i128;
v_71 = __f0;
r_72 = v_71;
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = (x_73).wrapping_add(a5);
if ((((((((x_73) ^ (t_74))) & (((a5) ^ (t_74))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_75 = t_74;
t_76 = Big::S(0i64);
if (((__nm_blt(t_76.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_76.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_77 = ((__nm_btos(t_76)) as i128);
t_78 = (((x_75) == (t_77)) as u8);
if (t_78) != 0 {
let mut t_79: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_79 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_remove_a2a9cecd_u(t_79, x_22.f_3, v_53);
} else {
let mut t_80: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
t_80 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_insert_a1f5ebd0_u(t_80, x_22.f_3, v_53, x_75);
}
r_82 = r_81;
}
_ => {
r_82 = x_22.f_3;
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_summary_days_from_civil_f9583f43_u(mut a0: i64, mut a1: i64, mut a2: i64) -> i64 {
let mut t_0: u8;
let mut r_2: i64;
let mut x_3: i64;
let mut x_4: i64;
let mut t_5: i64;
let mut t_6: i64;
let mut x_7: i64;
let mut t_8: i64;
let mut x_9: i64;
let mut t_10: i64;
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
let mut t_21: i64;
let mut x_22: i64;
let mut t_23: i64;
let mut t_24: i64;
let mut t_25: i64;
t_0 = (((a1) <= ((2u64 as i64))) as u8);
if (t_0) != 0 {
let mut t_1: i64;
t_1 = (a0).wrapping_sub((1u64 as i64));
if ((((((((a0) ^ ((1u64 as i64)))) & (((a0) ^ (t_1))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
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
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_5) / (x_4))) != ((400u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_6 = (x_3).wrapping_sub(t_5);
if ((((((((x_3) ^ (t_5))) & (((x_3) ^ (t_6))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_7 = t_6;
t_8 = (a1).wrapping_add((9u64 as i64));
if ((((((((a1) ^ (t_8))) & ((((9u64 as i64)) ^ (t_8))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((12u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((12u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_9 = ((t_8) % ((12u64 as i64)));
t_10 = ((153u64 as i64)).wrapping_mul(x_9);
if (((((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)) & ((((x_9) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if (((((153u64 as i64)) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_10) / ((153u64 as i64)))) != (x_9)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_11 = (t_10).wrapping_add((2u64 as i64));
if ((((((((t_10) ^ (t_11))) & ((((2u64 as i64)) ^ (t_11))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((5u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_11) == ((9223372036854775808u64 as i64))) as u8)) & (((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_12 = ((t_11) / ((5u64 as i64)));
t_13 = (t_12).wrapping_add(a2);
if ((((((((t_12) ^ (t_13))) & (((a2) ^ (t_13))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_14 = (t_13).wrapping_sub((1u64 as i64));
if ((((((((t_13) ^ ((1u64 as i64)))) & (((t_13) ^ (t_14))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_15 = t_14;
t_16 = (x_7).wrapping_mul((365u64 as i64));
if ((((((x_7) == ((18446744073709551615u64 as i64))) as u8)) & (((((365u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_7) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_16) / (x_7))) != ((365u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_17 = ((x_7) / ((4u64 as i64)));
t_18 = (t_16).wrapping_add(t_17);
if ((((((((t_16) ^ (t_18))) & (((t_17) ^ (t_18))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_7) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_19 = ((x_7) / ((100u64 as i64)));
t_20 = (t_18).wrapping_sub(t_19);
if ((((((((t_18) ^ (t_19))) & (((t_18) ^ (t_20))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_21 = (t_20).wrapping_add(x_15);
if ((((((((t_20) ^ (t_21))) & (((x_15) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
x_22 = t_21;
t_23 = (x_4).wrapping_mul((146097u64 as i64));
if ((((((x_4) == ((18446744073709551615u64 as i64))) as u8)) & (((((146097u64 as i64)) == ((9223372036854775808u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
if ((((x_4) != ((0u64 as i64))) as u8)) != 0 {
if ((((((t_23) / (x_4))) != ((146097u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
} else {
}
}
t_24 = (t_23).wrapping_add(x_22);
if ((((((((t_23) ^ (t_24))) & (((x_22) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_25 = (t_24).wrapping_sub((719468u64 as i64));
if ((((((((t_24) ^ ((719468u64 as i64)))) & (((t_24) ^ (t_25))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.days_from_civil", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
return t_25;
}

pub fn k_strata_kernel_summary_declared_36903441(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_e838bb02 {
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>>;
let mut t_1: Tstd_Map_e838bb02;
let mut t_2: Tstd_Map_e838bb02;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_0d6dd72b(a0.f_8);
t_1 = k_std_map_empty_5253eb1d();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.summary.declared");
let mut t_3: Tstd_Tuple2_81d8a9a3;
let mut t_7: Tstd_Option_b7a94a80;
let mut r_21: Tstd_Map_e838bb02;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_1.f_6.clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_21 = t_2;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
let mut v_8: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_9: Tstd_Map_e838bb02;
let mut t_11: u64;
let mut t_12: u64;
v_8 = __f0;
t_9 = t_2;
t_11 = 0u64;
t_12 = (v_8.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.summary.declared");
let mut t_10: Tstrata_types_AggregateDef;
let mut r_20: Tstd_Map_e838bb02;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_8[__nm_ix(t_11)].clone();
{ let __nm_s = t_10.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_20 = t_9;
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_14: Tstrata_types_SummaryDecl;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Tstrata_kernel_summary_Declared;
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = t_3.f_0.f_0.clone();
t_17 = t_10.f_0.f_0.clone();
t_18 = k_strata_kernel_summary_key_fbce29db_u(t_16, t_17);
t_19 = Tstrata_kernel_summary_Declared { f_0: t_3.f_1.clone(), f_1: t_10, f_2: v_14 };
r_20 = k_std_map_insert_72ef31d5_u(t_15, t_9, t_18, t_19);
}
_ => {
__nm_trap();
}
}
}
t_9 = r_20;
t_11 = (t_11).wrapping_add(1u64);
}
r_21 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_21;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u(mut a0: Arc<String>, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange;
let mut t_1: Tstrata_types_SummaryDelta;
t_0 = k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1();
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init() -> Tstrata_types_SummaryChange {
return Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C2) };
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1() -> Tstrata_types_SummaryChange { __nm_konst(8457680777546065777u64, "k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1", k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init) }

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstd_Option_c840c1c2;
let mut r_238: Tstrata_types_Result_6525f067;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a1.f_0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_ObjectTypeId;
let mut t_5: Arc<String>;
t_3 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e();
t_4 = a1.f_0.f_1;
t_5 = __nm_cat(t_3, &*{t_4.f_0});
r_238 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_6: Tstrata_types_ObjectTypeDef;
v_6 = __f0;
r_238 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o0(v_6, a1, a0);
}
_ => {
__nm_trap();
}
}
}
return r_238;
}

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::new(String::from("the audience names no role")))) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454() -> Tstrata_types_Result_6525f067 { __nm_konst(6124305979303595206u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454", k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3__nm_init() -> Arc<String> {
return Arc::new(String::from("the filter of query "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3() -> Arc<String> { __nm_konst(13090348066582984396u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3", k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a read rule, so readers of the class may see different records"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275() -> Arc<String> { __nm_konst(15689176708394577390u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275", k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(2685743263970586778u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf", k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e() -> Arc<String> { __nm_konst(11555141618790113393u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e", k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0__nm_init() -> Arc<String> {
return Arc::new(String::from(" of role "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0() -> Arc<String> { __nm_konst(13573871533972939510u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0", k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94__nm_init() -> Arc<String> {
return Arc::new(String::from(" is personal, and a summary keeps its group keys and its minimum or maximum as plain values that cannot be sealed to one subject"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94() -> Arc<String> { __nm_konst(7183346802819938223u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94", k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a() -> Tstrata_types_AggregateKind { __nm_konst(17553939510292134042u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a", k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7() -> Arc<String> { __nm_konst(1612364978694149570u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7", k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849() -> Tstrata_types_AggregateKind { __nm_konst(1941663749398396378u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849", k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842() -> Tstrata_types_Expr { __nm_konst(16479404265083913297u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842", k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06__nm_init() -> Arc<String> {
return Arc::new(String::from(" may not read every record of "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06() -> Arc<String> { __nm_konst(1564926269473373280u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06", k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9() -> Arc<String> { __nm_konst(3876560024286008978u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9", k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5__nm_init() -> Arc<String> {
return Arc::new(String::from("role "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5() -> Arc<String> { __nm_konst(6933792105459069169u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5", k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01() -> Tstrata_types_AggregateKind { __nm_konst(18120942812581229680u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01", k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3() -> Arc<Vec<Arc<String>>> { __nm_konst(13075883016051858572u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3", k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8() -> Tstrata_types_Result_6525f067 { __nm_konst(3332152495816683893u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8", k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128__nm_init() -> Arc<String> {
return Arc::new(String::from(" takes parameters"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128() -> Arc<String> { __nm_konst(5706638940847526477u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128", k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001__nm_init() -> Arc<String> {
return Arc::new(String::from("field "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001() -> Arc<String> { __nm_konst(2305382862375470762u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001", k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2__nm_init() -> Tstrata_types_ObjectAction {
return Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2() -> Tstrata_types_ObjectAction { __nm_konst(8530304294416358319u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2", k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(Arc::new(String::from("a top list is not maintained")))) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96() -> Tstrata_types_Result_6525f067 { __nm_konst(3579159301458497680u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96", k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a condition"));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74() -> Arc<String> { __nm_konst(7705313847280525491u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74", k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38() -> Tstrata_types_Action { __nm_konst(4755438100064096028u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38", k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6__nm_init() -> Arc<String> {
return Arc::new(String::from("read policy "));
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6() -> Arc<String> { __nm_konst(9748541459922148188u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6", k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6__nm_init) }

fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(1u8)) };
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371() -> Tstrata_types_Result_f41683d1 { __nm_konst(9450308066987863953u64, "k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371", k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371__nm_init) }

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_39(mut a0: Tstrata_types_FieldId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_l_67(mut a0: Tstrata_types_FieldId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o0(mut v_6: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_kernel_summary_Declared, mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
let mut x_7: Tstd_Map_32c06dab;
let mut t_8: Tstrata_types_AggregateKind;
let mut t_9: Tstrata_types_AggregateKind;
let mut t_10: u8;
let mut r_237: Tstrata_types_Result_6525f067;
let mut r_238: Tstrata_types_Result_6525f067;
x_7 = v_6.f_2;
t_8 = a1.f_1.f_1.clone();
t_9 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01();
t_10 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_8, t_9);
if (t_10) != 0 {
r_237 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96();
} else {
r_237 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o1(a1, x_7, a0);
}
r_238 = r_237;
return r_238;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o1(mut a1: Tstrata_kernel_summary_Declared, mut x_7: Tstd_Map_32c06dab, mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
let mut t_11: Tstd_Set_284063f7;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut t_15: u8;
let mut r_236: Tstrata_types_Result_6525f067;
let mut r_237: Tstrata_types_Result_6525f067;
t_11 = a1.f_0.f_3.clone();
t_12 = k_std_set_size_09cafd70(t_11);
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_QueryId;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_16 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9();
t_17 = a1.f_0.f_0;
t_18 = __nm_cat(t_16, &*{t_17.f_0});
t_19 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128();
t_20 = __nm_cat(t_18, &*{t_19});
r_236 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_20)) };
} else {
r_236 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o2(a1, x_7, a0);
}
r_237 = r_236;
return r_237;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o2(mut a1: Tstrata_kernel_summary_Declared, mut x_7: Tstd_Map_32c06dab, mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
let mut t_21: Tstd_Option_28e54c83;
let mut r_85: Tstrata_types_Result_8ab5c1dc;
let mut r_235: Tstrata_types_Result_6525f067;
let mut r_236: Tstrata_types_Result_6525f067;
t_21 = a1.f_0.f_2.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_85 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o3(a1.clone());
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_48: Tstrata_types_Expr;
v_48 = __f0;
r_85 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o4(v_48, a1.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_86: Tstd_Set_284063f7;
v_86 = __f0;
r_235 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o5(v_86, x_7, a1, a0);
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_234: Arc<String>;
v_234 = __f0;
r_235 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_234)) };
}
_ => {
__nm_trap();
}
}
}
r_236 = r_235;
return r_236;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o3(mut a1: Tstrata_kernel_summary_Declared) -> Tstrata_types_Result_8ab5c1dc {
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Tstd_Option_e67dac91;
let mut r_26: Arc<Vec<Arc<String>>>;
let mut t_27: Tstd_Option_e67dac91;
let mut r_30: Arc<Vec<Arc<String>>>;
let mut t_31: Arc<Vec<Arc<String>>>;
let mut t_32: Tstd_Option_e67dac91;
let mut r_35: Arc<Vec<Arc<String>>>;
let mut t_36: Arc<Vec<Arc<String>>>;
let mut t_37: Tstd_Option_a1c65d1b;
let mut r_45: Arc<Vec<Arc<String>>>;
let mut t_46: Arc<Vec<Arc<String>>>;
let mut t_47: Tstd_Set_284063f7;
let mut r_85: Tstrata_types_Result_8ab5c1dc;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = a1.f_1.f_2.clone();
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_26 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_24: Tstrata_types_FieldId;
let mut t_25: Arc<Vec<Arc<String>>>;
v_24 = __f0;
t_25 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_26 = { let mut __t = t_25; let __v = v_24.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_27 = a1.f_1.f_3.clone();
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_30 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_28: Tstrata_types_FieldId;
let mut t_29: Arc<Vec<Arc<String>>>;
v_28 = __f0;
t_29 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_30 = { let mut __t = t_29; let __v = v_28.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_31 = k_std_array_concat_2da9cacc_u(r_26, r_30);
t_32 = a1.f_1.f_4;
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_35 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_33: Tstrata_types_FieldId;
let mut t_34: Arc<Vec<Arc<String>>>;
v_33 = __f0;
t_34 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_35 = { let mut __t = t_34; let __v = v_33.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_36 = k_std_array_concat_2da9cacc_u(t_31, r_35);
t_37 = a1.f_0.f_7;
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_45 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_38: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_41: Arc<Vec<Arc<String>>>;
let mut t_42: u64;
let mut t_43: u64;
v_38 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_39(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_41 = Arc::new(Vec::<Arc<String>>::new());
t_42 = 0u64;
t_43 = (v_38.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
{ let __v = (&*(t_40.clone()))(v_38[__nm_ix(t_42)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_41, __v); }
t_42 = (t_42).wrapping_add(1u64);
}
r_45 = t_41;
}
_ => {
__nm_trap();
}
}
}
t_46 = k_std_array_concat_2da9cacc_u(t_36, r_45);
t_47 = k_std_set_of_array_7ceb5b19_u(t_22, t_46);
r_85 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_47)) };
return r_85;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o4(mut v_48: Tstrata_types_Expr, mut a1: Tstrata_kernel_summary_Declared) -> Tstrata_types_Result_8ab5c1dc {
let mut t_49: Tstd_Option_ac72a09a;
let mut r_84: Tstrata_types_Result_8ab5c1dc;
let mut r_85: Tstrata_types_Result_8ab5c1dc;
t_49 = k_strata_kernel_summary_non_local_28e81b01(v_48.clone());
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Tstd_Option_e67dac91;
let mut r_54: Arc<Vec<Arc<String>>>;
let mut t_55: Tstd_Option_e67dac91;
let mut r_58: Arc<Vec<Arc<String>>>;
let mut t_59: Arc<Vec<Arc<String>>>;
let mut t_60: Tstd_Option_e67dac91;
let mut r_63: Arc<Vec<Arc<String>>>;
let mut t_64: Arc<Vec<Arc<String>>>;
let mut t_65: Tstd_Option_a1c65d1b;
let mut r_73: Arc<Vec<Arc<String>>>;
let mut t_74: Arc<Vec<Arc<String>>>;
let mut t_75: Tstd_Set_284063f7;
let mut t_76: Tstd_Set_284063f7;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = a1.f_1.f_2.clone();
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_54 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_52: Tstrata_types_FieldId;
let mut t_53: Arc<Vec<Arc<String>>>;
v_52 = __f0;
t_53 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_54 = { let mut __t = t_53; let __v = v_52.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_55 = a1.f_1.f_3.clone();
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_58 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_56: Tstrata_types_FieldId;
let mut t_57: Arc<Vec<Arc<String>>>;
v_56 = __f0;
t_57 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_58 = { let mut __t = t_57; let __v = v_56.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_59 = k_std_array_concat_2da9cacc_u(r_54, r_58);
t_60 = a1.f_1.f_4;
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_63 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_61: Tstrata_types_FieldId;
let mut t_62: Arc<Vec<Arc<String>>>;
v_61 = __f0;
t_62 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
r_63 = { let mut __t = t_62; let __v = v_61.f_0; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_64 = k_std_array_concat_2da9cacc_u(t_59, r_63);
t_65 = a1.f_0.f_7;
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_73 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_66: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_68: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_69: Arc<Vec<Arc<String>>>;
let mut t_70: u64;
let mut t_71: u64;
v_66 = __f0;
t_68 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_summary_eligibility_aee1c6dd_u_l_67(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_69 = Arc::new(Vec::<Arc<String>>::new());
t_70 = 0u64;
t_71 = (v_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
{ let __v = (&*(t_68.clone()))(v_66[__nm_ix(t_70)].clone()); __nm_push("strata.kernel.summary.eligibility", &mut t_69, __v); }
t_70 = (t_70).wrapping_add(1u64);
}
r_73 = t_69;
}
_ => {
__nm_trap();
}
}
}
t_74 = k_std_array_concat_2da9cacc_u(t_64, r_73);
t_75 = k_std_set_of_array_7ceb5b19_u(t_50, t_74);
t_76 = k_strata_kernel_summary_fields_read_70f95827_u(v_48, t_75);
r_84 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C0(t_76)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_QueryId;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
v_77 = __f0;
t_78 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3();
t_79 = a1.f_0.f_0;
t_80 = __nm_cat(t_78, &*{t_79.f_0});
t_81 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k65fba1d7();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = __nm_cat(t_82, &*{v_77});
r_84 = Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
return r_85;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o5(mut v_86: Tstd_Set_284063f7, mut x_7: Tstd_Map_32c06dab, mut a1: Tstrata_kernel_summary_Declared, mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
let mut t_87: Arc<Vec<Arc<String>>>;
let mut t_88: Tstrata_types_Result_6525f067;
let mut t_89: Tstrata_types_Result_6525f067;
let mut t_91: u64;
let mut t_92: u64;
let mut x_115: Tstrata_types_Result_6525f067;
let mut r_233: Tstrata_types_Result_6525f067;
let mut r_235: Tstrata_types_Result_6525f067;
t_87 = k_std_set_elements_d9bfcab4(v_86);
t_88 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_89 = t_88;
t_91 = 0u64;
t_92 = (t_87.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.summary.eligibility");
let mut t_90: Arc<String>;
let mut r_114: Tstrata_types_Result_6525f067;
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = t_87[__nm_ix(t_91)].clone();
{ let __nm_s = t_89.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_114 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o6(t_90, x_7.clone());
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_114 = t_89;
}
_ => {
__nm_trap();
}
}
}
t_89 = r_114;
t_91 = (t_91).wrapping_add(1u64);
}
x_115 = t_89;
{ let __nm_s = x_115.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_233 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o7(a1, x_7, a0);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_233 = x_115;
}
_ => {
__nm_trap();
}
}
}
r_235 = r_233;
return r_235;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o6(mut t_90: Arc<String>, mut x_7: Tstd_Map_32c06dab) -> Tstrata_types_Result_6525f067 {
let mut t_95: Tstrata_types_Result_b389dc1d;
let mut r_112: Tstrata_types_Result_6525f067;
let mut r_114: Tstrata_types_Result_6525f067;
t_95 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_90.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_96: Tstrata_types_FieldId;
let mut t_97: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_98: Tstd_Option_0e9265c3;
let mut r_110: Tstrata_types_Result_6525f067;
v_96 = __f0;
t_97 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_98 = k_std_map_get_57f6cd71_u(t_97, x_7, v_96);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_110 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_99: Tstrata_types_FieldDef;
let mut r_109: Tstrata_types_Result_6525f067;
v_99 = __f0;
{ let __nm_s = v_99.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_109 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_100: Tstrata_types_Expr;
let mut t_101: Tstrata_types_Expr;
let mut t_102: u8;
let mut t_103: u8;
let mut r_108: Tstrata_types_Result_6525f067;
v_100 = __f0;
t_101 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842();
t_102 = k_strata_types_Expr_eq_d8adcf0d_u(v_100, t_101);
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
t_104 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001();
t_105 = __nm_cat(t_104, &*{t_90});
t_106 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k1ff6a275();
t_107 = __nm_cat(t_105, &*{t_106});
r_108 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_107)) };
} else {
r_108 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
r_109 = r_108;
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
r_112 = r_110;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_112 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
return r_114;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o7(mut a1: Tstrata_kernel_summary_Declared, mut x_7: Tstd_Map_32c06dab, mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
let mut t_117: Tstd_Option_e67dac91;
let mut r_120: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_121: Tstd_Option_e67dac91;
let mut r_124: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_125: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_126: Tstrata_types_AggregateKind;
let mut t_127: Tstrata_types_AggregateKind;
let mut t_128: u8;
let mut t_129: Tstrata_types_AggregateKind;
let mut t_130: Tstrata_types_AggregateKind;
let mut t_131: u8;
let mut t_132: u8;
let mut r_137: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_138: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_139: Tstrata_types_Result_6525f067;
let mut t_140: Tstrata_types_Result_6525f067;
let mut t_142: u64;
let mut t_143: u64;
let mut x_158: Tstrata_types_Result_6525f067;
let mut r_231: Tstrata_types_Result_6525f067;
let mut r_233: Tstrata_types_Result_6525f067;
t_117 = a1.f_1.f_3.clone();
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_120 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_118: Tstrata_types_FieldId;
let mut t_119: Arc<Vec<Tstrata_types_FieldId>>;
v_118 = __f0;
t_119 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
r_120 = { let mut __t = t_119; let __v = v_118; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_121 = a1.f_1.f_4.clone();
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_124 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_122: Tstrata_types_FieldId;
let mut t_123: Arc<Vec<Tstrata_types_FieldId>>;
v_122 = __f0;
t_123 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
r_124 = { let mut __t = t_123; let __v = v_122; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_125 = k_std_array_concat_02eb6597_u(r_120, r_124);
t_126 = a1.f_1.f_1.clone();
t_127 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k6b85b849();
t_128 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_126, t_127);
t_129 = a1.f_1.f_1.clone();
t_130 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k5f3b425a();
t_131 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_129, t_130);
t_132 = ((t_128) | (t_131));
if (t_132) != 0 {
let mut t_133: Tstd_Option_e67dac91;
let mut r_136: Arc<Vec<Tstrata_types_FieldId>>;
t_133 = a1.f_1.f_2.clone();
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_136 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_134: Tstrata_types_FieldId;
let mut t_135: Arc<Vec<Tstrata_types_FieldId>>;
v_134 = __f0;
t_135 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
r_136 = { let mut __t = t_135; let __v = v_134; __nm_push("strata.kernel.summary.eligibility", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
} else {
r_137 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
t_138 = k_std_array_concat_02eb6597_u(t_125, r_137);
t_139 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_140 = t_139;
t_142 = 0u64;
t_143 = (t_138.len() as u64);
'l_L_144: loop {
__nm_tick("strata.kernel.summary.eligibility");
let mut t_141: Tstrata_types_FieldId;
let mut r_157: Tstrata_types_Result_6525f067;
if ((((t_142) >= (t_143)) as u8)) != 0 {
break 'l_L_144;
} else {
}
t_141 = t_138[__nm_ix(t_142)].clone();
{ let __nm_s = t_140.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_157 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o8(x_7.clone(), t_141);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_157 = t_140;
}
_ => {
__nm_trap();
}
}
}
t_140 = r_157;
t_142 = (t_142).wrapping_add(1u64);
}
x_158 = t_140;
{ let __nm_s = x_158.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_231 = k_strata_kernel_summary_eligibility_aee1c6dd_u_o9(a1, a0);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_231 = x_158;
}
_ => {
__nm_trap();
}
}
}
r_233 = r_231;
return r_233;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o8(mut x_7: Tstd_Map_32c06dab, mut t_141: Tstrata_types_FieldId) -> Tstrata_types_Result_6525f067 {
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_147: Tstd_Option_0e9265c3;
let mut r_155: Tstrata_types_Result_6525f067;
let mut r_157: Tstrata_types_Result_6525f067;
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_147 = k_std_map_get_57f6cd71_u(t_146, x_7, t_141.clone());
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_155 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_148: Tstrata_types_FieldDef;
let mut r_154: Tstrata_types_Result_6525f067;
v_148 = __f0;
{ let __nm_s = v_148.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_154 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
t_150 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kd24ea001();
t_151 = __nm_cat(t_150, &*{t_141.f_0});
t_152 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k58a7bc94();
t_153 = __nm_cat(t_151, &*{t_152});
r_154 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_153)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
}
_ => {
__nm_trap();
}
}
}
r_157 = r_155;
return r_157;
}

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u_o9(mut a1: Tstrata_kernel_summary_Declared, mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
let mut t_160: Tstd_Set_a4e5261e;
let mut t_161: Big;
let mut t_162: Big;
let mut t_163: u8;
let mut r_229: Tstrata_types_Result_6525f067;
let mut r_231: Tstrata_types_Result_6525f067;
t_160 = a1.f_2.f_0.clone();
t_161 = k_std_set_size_906a4d9b(t_160);
t_162 = Big::S(0i64);
t_163 = __nm_beq(t_161, t_162);
if (t_163) != 0 {
r_229 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454();
} else {
let mut t_164: Tstd_Set_a4e5261e;
let mut t_165: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_166: Tstrata_types_Result_6525f067;
let mut t_167: Tstrata_types_Result_6525f067;
let mut t_169: u64;
let mut t_170: u64;
t_164 = a1.f_2.f_0;
t_165 = k_std_set_elements_7ed4fff1(t_164);
t_166 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_167 = t_166;
t_169 = 0u64;
t_170 = (t_165.len() as u64);
'l_L_171: loop {
__nm_tick("strata.kernel.summary.eligibility");
let mut t_168: Tstrata_types_RoleId;
let mut r_228: Tstrata_types_Result_6525f067;
if ((((t_169) >= (t_170)) as u8)) != 0 {
break 'l_L_171;
} else {
}
t_168 = t_165[__nm_ix(t_169)].clone();
{ let __nm_s = t_167.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_173: Tstrata_types_RoleId;
let mut t_174: u8;
let mut t_175: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_176: Tstd_Set_1aa56dfa;
let mut t_177: Tstrata_types_ObjectTypeId;
let mut t_178: Tstrata_types_ObjectAction;
let mut t_179: Tstrata_types_Grant;
let mut t_180: u8;
let mut x_181: u8;
let mut t_182: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_183: Tstrata_types_Result_f41683d1;
let mut t_184: Tstrata_types_Result_f41683d1;
let mut t_186: u64;
let mut t_187: u64;
let mut r_226: Tstrata_types_Result_6525f067;
t_173 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_174 = k_strata_types_RoleId_eq_72a603d0_u(t_168.clone(), t_173);
t_175 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0.clone(), t_168.clone());
t_177 = a1.f_0.f_1.clone();
t_178 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kd882eef2();
t_179 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_177, t_178)) };
t_180 = k_std_set_has_81408bc7_u(t_175, t_176, t_179);
x_181 = ((t_174) | (t_180));
t_182 = k_std_map_values_8f64977d(a0.f_6.clone());
t_183 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(x_181)) };
t_184 = t_183;
t_186 = 0u64;
t_187 = (t_182.len() as u64);
'l_L_188: loop {
__nm_tick("strata.kernel.summary.eligibility");
let mut t_185: Tstrata_types_PolicyDef;
let mut r_215: Tstrata_types_Result_f41683d1;
if ((((t_186) >= (t_187)) as u8)) != 0 {
break 'l_L_188;
} else {
}
t_185 = t_182[__nm_ix(t_186)].clone();
{ let __nm_s = t_184.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut t_190: u8;
let mut t_191: u8;
let mut r_195: u8;
let mut t_196: u8;
let mut t_197: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_198: Tstrata_types_Action;
let mut t_199: u8;
let mut t_200: u8;
let mut t_201: u8;
let mut t_202: u8;
let mut r_213: Tstrata_types_Result_f41683d1;
t_190 = k_strata_types_RoleId_eq_72a603d0_u(t_185.f_1, t_168.clone());
t_191 = ((t_190) ^ (1u8));
{ let __nm_s = t_185.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_192: Tstrata_types_ObjectTypeId;
let mut t_193: Tstrata_types_ObjectTypeId;
v_192 = __f0;
t_193 = a1.f_0.f_1.clone();
r_195 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_192, t_193);
}
__nm_Tstrata_types_Resource::C1 => {
r_195 = 1u8;
}
_ => {
r_195 = 0u8;
}
}
}
t_196 = ((r_195) ^ (1u8));
t_197 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_198 = k_strata_kernel_summary_eligibility_aee1c6dd_u_ke4d0ff38();
t_199 = k_std_set_has_996aac9e_u(t_197, t_185.f_3, t_198);
t_200 = ((t_199) ^ (1u8));
t_201 = ((t_196) | (t_200));
t_202 = ((t_191) | (t_201));
if (t_202) != 0 {
r_213 = t_184;
} else {
let mut r_212: Tstrata_types_Result_f41683d1;
{ let __nm_s = t_185.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_212 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
t_204 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kebede9b6();
t_205 = t_185.f_0.f_0;
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k573fd4f0();
t_208 = __nm_cat(t_206, &*{t_207});
t_209 = __nm_cat(t_208, &*{t_168.f_0.clone()});
t_210 = k_strata_kernel_summary_eligibility_aee1c6dd_u_ke2bd7c74();
t_211 = __nm_cat(t_209, &*{t_210});
r_212 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_211)) };
}
_ => {
__nm_trap();
}
}
}
r_213 = r_212;
}
r_215 = r_213;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
r_215 = t_184;
}
_ => {
__nm_trap();
}
}
}
t_184 = r_215;
t_186 = (t_186).wrapping_add(1u64);
}
{ let __nm_s = t_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_216: u8;
let mut t_217: u8;
let mut r_224: Tstrata_types_Result_6525f067;
v_216 = __f0;
t_217 = ((v_216) ^ (1u8));
if (t_217) != 0 {
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Tstrata_types_ObjectTypeId;
let mut t_223: Arc<String>;
t_218 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k86f15ee5();
t_219 = __nm_cat(t_218, &*{t_168.f_0});
t_220 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k78875b06();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = a1.f_0.f_1.clone();
t_223 = __nm_cat(t_221, &*{t_222.f_0});
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_223)) };
} else {
r_224 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
r_226 = r_224;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_225: Arc<String>;
v_225 = __f0;
r_226 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_225)) };
}
_ => {
__nm_trap();
}
}
}
r_228 = r_226;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_228 = t_167;
}
_ => {
__nm_trap();
}
}
}
t_167 = r_228;
t_169 = (t_169).wrapping_add(1u64);
}
r_229 = t_167;
}
r_231 = r_229;
return r_231;
}

pub fn k_strata_kernel_summary_fan_out_of_39fb5deb_u(mut a0: Tstrata_kernel_summary_Declared, mut a1: Tstd_Map_a09e0c29, mut a2: Tstrata_types_Record) -> Big {
let mut t_0: u8;
let mut r_2: Big;
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a0.f_0, a2.clone());
if (t_0) != 0 {
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
t_1 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a2, a0.f_1, a1);
r_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
} else {
r_2 = Big::S(0i64);
}
return r_2;
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut t_49: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>;
t_49 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_summary_fields_read_70f95827_u_l_0(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
return k_strata_kernel_aggregates_walk_312ba010_u(a0, t_49, a1);
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_0(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_summary_fields_read_70f95827_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_summary_fields_read_70f95827_u_l_1(mut cp_3: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut r_48: Tstd_Set_284063f7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_5 = __f1;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_6, cp_3, v_5);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_8: Arc<String>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_8 = __f1;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_10, cp_3, v_8);
}
_ => {
r_48 = cp_3;
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_AggregateId;
let mut t_1: Tstrata_types_AggregateKind;
let mut t_2: Tstd_Option_e67dac91;
let mut t_3: Tstd_Option_e67dac91;
let mut t_4: Tstd_Option_e67dac91;
let mut t_5: Tstd_Option_e029f5cd;
let mut t_6: u8;
let mut t_7: u32;
let mut t_8: Tstd_Option_d2b846bf;
let mut t_9: Tstd_Option_2ff8609c;
let mut r_13: Tstd_Option_2ff8609c;
let mut x_14: Tstrata_types_AggregateDef;
let mut x_15: Tstd_Map_a09e0c29;
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>;
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_18: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>;
let mut t_19: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>;
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_21: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>;
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>;
let mut t_24: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>;
let mut t_25: Tstrata_types_ObjectTypeId;
let mut t_26: Tstd_Option_28e54c83;
let mut t_27: Arc<Vec<Tstd_Tuple2_51a06575>>;
let mut t_28: Tstd_Tuple4_c8c9642c;
let mut t_29: Tstrata_types_Json;
t_0 = a1.f_1.f_0.clone();
t_1 = a1.f_1.f_1.clone();
t_2 = a1.f_1.f_2.clone();
t_3 = a1.f_1.f_3.clone();
t_4 = a1.f_1.f_4.clone();
t_5 = a1.f_1.f_5.clone();
t_6 = a1.f_1.f_6.clone();
t_7 = a1.f_1.f_7.clone();
t_8 = a1.f_1.f_8.clone();
t_9 = a1.f_1.f_9.clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_13 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut v_10: Tstrata_types_SummaryDecl;
let mut t_11: Tstd_Set_a4e5261e;
let mut t_12: Tstrata_types_SummaryDecl;
v_10 = __f0;
t_11 = k_std_set_empty_1c7e9b02();
t_12 = Tstrata_types_SummaryDecl { f_0: t_11, f_1: v_10.f_1 };
r_13 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
x_14 = Tstrata_types_AggregateDef { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: r_13 };
x_15 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, a1.f_0.clone(), a1.f_1);
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_18 = k_strata_kernel_json_option_267e642b(t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AggregateDef_b87d28b2(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_tuple2_0a2ec1e0(t_20);
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldType_82f7fbc6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) };
t_23 = (&*(t_21))(t_22);
t_24 = k_strata_kernel_json_array_77b9ccd3(t_23);
t_25 = a1.f_0.f_1.clone();
t_26 = a1.f_0.f_2;
t_27 = k_std_map_entries_1368d713(x_15);
t_28 = Tstd_Tuple4_c8c9642c { f_0: t_25, f_1: t_26, f_2: x_14, f_3: t_27 };
t_29 = k_strata_kernel_json_tuple4_ec23b125_u(t_16, t_18, t_19, t_24, t_28);
return k_strata_kernel_canon_canonical_json_57023ca2(t_29);
}

fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc__nm_init() -> Tstd_Option_2ff8609c {
return Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) };
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc() -> Tstd_Option_2ff8609c { __nm_konst(5553376993742851336u64, "k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc", k_strata_kernel_summary_fingerprint_b7fb0d1c_u_kd83375cc__nm_init) }

pub fn k_strata_kernel_summary_floor_div_dc1e7331_u(mut a0: i64, mut a1: i64) -> i64 {
let mut t_0: u8;
let mut r_9: i64;
t_0 = (((a1) == ((0u64 as i64))) as u8);
if (t_0) != 0 {
let mut r_1: i64;
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("attempt to divide by zero"))});
r_9 = r_1;
} else {
let mut t_2: Big;
let mut t_3: Big;
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_8: i64;
t_2 = __nm_bofs(((a0) as i128));
t_3 = __nm_bofs(((a1) as i128));
x_4 = k_std_int_div_euclid_e279a2e8_u(t_2, t_3);
t_5 = Big::S(9223372036854775807i64);
t_6 = __nm_ble(x_4.clone(), t_5);
if (t_6) != 0 {
if (((__nm_blt(x_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_8 = ((__nm_btos(x_4)) as i64);
} else {
let mut r_7: i64;
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("attempt to divide with overflow"))});
r_8 = r_7;
}
r_9 = r_8;
}
return r_9;
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29) -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> {
let mut t_0: Arc<Vec<Tstd_Option_e67dac91>>;
let mut t_1: Arc<Vec<Tstd_Option_e67dac91>>;
let mut x_2: Arc<Vec<Tstd_Option_e67dac91>>;
let mut x_3: Tstd_Tuple2_4c82d59a;
let mut t_4: Tstd_Tuple2_4c82d59a;
let mut t_6: u64;
let mut t_7: u64;
t_0 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735();
t_1 = { let mut __t = t_0; let __v = a1.f_3; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_2 = { let mut __t = t_1; let __v = a1.f_4; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33();
t_4 = x_3;
t_6 = 0u64;
t_7 = (x_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.summary.group_keys");
let mut t_5: Tstd_Option_e67dac91;
let mut r_63: Tstd_Tuple2_4c82d59a;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_63 = t_4;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_9: Tstrata_types_FieldId;
let mut x_10: Tstd_Option_c822ccc5;
let mut r_46: Arc<Vec<Tstrata_types_Value>>;
let mut x_47: Arc<Vec<Tstrata_types_Value>>;
let mut t_48: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_49: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_51: u64;
let mut t_52: u64;
let mut x_60: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_61: Big;
let mut t_62: Big;
v_9 = __f0;
x_10 = k_strata_kernel_summary_admitted_626bdf3f_u(a0.clone(), v_9, a2.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_46 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_11: Tstrata_types_Value;
let mut r_45: Arc<Vec<Tstrata_types_Value>>;
v_11 = __f0;
{ let __nm_s = v_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_19: i64;
let mut r_30: Arc<Vec<Tstrata_types_Value>>;
v_19 = __f0.clone();
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
let mut t_20: Arc<Vec<Tstrata_types_Value>>;
t_20 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_30 = { let mut __t = t_20; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
let mut v_21: Tstrata_types_TimeBucket;
let mut t_22: Big;
let mut t_23: u8;
let mut r_29: Arc<Vec<Tstrata_types_Value>>;
v_21 = __f0.clone();
t_22 = Big::S(0i64);
t_23 = __nm_beq(t_4.f_0.clone(), t_22);
if (t_23) != 0 {
let mut t_24: Arc<Vec<Tstrata_types_Value>>;
let mut t_25: i64;
let mut t_26: i64;
let mut t_27: Tstrata_types_Value;
t_24 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
t_25 = k_strata_kernel_summary_keyed_time_500fbdd5(v_19);
t_26 = k_strata_kernel_summary_bucket_start_55f19d9c_u(v_21, t_25);
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_26)) };
r_29 = { let mut __t = t_24; let __v = t_27; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
} else {
let mut t_28: Arc<Vec<Tstrata_types_Value>>;
t_28 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_29 = { let mut __t = t_28; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_30;
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_33: Arc<Vec<Tstrata_types_Value>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut x_37: Arc<Vec<Tstrata_types_Value>>;
let mut t_38: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut x_39: Tstd_Set_254f2e53;
let mut x_40: Arc<Vec<Tstrata_types_Value>>;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: u8;
let mut r_44: Arc<Vec<Tstrata_types_Value>>;
v_33 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_summary_group_keys_9c9ebc17_u_l_34(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_37 = k_std_array_filter_f017a75d_u(t_36, v_33);
t_38 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_39 = k_std_set_of_array_d383da05_u(t_38, x_37);
x_40 = k_std_set_elements_3363022d(x_39);
t_41 = __nm_bofu((((x_40.len() as u64)) as u128));
t_42 = Big::S(0i64);
t_43 = __nm_beq(t_41, t_42);
if (t_43) != 0 {
r_44 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93();
} else {
r_44 = x_40;
}
r_45 = r_44;
}
_ => {
let mut t_12: Arc<Vec<Tstrata_types_Value>>;
t_12 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_12; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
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
x_47 = r_46;
t_48 = k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9();
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_4.f_1.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.summary.group_keys");
let mut t_50: Arc<Vec<Tstrata_types_Value>>;
let mut t_54: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_56: u64;
let mut t_57: u64;
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_4.f_1[__nm_ix(t_51)].clone();
t_54 = t_49;
t_56 = 0u64;
t_57 = (x_47.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.summary.group_keys");
let mut t_55: Tstrata_types_Value;
let mut t_59: Arc<Vec<Tstrata_types_Value>>;
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = x_47[__nm_ix(t_56)].clone();
t_59 = { let mut __t = t_50.clone(); let __v = t_55; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
{ let __v = t_59; __nm_push("strata.kernel.summary.group_keys", &mut t_54, __v); }
t_56 = (t_56).wrapping_add(1u64);
}
t_49 = t_54;
t_51 = (t_51).wrapping_add(1u64);
}
x_60 = t_49;
t_61 = Big::S(1i64);
t_62 = __nm_badd(t_4.f_0, t_61);
r_63 = Tstd_Tuple2_4c82d59a { f_0: t_62, f_1: x_60 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_63;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_1;
}

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33__nm_init() -> Tstd_Tuple2_4c82d59a {
let mut t_0: Big;
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
let mut t_2: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>>;
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
t_2 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
return Tstd_Tuple2_4c82d59a { f_0: t_0, f_1: t_3 };
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33() -> Tstd_Tuple2_4c82d59a { __nm_konst(13880471306580988508u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33", k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735__nm_init() -> Arc<Vec<Tstd_Option_e67dac91>> {
return Arc::new(Vec::<Tstd_Option_e67dac91>::new());
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735() -> Arc<Vec<Tstd_Option_e67dac91>> { __nm_konst(15947724554454333599u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735", k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
let mut t_0: Arc<Vec<Tstrata_types_Value>>;
let mut t_1: Tstrata_types_Value;
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(16991917098541537290u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93", k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9__nm_init() -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> {
return Arc::new(Vec::<Arc<Vec<Tstrata_types_Value>>>::new());
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9() -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> { __nm_konst(6717761163846940482u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9", k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9__nm_init) }

fn k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(14334665387027935867u64, "k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d", k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d__nm_init) }

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u_l_34(mut a0: Tstrata_types_Value) -> u8 {
let mut t_35: u8;
t_35 = k_strata_kernel_types_Value_is_null_1f043704(a0);
return ((t_35) ^ (1u8));
}

pub fn k_strata_kernel_summary_key_fbce29db_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_summary_key_fbce29db_u_k4e04c770();
t_1 = __nm_cat(a0, &*{t_0});
return __nm_cat(t_1, &*{a1});
}

fn k_strata_kernel_summary_key_fbce29db_u_k4e04c770__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_summary_key_fbce29db_u_k4e04c770() -> Arc<String> { __nm_konst(28875971646970477u64, "k_strata_kernel_summary_key_fbce29db_u_k4e04c770", k_strata_kernel_summary_key_fbce29db_u_k4e04c770__nm_init) }

pub fn k_strata_kernel_summary_keyed_time_500fbdd5(mut a0: i64) -> i64 {
return a0;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut r_317: Tstd_Tuple2_e69f42ba;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_Result_bf6b37d9;
t_0 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_317 = Tstd_Tuple2_e69f42ba { f_0: t_0, f_1: a1 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_1: Tstrata_types_TenantState;
v_1 = __f0.clone();
r_317 = k_strata_kernel_summary_maintain_32b32b98_u_o0(v_1, a0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_317;
}

fn k_strata_kernel_summary_maintain_32b32b98_u_k0207b766__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares a fan-out cap of "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k0207b766() -> Arc<String> { __nm_konst(3398607833485863486u64, "k_strata_kernel_summary_maintain_32b32b98_u_k0207b766", k_strata_kernel_summary_maintain_32b32b98_u_k0207b766__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k15b30178__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k15b30178() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(16568597105679927633u64, "k_strata_kernel_summary_maintain_32b32b98_u_k15b30178", k_strata_kernel_summary_maintain_32b32b98_u_k15b30178__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be maintained: "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b() -> Arc<String> { __nm_konst(9435938926954832278u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b", k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7__nm_init() -> Tstrata_types_SummaryChange {
return Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C1(0u8)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7() -> Tstrata_types_SummaryChange { __nm_konst(12856189822450680912u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7", k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b__nm_init() -> Tstd_Option_7beab53f {
return Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b() -> Tstd_Option_7beab53f { __nm_konst(10014464519267303637u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b", k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(1300558932820442904u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd", k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b__nm_init() -> Tstrata_types_Result_b549d27f {
let mut t_0: Tstd_Map_70813393;
t_0 = k_std_map_empty_dce0a4cc();
return Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_0)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b() -> Tstrata_types_Result_b549d27f { __nm_konst(14351356068269217241u64, "k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b", k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k37293767__nm_init() -> Arc<String> {
return Arc::new(String::from(", but a record counts toward "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k37293767() -> Arc<String> { __nm_konst(18131940878673964436u64, "k_strata_kernel_summary_maintain_32b32b98_u_k37293767", k_strata_kernel_summary_maintain_32b32b98_u_k37293767__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054__nm_init() -> Arc<String> {
return Arc::new(String::from(" of its groups"));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054() -> Arc<String> { __nm_konst(8024178163749812277u64, "k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054", k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a() -> Tstrata_types_ErrorKind { __nm_konst(6841677532672231961u64, "k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a", k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k56122e69__nm_init() -> Tstrata_types_Result_96164c01 {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
return Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_0)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k56122e69() -> Tstrata_types_Result_96164c01 { __nm_konst(593669072703952944u64, "k_strata_kernel_summary_maintain_32b32b98_u_k56122e69", k_strata_kernel_summary_maintain_32b32b98_u_k56122e69__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_0)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c() -> Tstrata_types_Result_0fb4ac60 { __nm_konst(15522461618705158714u64, "k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c", k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0() -> Tstrata_types_ErrorKind { __nm_konst(8522150685142853624u64, "k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0", k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8() -> Tstd_Option_f8e46209 { __nm_konst(17435243339276560527u64, "k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8", k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(5005435333659362168u64, "k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed", k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88__nm_init() -> Tstd_Option_00c91c4d {
return Tstd_Option_00c91c4d { v: Arc::new(__nm_Tstd_Option_00c91c4d::C0) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88() -> Tstd_Option_00c91c4d { __nm_konst(13041936120184233283u64, "k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88", k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a__nm_init() -> Arc<String> {
return Arc::new(String::from("summary "));
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a() -> Arc<String> { __nm_konst(4226934067716503706u64, "k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a", k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a__nm_init) }

pub fn k_strata_kernel_summary_maintain_32b32b98_u_l_77(mut a0: Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId {
return a0.f_0;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o0(mut v_1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_2: Tstrata_kernel_rules_Lookup;
let mut x_3: Tstrata_types_TenantSchema;
let mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_5: Tstd_Option_7beab53f;
let mut t_6: Tstd_Option_7beab53f;
let mut t_8: u64;
let mut t_9: u64;
let mut x_27: Tstd_Option_7beab53f;
let mut x_28: Tstd_Map_e838bb02;
let mut r_30: Tstrata_types_TenantSchema;
let mut x_31: Tstrata_types_TenantSchema;
let mut x_32: Tstd_Map_e838bb02;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut r_38: u8;
let mut r_316: Tstd_Tuple2_e69f42ba;
let mut r_317: Tstd_Tuple2_e69f42ba;
x_2 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: a0.f_2.clone() };
x_3 = v_1.f_5.clone();
x_4 = a1.f_0.f_5.clone();
t_5 = k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_7: Tstrata_types_DeltaOp;
let mut r_26: Tstd_Option_7beab53f;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_12: Tstrata_types_TenantSchema;
v_12 = __f0;
r_26 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_12)) };
}
_ => {
r_26 = t_6;
}
}
}
t_6 = r_26;
t_8 = (t_8).wrapping_add(1u64);
}
x_27 = t_6;
x_28 = k_strata_kernel_summary_declared_36903441(x_3.clone());
{ let __nm_s = x_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
r_30 = x_3.clone();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_29: Tstrata_types_TenantSchema;
v_29 = __f0.clone();
r_30 = v_29;
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
x_32 = k_strata_kernel_summary_declared_36903441(x_31.clone());
t_33 = k_std_map_size_69493af4(x_28.clone());
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
let mut t_36: Big;
let mut t_37: Big;
t_36 = k_std_map_size_69493af4(x_32.clone());
t_37 = Big::S(0i64);
r_38 = __nm_beq(t_36, t_37);
} else {
r_38 = 0u8;
}
if (r_38) != 0 {
let mut t_39: Tstrata_types_Result_bf6b37d9;
t_39 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_316 = Tstd_Tuple2_e69f42ba { f_0: t_39, f_1: a1 };
} else {
r_316 = k_strata_kernel_summary_maintain_32b32b98_u_o1(x_4, x_27, x_3, x_32, a0, v_1, x_2, x_31, a1, x_28);
}
r_317 = r_316;
return r_317;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o1(mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut x_27: Tstd_Option_7beab53f, mut x_3: Tstrata_types_TenantSchema, mut x_32: Tstd_Map_e838bb02, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TransitionResult, mut x_28: Tstd_Map_e838bb02) -> Tstd_Tuple2_e69f42ba {
let mut t_40: Tstd_Map_3aa39e81;
let mut t_41: Tstd_Map_3aa39e81;
let mut t_43: u64;
let mut t_44: u64;
let mut x_74: Tstd_Map_3aa39e81;
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_76: Arc<Vec<Tstd_Tuple2_da862ef4>>;
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>;
let mut t_79: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_80: u64;
let mut t_81: u64;
let mut x_83: Tstd_Set_ea0251ef;
let mut r_315: Tstd_Tuple2_e69f42ba;
let mut r_316: Tstd_Tuple2_e69f42ba;
t_40 = k_std_map_empty_8dff5603();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_4.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_42: Tstrata_types_DeltaOp;
let mut r_73: Tstd_Map_3aa39e81;
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_4[__nm_ix(t_43)].clone();
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
let mut v_50: Tstrata_types_Record;
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_53: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_55: Tstd_Tuple2_da862ef4;
let mut t_56: Tstd_Option_f8e46209;
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = k_std_Tuple2_cmp_5f72b2af(t_51);
t_53 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_54 = (&*(t_52))(t_53);
t_55 = Tstd_Tuple2_da862ef4 { f_0: v_50.f_1.clone(), f_1: v_50.f_0.clone() };
t_56 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_50)) };
r_73 = k_std_map_insert_29d0893e_u(t_54, t_41, t_55, t_56);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
let mut v_57: Tstrata_types_ObjectTypeId;
let mut v_58: Tstrata_types_RecordId;
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_60: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_61: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_62: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_63: Tstd_Tuple2_da862ef4;
let mut t_64: Tstd_Option_f8e46209;
v_57 = __f0;
v_58 = __f1;
t_59 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_60 = k_std_Tuple2_cmp_5f72b2af(t_59);
t_61 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_62 = (&*(t_60))(t_61);
t_63 = Tstd_Tuple2_da862ef4 { f_0: v_57, f_1: v_58 };
t_64 = k_strata_kernel_summary_maintain_32b32b98_u_k8c986cf8();
r_73 = k_std_map_insert_29d0893e_u(t_62, t_41, t_63, t_64);
}
_ => {
r_73 = t_41;
}
}
}
t_41 = r_73;
t_43 = (t_43).wrapping_add(1u64);
}
x_74 = t_41;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_keys_df7e4cb9(x_74.clone());
t_78 = { (Arc::new(move |_a0: Tstd_Tuple2_da862ef4| -> Tstrata_types_ObjectTypeId { k_strata_kernel_summary_maintain_32b32b98_u_l_77(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>) };
t_79 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_80 = 0u64;
t_81 = (t_76.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
{ let __v = (&*(t_78.clone()))(t_76[__nm_ix(t_80)].clone()); __nm_push("strata.kernel.summary.maintain", &mut t_79, __v); }
t_80 = (t_80).wrapping_add(1u64);
}
x_83 = k_std_set_of_array_d9fc5f50_u(t_75, t_79);
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
r_315 = k_strata_kernel_summary_maintain_32b32b98_u_o2(x_3, x_32, a0, v_1, x_2, x_31, x_74, x_4, a1);
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_184: Tstrata_types_TenantSchema;
v_184 = __f0;
r_315 = k_strata_kernel_summary_maintain_32b32b98_u_o4(v_184, x_28, x_32, x_3, x_83, a0, v_1, x_2, x_74, x_4, a1);
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
return r_316;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o2(mut x_3: Tstrata_types_TenantSchema, mut x_32: Tstd_Map_e838bb02, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_84: Tstrata_types_SchemaVersion;
let mut t_85: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_86: Tstrata_types_Result_96164c01;
let mut t_87: Tstrata_types_Result_96164c01;
let mut t_89: u64;
let mut t_90: u64;
let mut r_183: Tstd_Tuple2_e69f42ba;
let mut r_315: Tstd_Tuple2_e69f42ba;
x_84 = x_3.f_0;
t_85 = k_std_map_entries_0733fae9(x_32);
t_86 = k_strata_kernel_summary_maintain_32b32b98_u_k56122e69();
t_87 = t_86;
t_89 = 0u64;
t_90 = (t_85.len() as u64);
'l_L_91: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_88: Tstd_Tuple2_adeac801;
let mut r_175: Tstrata_types_Result_96164c01;
if ((((t_89) >= (t_90)) as u8)) != 0 {
break 'l_L_91;
} else {
}
t_88 = t_85[__nm_ix(t_89)].clone();
{ let __nm_s = t_87.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_92: Arc<Vec<Tstrata_types_DeltaOp>>;
v_92 = __f0.clone();
r_175 = k_strata_kernel_summary_maintain_32b32b98_u_o3(a0.clone(), v_1.clone(), t_88, x_2.clone(), x_31.clone(), x_74.clone(), x_84.clone(), v_92);
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
r_175 = t_87;
}
_ => {
__nm_trap();
}
}
}
t_87 = r_175;
t_89 = (t_89).wrapping_add(1u64);
}
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_176: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_177: Tstrata_types_Result_bf6b37d9;
let mut t_178: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_179: Tstrata_types_StateDelta;
let mut t_180: Tstrata_types_TransitionResult;
v_176 = __f0;
t_177 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_178 = k_std_array_concat_a6e108f0_u(x_4, v_176);
t_179 = Tstrata_types_StateDelta { f_5: t_178, ..a1.f_0 };
t_180 = Tstrata_types_TransitionResult { f_0: t_179, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_177, f_1: t_180 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
let mut v_181: Tstrata_types_DomainError;
let mut t_182: Tstrata_types_Result_bf6b37d9;
v_181 = __f0;
t_182 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_181)) };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_182, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_183;
return r_315;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o3(mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut t_88: Tstd_Tuple2_adeac801, mut x_2: Tstrata_kernel_rules_Lookup, mut x_31: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_84: Tstrata_types_SchemaVersion, mut v_92: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_93: u8;
let mut r_94: Tstd_Option_00c91c4d;
let mut x_95: Tstd_Option_00c91c4d;
let mut r_173: Tstrata_types_Result_96164c01;
let mut r_175: Tstrata_types_Result_96164c01;
t_93 = k_strata_kernel_summary_unready_e9dcae5c_u(a0, v_1, t_88.f_0.clone());
if (t_93) != 0 {
r_94 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2.clone(), x_31.clone(), t_88.f_0.clone(), x_74.clone());
} else {
r_94 = k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88();
}
x_95 = r_94;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
let mut t_96: Tstrata_types_QueryDef;
let mut t_97: Tstrata_types_AggregateDef;
let mut x_98: Tstd_Map_a09e0c29;
let mut t_99: Arc<Vec<Tstd_Tuple2_ad008f3c>>;
let mut t_100: Tstrata_types_Result_b549d27f;
let mut t_101: Tstrata_types_Result_b549d27f;
let mut t_103: u64;
let mut t_104: u64;
let mut r_169: Tstrata_types_Result_96164c01;
t_96 = t_88.f_1.f_0.clone();
t_97 = t_88.f_1.f_1.clone();
x_98 = k_strata_kernel_summary_types_of_0fb3112a_u(x_31, t_96, t_97);
t_99 = k_std_map_entries_cec10773(x_74);
t_100 = k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b();
t_101 = t_100;
t_103 = 0u64;
t_104 = (t_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_102: Tstd_Tuple2_ad008f3c;
let mut r_155: Tstrata_types_Result_b549d27f;
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = t_99[__nm_ix(t_103)].clone();
{ let __nm_s = t_101.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
let mut v_106: Tstd_Map_70813393;
let mut t_107: Tstrata_types_ObjectTypeId;
let mut t_108: Tstrata_types_QueryDef;
let mut t_109: u8;
let mut t_110: u8;
let mut r_153: Tstrata_types_Result_b549d27f;
v_106 = __f0.clone();
t_107 = t_102.f_0.f_0.clone();
t_108 = t_88.f_1.f_0.clone();
t_109 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_107, t_108.f_1);
t_110 = ((t_109) ^ (1u8));
if (t_110) != 0 {
r_153 = t_101;
} else {
let mut r_112: u8;
let mut x_113: u8;
let mut t_114: Tstrata_types_ObjectTypeId;
let mut t_115: Tstrata_types_RecordId;
let mut t_116: Tstrata_types_Result_0fb4ac60;
let mut r_120: Tstrata_types_Result_0fb4ac60;
let mut r_152: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_112 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_111: Tstrata_types_Record;
v_111 = __f0.clone();
r_112 = (((v_111.f_2) == (1u64)) as u8);
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
t_114 = t_102.f_0.f_0.clone();
t_115 = t_102.f_0.f_1;
t_116 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_2.clone(), t_114, t_115);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_117: Tstd_Option_f8e46209;
v_117 = __f0;
r_120 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_117)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_118: Tstrata_types_DomainError;
let mut r_119: Tstrata_types_Result_0fb4ac60;
v_118 = __f0;
if (x_113) != 0 {
r_119 = k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c();
} else {
r_119 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_118)) };
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_121: Tstd_Option_f8e46209;
let mut r_123: Big;
let mut x_124: Big;
let mut r_150: Tstrata_types_Result_b549d27f;
v_121 = __f0;
{ let __nm_s = v_121.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_123 = Big::S(0i64);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_122: Tstrata_types_Record;
v_122 = __f0.clone();
r_123 = k_strata_kernel_summary_fan_out_of_39fb5deb_u(t_88.f_1.clone(), x_98.clone(), v_122);
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
{ let __nm_s = v_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut r_132: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_132 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(v_106)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_125: Tstrata_types_Record;
let mut t_126: Big;
let mut t_127: i128;
let mut t_128: Tstd_Tuple2_5c771781;
let mut r_131: Tstrata_types_Result_b549d27f;
v_125 = __f0;
t_126 = Big::S(1i64);
if (((__nm_blt(t_126.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_126.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_127 = ((__nm_btos(t_126)) as i128);
t_128 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_125, t_127, x_124);
{ let __nm_s = t_128.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_128.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_130: Tstrata_types_DomainError;
v_130 = __f0;
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_130)) };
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
r_150 = r_132;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_133: Tstrata_types_Record;
let mut t_134: Big;
let mut t_135: i128;
let mut t_136: i128;
let mut t_137: Big;
let mut t_138: Tstd_Tuple2_5c771781;
let mut r_149: Tstrata_types_Result_b549d27f;
v_133 = __f0;
t_134 = Big::S(1i64);
if (((__nm_blt(t_134.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_134.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_135 = ((__nm_btos(t_134)) as i128);
t_136 = ((0u128 as i128)).wrapping_sub(t_135);
t_137 = Big::S(0i64);
t_138 = k_strata_kernel_summary_contribute_d04267b6_u(v_106, t_88.f_1.clone(), x_98.clone(), v_133, t_136, t_137);
{ let __nm_s = t_138.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut r_147: Tstrata_types_Result_b549d27f;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_147 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_138.f_1)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_140: Tstrata_types_Record;
let mut t_141: Big;
let mut t_142: i128;
let mut t_143: Tstd_Tuple2_5c771781;
let mut r_146: Tstrata_types_Result_b549d27f;
v_140 = __f0;
t_141 = Big::S(1i64);
if (((__nm_blt(t_141.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_141.clone())))) != 0 {
__nm_fail("strata.kernel.summary.maintain", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_142 = ((__nm_btos(t_141)) as i128);
t_143 = k_strata_kernel_summary_contribute_d04267b6_u(t_138.f_1, t_88.f_1.clone(), x_98.clone(), v_140, t_142, x_124);
{ let __nm_s = t_143.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_143.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_145: Tstrata_types_DomainError;
v_145 = __f0;
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_145)) };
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
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_148: Tstrata_types_DomainError;
v_148 = __f0;
r_149 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_148)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_149;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_151: Tstrata_types_DomainError;
v_151 = __f0;
r_152 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
r_155 = r_153;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
r_155 = t_101;
}
_ => {
__nm_trap();
}
}
}
t_101 = r_155;
t_103 = (t_103).wrapping_add(1u64);
}
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
let mut v_156: Tstd_Map_70813393;
let mut x_157: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_158: Big;
let mut t_159: Big;
let mut t_160: u8;
let mut t_161: u8;
let mut r_167: Tstrata_types_Result_96164c01;
v_156 = __f0;
x_157 = k_strata_kernel_summary_to_groups_9e5814fd(v_156);
t_158 = __nm_bofu((((x_157.len() as u64)) as u128));
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
let mut t_162: Arc<String>;
let mut t_163: Tstrata_types_SummaryChange;
let mut t_164: Tstrata_types_SummaryDelta;
let mut t_165: Tstrata_types_DeltaOp;
let mut t_166: Arc<Vec<Tstrata_types_DeltaOp>>;
t_162 = k_strata_kernel_summary_Declared_key_486709be(t_88.f_1);
t_163 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(x_157)) };
t_164 = Tstrata_types_SummaryDelta { f_0: t_162, f_1: x_84, f_2: t_163 };
t_165 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_164)) };
t_166 = { let mut __t = v_92; let __v = t_165; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_166)) };
} else {
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_92)) };
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
let mut v_168: Tstrata_types_DomainError;
v_168 = __f0;
r_169 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(v_168)) };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_169;
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
let mut v_170: Tstd_Tuple2_0451acd2;
let mut t_171: Tstrata_types_DeltaOp;
let mut t_172: Arc<Vec<Tstrata_types_DeltaOp>>;
v_170 = __f0;
t_171 = k_strata_kernel_summary_rebuild_op_bf4eba31_u(t_88.f_0, v_170.f_0);
t_172 = { let mut __t = v_92; let __v = t_171; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_173 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_172)) };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_173;
return r_175;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o4(mut v_184: Tstrata_types_TenantSchema, mut x_28: Tstd_Map_e838bb02, mut x_32: Tstd_Map_e838bb02, mut x_3: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_74: Tstd_Map_3aa39e81, mut x_4: Arc<Vec<Tstrata_types_DeltaOp>>, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut x_185: Tstrata_types_SchemaVersion;
let mut t_186: Arc<Vec<Arc<String>>>;
let mut t_187: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_188: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_190: u64;
let mut t_191: u64;
let mut x_198: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_199: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_200: Tstrata_types_Result_96164c01;
let mut t_201: Tstrata_types_Result_96164c01;
let mut t_203: u64;
let mut t_204: u64;
let mut r_314: Tstd_Tuple2_e69f42ba;
let mut r_315: Tstd_Tuple2_e69f42ba;
x_185 = v_184.f_0.clone();
t_186 = k_std_map_keys_de534487(x_28.clone());
t_187 = k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed();
t_188 = t_187;
t_190 = 0u64;
t_191 = (t_186.len() as u64);
'l_L_192: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_189: Arc<String>;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_194: u8;
let mut t_195: u8;
let mut r_197: Arc<Vec<Tstrata_types_DeltaOp>>;
if ((((t_190) >= (t_191)) as u8)) != 0 {
break 'l_L_192;
} else {
}
t_189 = t_186[__nm_ix(t_190)].clone();
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = k_std_map_has_0cafb61a_u(t_193, x_32.clone(), t_189.clone());
t_195 = ((t_194) ^ (1u8));
if (t_195) != 0 {
let mut t_196: Tstrata_types_DeltaOp;
t_196 = k_strata_kernel_summary_drop_op_5e834778_u(t_189, x_185.clone());
r_197 = { let mut __t = t_188; let __v = t_196; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
} else {
r_197 = t_188;
}
t_188 = r_197;
t_190 = (t_190).wrapping_add(1u64);
}
x_198 = t_188;
t_199 = k_std_map_entries_0733fae9(x_32);
t_200 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(x_198)) };
t_201 = t_200;
t_203 = 0u64;
t_204 = (t_199.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.summary.maintain");
let mut t_202: Tstd_Tuple2_adeac801;
let mut r_306: Tstrata_types_Result_96164c01;
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_199[__nm_ix(t_203)].clone();
{ let __nm_s = t_201.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>;
v_206 = __f0.clone();
r_306 = k_strata_kernel_summary_maintain_32b32b98_u_o5(t_202, x_28.clone(), x_3.clone(), v_184.clone(), x_83.clone(), a0.clone(), v_1.clone(), x_2.clone(), x_74.clone(), x_185.clone(), v_206);
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
r_306 = t_201;
}
_ => {
__nm_trap();
}
}
}
t_201 = r_306;
t_203 = (t_203).wrapping_add(1u64);
}
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
let mut v_307: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_308: Tstrata_types_Result_bf6b37d9;
let mut t_309: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_310: Tstrata_types_StateDelta;
let mut t_311: Tstrata_types_TransitionResult;
v_307 = __f0;
t_308 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_309 = k_std_array_concat_a6e108f0_u(x_4, v_307);
t_310 = Tstrata_types_StateDelta { f_5: t_309, ..a1.f_0 };
t_311 = Tstrata_types_TransitionResult { f_0: t_310, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_314 = Tstd_Tuple2_e69f42ba { f_0: t_308, f_1: t_311 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
let mut v_312: Tstrata_types_DomainError;
let mut t_313: Tstrata_types_Result_bf6b37d9;
v_312 = __f0;
t_313 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_312)) };
r_314 = Tstd_Tuple2_e69f42ba { f_0: t_313, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
return r_315;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o5(mut t_202: Tstd_Tuple2_adeac801, mut x_28: Tstd_Map_e838bb02, mut x_3: Tstrata_types_TenantSchema, mut v_184: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut x_2: Tstrata_kernel_rules_Lookup, mut x_74: Tstd_Map_3aa39e81, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_207: Tstrata_types_QueryDef;
let mut x_208: Tstrata_types_ObjectTypeId;
let mut t_209: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_210: Tstd_Option_0802e22f;
let mut r_214: u8;
let mut x_215: u8;
let mut r_220: u8;
let mut x_221: u8;
let mut t_222: Tstrata_types_Result_6525f067;
let mut r_304: Tstrata_types_Result_96164c01;
let mut r_306: Tstrata_types_Result_96164c01;
t_207 = t_202.f_1.f_0.clone();
x_208 = t_207.f_1;
t_209 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_210 = k_std_map_get_fde456ee_u(t_209, x_28, t_202.f_0.clone());
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_211: Tstrata_kernel_summary_Declared;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
v_211 = __f0.clone();
t_212 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(x_3.clone(), v_211);
t_213 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(v_184.clone(), t_202.f_1.clone());
r_214 = k_std_eq_str_3d2bf7a2_u(t_212, t_213);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_220 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_216: Tstrata_kernel_summary_Declared;
let mut t_217: Tstrata_types_SummaryDecl;
let mut t_218: u8;
let mut r_219: u8;
v_216 = __f0.clone();
t_217 = t_202.f_1.f_2.clone();
t_218 = k_strata_types_SummaryDecl_eq_3a8cb45e_u(v_216.f_2, t_217);
if (t_218) != 0 {
r_219 = x_215;
} else {
r_219 = 0u8;
}
r_220 = r_219;
}
_ => {
__nm_trap();
}
}
}
x_221 = r_220;
t_222 = k_strata_kernel_summary_eligibility_aee1c6dd_u(v_184.clone(), t_202.f_1.clone());
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_304 = k_strata_kernel_summary_maintain_32b32b98_u_o6(x_210, x_3, x_83, x_208, a0, v_1, t_202, x_215, x_2, v_184, x_74, x_185, v_206);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_287: Arc<String>;
v_287 = __f0;
r_304 = k_strata_kernel_summary_maintain_32b32b98_u_o7(x_221, t_202, v_287, x_185, v_206);
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
return r_306;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o6(mut x_210: Tstd_Option_0802e22f, mut x_3: Tstrata_types_TenantSchema, mut x_83: Tstd_Set_ea0251ef, mut x_208: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_State, mut v_1: Tstrata_types_TenantState, mut t_202: Tstd_Tuple2_adeac801, mut x_215: u8, mut x_2: Tstrata_kernel_rules_Lookup, mut v_184: Tstrata_types_TenantSchema, mut x_74: Tstd_Map_3aa39e81, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut r_229: u8;
let mut x_230: u8;
let mut t_231: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_232: u8;
let mut x_233: u8;
let mut r_236: u8;
let mut r_286: Tstrata_types_Result_96164c01;
let mut r_304: Tstrata_types_Result_96164c01;
{ let __nm_s = x_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_229 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_224: Tstrata_kernel_summary_Declared;
let mut t_225: Tstrata_types_Result_6525f067;
let mut r_228: u8;
v_224 = __f0;
t_225 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_3, v_224);
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_228 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_228 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
}
_ => {
__nm_trap();
}
}
}
x_230 = r_229;
t_231 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_232 = k_std_set_has_8a7a6b7d_u(t_231, x_83, x_208.clone());
x_233 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_1, t_202.f_0.clone());
if (x_233) != 0 {
let mut t_234: Tstrata_types_StateNeed;
let mut t_235: u8;
t_234 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208.clone())) };
t_235 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_234);
r_236 = ((t_235) ^ (1u8));
} else {
r_236 = 0u8;
}
if (r_236) != 0 {
let mut t_237: Tstrata_types_StateNeed;
let mut t_238: Tstrata_types_DomainError;
t_237 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208)) };
t_238 = k_strata_kernel_rules_insufficient_f1fa08ec(t_237);
r_286 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_238)) };
} else {
let mut t_239: u8;
let mut t_240: u8;
let mut t_241: u8;
let mut t_242: u8;
let mut t_243: u8;
let mut r_285: Tstrata_types_Result_96164c01;
t_239 = ((x_215) ^ (1u8));
t_240 = ((x_230) ^ (1u8));
t_241 = ((t_239) | (t_240));
t_242 = ((t_241) | (x_232));
t_243 = ((t_242) | (x_233));
if (t_243) != 0 {
let mut t_244: Tstd_Option_00c91c4d;
let mut r_284: Tstrata_types_Result_96164c01;
t_244 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2, v_184, t_202.f_0.clone(), x_74);
{ let __nm_s = t_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
let mut t_245: Tstrata_types_SummaryChange;
let mut t_246: Tstrata_types_SummaryDelta;
let mut t_247: Tstrata_types_DeltaOp;
let mut t_248: Arc<Vec<Tstrata_types_DeltaOp>>;
t_245 = k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7();
t_246 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185, f_2: t_245 };
t_247 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_246)) };
t_248 = { let mut __t = v_206; let __v = t_247; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_284 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_248)) };
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
let mut v_249: Tstd_Tuple2_0451acd2;
let mut t_250: u8;
let mut r_255: u8;
let mut r_283: Tstrata_types_Result_96164c01;
v_249 = __f0;
t_250 = ((x_215) ^ (1u8));
if (t_250) != 0 {
let mut t_251: Tstrata_types_SummaryDecl;
let mut r_254: u8;
t_251 = t_202.f_1.f_2.clone();
{ let __nm_s = t_251.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_254 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_252: u32;
let mut t_253: Big;
v_252 = __f0;
t_253 = __nm_bofu(((v_252) as u128));
r_254 = __nm_blt(t_253, v_249.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
r_255 = r_254;
} else {
r_255 = 0u8;
}
if (r_255) != 0 {
let mut t_256: Arc<String>;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Tstrata_types_SummaryDecl;
let mut r_262: u32;
let mut t_263: Big;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut x_271: Arc<String>;
let mut t_272: Tstrata_types_ErrorKind;
let mut t_273: Tstrata_types_DomainError;
let mut t_274: Arc<Vec<Tstrata_types_Check>>;
let mut t_275: Arc<String>;
let mut t_276: Tstrata_types_Check;
let mut t_277: Arc<Vec<Tstrata_types_Check>>;
let mut t_278: Tstrata_types_DomainError;
t_256 = k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a();
t_257 = __nm_cat(t_256, &*{t_202.f_0});
t_258 = k_strata_kernel_summary_maintain_32b32b98_u_k0207b766();
t_259 = __nm_cat(t_257, &*{t_258});
t_260 = t_202.f_1.f_2;
{ let __nm_s = t_260.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_262 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_261: u32;
v_261 = __f0;
r_262 = v_261;
}
_ => {
__nm_trap();
}
}
}
t_263 = __nm_bofu(((r_262) as u128));
t_264 = __nm_bdec(t_263);
t_265 = __nm_cat(t_259, &*{t_264});
t_266 = k_strata_kernel_summary_maintain_32b32b98_u_k37293767();
t_267 = __nm_cat(t_265, &*{t_266});
t_268 = __nm_bdec(v_249.f_1);
t_269 = __nm_cat(t_267, &*{t_268});
t_270 = k_strata_kernel_summary_maintain_32b32b98_u_k3edbd054();
x_271 = __nm_cat(t_269, &*{t_270});
t_272 = k_strata_kernel_summary_maintain_32b32b98_u_k4d4e8f4a();
t_273 = k_strata_kernel_intent_DomainError_new_996df661_u(t_272, x_271.clone());
t_274 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_275 = k_strata_kernel_summary_FAN_OUT_EXCEEDED_d3c7644b(0u8);
t_276 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_275, x_271);
t_277 = { let mut __t = t_274; let __v = t_276; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_278 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_273, t_277);
r_283 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_278)) };
} else {
let mut t_279: Tstrata_types_SummaryChange;
let mut t_280: Tstrata_types_SummaryDelta;
let mut t_281: Tstrata_types_DeltaOp;
let mut t_282: Arc<Vec<Tstrata_types_DeltaOp>>;
t_279 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(v_249.f_0)) };
t_280 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185, f_2: t_279 };
t_281 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_280)) };
t_282 = { let mut __t = v_206; let __v = t_281; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_283 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_282)) };
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
r_285 = r_284;
} else {
r_285 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_206)) };
}
r_286 = r_285;
}
r_304 = r_286;
return r_304;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_o7(mut x_221: u8, mut t_202: Tstd_Tuple2_adeac801, mut v_287: Arc<String>, mut x_185: Tstrata_types_SchemaVersion, mut v_206: Arc<Vec<Tstrata_types_DeltaOp>>) -> Tstrata_types_Result_96164c01 {
let mut t_288: u8;
let mut r_303: Tstrata_types_Result_96164c01;
let mut r_304: Tstrata_types_Result_96164c01;
t_288 = ((x_221) ^ (1u8));
if (t_288) != 0 {
let mut t_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Arc<String>;
let mut t_292: Arc<String>;
let mut x_293: Arc<String>;
let mut t_294: Tstrata_types_ErrorKind;
let mut t_295: Tstrata_types_DomainError;
let mut t_296: Arc<Vec<Tstrata_types_Check>>;
let mut t_297: Arc<String>;
let mut t_298: Tstrata_types_Check;
let mut t_299: Arc<Vec<Tstrata_types_Check>>;
let mut t_300: Tstrata_types_DomainError;
t_289 = k_strata_kernel_summary_maintain_32b32b98_u_kf75e573a();
t_290 = __nm_cat(t_289, &*{t_202.f_0});
t_291 = k_strata_kernel_summary_maintain_32b32b98_u_k1ae6301b();
t_292 = __nm_cat(t_290, &*{t_291});
x_293 = __nm_cat(t_292, &*{v_287});
t_294 = k_strata_kernel_summary_maintain_32b32b98_u_k6ec855f0();
t_295 = k_strata_kernel_intent_DomainError_new_996df661_u(t_294, x_293.clone());
t_296 = k_strata_kernel_summary_maintain_32b32b98_u_k15b30178();
t_297 = k_strata_kernel_summary_NOT_ELIGIBLE_5f1ff5bc(0u8);
t_298 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_297, x_293);
t_299 = { let mut __t = t_296; let __v = t_298; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
t_300 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_295, t_299);
r_303 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_300)) };
} else {
let mut t_301: Tstrata_types_DeltaOp;
let mut t_302: Arc<Vec<Tstrata_types_DeltaOp>>;
t_301 = k_strata_kernel_summary_drop_op_5e834778_u(t_202.f_0, x_185);
t_302 = { let mut __t = v_206; let __v = t_301; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_303 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_302)) };
}
r_304 = r_303;
return r_304;
}

pub fn k_strata_kernel_summary_non_local_28e81b01(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut t_49: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>;
let mut t_50: Tstd_Option_ac72a09a;
t_49 = { (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { k_strata_kernel_summary_non_local_28e81b01_l_0(_a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>) };
t_50 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
return k_strata_kernel_aggregates_walk_712a9519_u(a0, t_49, t_50);
}

fn k_strata_kernel_summary_non_local_28e81b01_k45754173__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it names the principal")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k45754173() -> Tstd_Option_ac72a09a { __nm_konst(13949654390032521357u64, "k_strata_kernel_summary_non_local_28e81b01_k45754173", k_strata_kernel_summary_non_local_28e81b01_k45754173__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_k6213920d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it names a parameter")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k6213920d() -> Tstd_Option_ac72a09a { __nm_konst(13340625196187429900u64, "k_strata_kernel_summary_non_local_28e81b01_k6213920d", k_strata_kernel_summary_non_local_28e81b01_k6213920d__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it names the clock")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf() -> Tstd_Option_ac72a09a { __nm_konst(3539372540098667095u64, "k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf", k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_k90483994__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it follows a reference")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_k90483994() -> Tstd_Option_ac72a09a { __nm_konst(2971063946151862442u64, "k_strata_kernel_summary_non_local_28e81b01_k90483994", k_strata_kernel_summary_non_local_28e81b01_k90483994__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_kef1a59f0__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_kef1a59f0() -> Tstd_Option_ac72a09a { __nm_konst(5996891009856787504u64, "k_strata_kernel_summary_non_local_28e81b01_kef1a59f0", k_strata_kernel_summary_non_local_28e81b01_kef1a59f0__nm_init) }

fn k_strata_kernel_summary_non_local_28e81b01_kfed505d9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("it tests a role of the reader")))) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_kfed505d9() -> Tstd_Option_ac72a09a { __nm_konst(6488408058890870877u64, "k_strata_kernel_summary_non_local_28e81b01_kfed505d9", k_strata_kernel_summary_non_local_28e81b01_kfed505d9__nm_init) }

pub fn k_strata_kernel_summary_non_local_28e81b01_l_0(mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_non_local_28e81b01_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_summary_non_local_28e81b01_l_1(mut cp_2: Tstd_Option_ac72a09a, mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut r_48: Tstd_Option_ac72a09a;
{ let __nm_s = cp_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_46: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k90483994();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k6213920d();
}
__nm_Tstrata_types_Expr::C4 => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf();
}
__nm_Tstrata_types_Expr::C5 => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k45754173();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_kfed505d9();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k90483994();
}
_ => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
}
}
r_48 = r_46;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_48 = cp_2;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_rebuild_op_bf4eba31_u(mut a0: Arc<String>, mut a1: Tstrata_types_SummaryState) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange;
let mut t_1: Tstrata_types_SummaryDelta;
t_0 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(a1.clone())) };
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1.f_0, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_Record) -> u8 {
let mut r_14: u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Tstd_Option_f8e46209;
let mut t_2: Tstd_Option_f8e46209;
let mut t_3: Tstd_Option_f8e46209;
let mut t_4: Tstd_Map_7ba94ddd;
let mut t_5: Tstrata_types_Timestamp;
let mut t_6: Tstrata_types_Principal;
let mut t_7: Tstd_Set_a4e5261e;
let mut t_8: Tstd_Option_af2ab5ca;
let mut t_9: Tstrata_kernel_expr_Env;
let mut t_10: Tstrata_types_Result_f9bc265d;
let mut r_13: u8;
v_0 = __f0;
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1.clone())) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a1)) };
t_4 = k_std_map_empty_a5915e25();
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a();
t_7 = k_std_set_empty_1c7e9b02();
t_8 = k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5();
t_9 = Tstrata_kernel_expr_Env { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8 };
t_10 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_0, t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_11: u8;
v_11 = __f0;
r_13 = v_11;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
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

fn k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a() -> Tstrata_types_Principal { __nm_konst(13641059266990649953u64, "k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a", k_strata_kernel_summary_selected_935e2e75_u_k82b8d81a__nm_init) }

fn k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5() -> Tstd_Option_af2ab5ca { __nm_konst(14329778248157898027u64, "k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5", k_strata_kernel_summary_selected_935e2e75_u_kde8b57a5__nm_init) }

pub fn k_strata_kernel_summary_to_groups_9e5814fd(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstrata_types_SummaryGroup>> {
let mut t_2: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_4: Arc<Vec<Tstd_Tuple2_5136176b>>;
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup>;
let mut t_7: Arc<Vec<Tstrata_types_SummaryGroup>>;
let mut t_8: u64;
let mut t_9: u64;
t_2 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> u8 { k_strata_kernel_summary_to_groups_9e5814fd_l_0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>) };
t_3 = k_std_map_entries_3d74ce94(a0);
t_4 = k_std_array_filter_778c3f36_u(t_2, t_3);
t_6 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Tstrata_types_SummaryGroup { k_strata_kernel_summary_to_groups_9e5814fd_l_5(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup>) };
t_7 = Arc::new(Vec::<Tstrata_types_SummaryGroup>::new());
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.to_groups");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_4[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.summary.to_groups", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd_l_0(mut a0: Tstd_Tuple2_5136176b) -> u8 {
let mut t_1: u8;
t_1 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(a0.f_1);
return ((t_1) ^ (1u8));
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd_l_5(mut a0: Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup {
return k_strata_kernel_summary_Acc_group_c45bc7f4_u(a0.f_1, a0.f_0);
}

pub fn k_strata_kernel_summary_types_of_0fb3112a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Map_a09e0c29 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_c840c1c2;
let mut r_20: Tstd_Map_a09e0c29;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.f_1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = k_std_map_empty_7d07b3a5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
let mut t_3: Arc<Vec<Tstd_Option_e67dac91>>;
let mut t_4: Arc<Vec<Tstd_Option_e67dac91>>;
let mut t_5: Arc<Vec<Tstd_Option_e67dac91>>;
let mut x_6: Arc<Vec<Tstd_Option_e67dac91>>;
let mut t_7: Tstd_Map_a09e0c29;
let mut t_8: Tstd_Map_a09e0c29;
let mut t_10: u64;
let mut t_11: u64;
v_2 = __f0;
t_3 = k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f();
t_4 = { let mut __t = t_3; let __v = a2.f_2; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = a2.f_3; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
x_6 = { let mut __t = t_5; let __v = a2.f_4; __nm_push("strata.kernel.summary.types_of", &mut __t, __v); __t };
t_7 = k_std_map_empty_7d07b3a5();
t_8 = t_7;
t_10 = 0u64;
t_11 = (x_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.summary.types_of");
let mut t_9: Tstd_Option_e67dac91;
let mut r_19: Tstd_Map_a09e0c29;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = x_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_19 = t_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_13: Tstrata_types_FieldId;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_0e9265c3;
let mut r_18: Tstd_Map_a09e0c29;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_2.f_2.clone(), v_13.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_18 = t_8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_16: Tstrata_types_FieldDef;
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_18 = k_std_map_insert_2ccd6ed1_u(t_17, t_8, v_13, v_16.f_2);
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
t_8 = r_19;
t_10 = (t_10).wrapping_add(1u64);
}
r_20 = t_8;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f__nm_init() -> Arc<Vec<Tstd_Option_e67dac91>> {
return Arc::new(Vec::<Tstd_Option_e67dac91>::new());
}

pub fn k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f() -> Arc<Vec<Tstd_Option_e67dac91>> { __nm_konst(2266029699386878871u64, "k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f", k_strata_kernel_summary_types_of_0fb3112a_u_kb293908f__nm_init) }

pub fn k_strata_kernel_summary_unready_e9dcae5c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_8: u8;
t_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_0);
if (t_1) != 0 {
let mut r_7: u8;
{ let __nm_s = a1.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
let mut v_2: Tstd_Map_e0bd5aa4;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Option_987ee14d;
let mut r_6: u8;
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_38819e79_u(t_3, v_2, a2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
let mut v_5: Tstrata_types_SummaryState;
v_5 = __f0;
r_6 = ((v_5.f_1) ^ (1u8));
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
r_8 = r_7;
} else {
r_8 = 0u8;
}
return r_8;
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

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22(mut a0: u8) -> Arc<String> {
return k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a();
}

fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a() -> Arc<String> { __nm_konst(5474739828599386169u64, "k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a", k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init) }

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

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut r_68: Tstd_Option_1e1b3699;
let mut x_69: Tstd_Option_1e1b3699;
let mut r_71: Tstd_Option_1e1b3699;
let mut x_72: Tstd_Option_1e1b3699;
let mut r_75: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut r_78: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_79: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_80: Tstd_Option_1e1b3699;
let mut t_81: Tstd_Option_1e1b3699;
let mut t_83: u64;
let mut t_84: u64;
let mut r_109: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut v_1: Tstrata_types_PrincipalId;
v_1 = __f1;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_1)) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
let mut v_5: Tstrata_types_PrincipalId;
v_5 = __f0;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_5)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
let mut v_7: Tstrata_types_PrincipalId;
v_7 = __f0;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_7)) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
let mut v_20: Tstrata_types_PrincipalId;
v_20 = __f1;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_20)) };
}
_ => {
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
}
}
x_69 = r_68;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_70: Tstrata_types_PrincipalId;
v_70 = __f0.clone();
r_71 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_70)) };
}
_ => {
r_71 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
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
let mut v_73: Tstrata_types_PrincipalId;
let mut t_74: Arc<Vec<Tstrata_types_PrincipalId>>;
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
let mut v_76: Tstrata_types_PrincipalId;
let mut t_77: Arc<Vec<Tstrata_types_PrincipalId>>;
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
let mut t_82: Tstrata_types_PrincipalId;
let mut r_90: Tstd_Option_1e1b3699;
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
t_82 = t_79[__nm_ix(t_83)].clone();
{ let __nm_s = t_81.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut t_86: Arc<String>;
let mut t_87: u8;
let mut r_88: Tstd_Option_1e1b3699;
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
let mut r_92: u8;
let mut t_93: Tstd_Option_ac72a09a;
let mut r_98: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1cfebd0::C0 => {
r_92 = 0u8;
}
__nm_Tstd_Option_a1cfebd0::C1(__f0) => {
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
let mut v_94: Arc<String>;
let mut t_95: Tstrata_types_ErrorKind;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_types_DomainError;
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
let mut v_99: Tstrata_types_PrincipalId;
let mut t_100: Tstrata_types_ErrorKind;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Tstrata_types_DomainError;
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

