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
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_append_only::*;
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
pub struct Tstd_Map_1853843c {
pub f_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>,
}

impl Tstd_Map_1853843c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_1853843c { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_5e115935 {
pub f_0: Arc<Vec<Tstd_Tuple2_2d8b0419>>,
}

impl Tstd_Map_5e115935 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_5e115935 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_70813393 {
pub f_0: Arc<Vec<Tstd_Tuple2_5136176b>>,
}

impl Tstd_Map_70813393 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) } }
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
pub enum __nm_Tstd_Option_9f82d4c6 {
C0,
C1(Tstrata_kernel_query_plan_Start),
}
#[derive(Clone)]
pub struct Tstd_Option_9f82d4c6 { pub v: Arc<__nm_Tstd_Option_9f82d4c6> }

impl Tstd_Option_9f82d4c6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_bb81b09c {
C0,
C1(Tstrata_kernel_query_plan_TypeStats),
}
#[derive(Clone)]
pub struct Tstd_Option_bb81b09c { pub v: Arc<__nm_Tstd_Option_bb81b09c> }

impl Tstd_Option_bb81b09c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_c7491922 {
C0,
C1(Tstrata_kernel_query_plan_FieldStats),
}
#[derive(Clone)]
pub struct Tstd_Option_c7491922 { pub v: Arc<__nm_Tstd_Option_c7491922> }

impl Tstd_Option_c7491922 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_c7491922 { v: Arc::new(__nm_Tstd_Option_c7491922::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_db8da725 {
C0,
C1(Tstrata_kernel_query_plan_Resolved),
}
#[derive(Clone)]
pub struct Tstd_Option_db8da725 { pub v: Arc<__nm_Tstd_Option_db8da725> }

impl Tstd_Option_db8da725 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) } }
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
pub struct Tstd_Set_79a5675e {
pub f_0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>,
}

impl Tstd_Set_79a5675e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_79a5675e { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_2d8b0419 {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_query_plan_FieldStats,
}

impl Tstd_Tuple2_2d8b0419 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2d8b0419 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_query_plan_FieldStats { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_32d9ac6b {
pub f_0: Tstrata_kernel_ledger_Anonymised,
pub f_1: Tstrata_types_LedgerState,
}

impl Tstd_Tuple2_32d9ac6b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_32d9ac6b { f_0: Tstrata_kernel_ledger_Anonymised { f_0: 0u64, f_1: 0u64 }, f_1: Tstrata_types_LedgerState { f_0: Tstd_Map_6a04d885 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_928d38c4 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3b224119 {
pub f_0: Tstrata_kernel_query_plan_QueryPlan,
pub f_1: u64,
}

impl Tstd_Tuple2_3b224119 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3b224119 { f_0: Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) }, f_1: 0u64 } }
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
pub struct Tstd_Tuple2_5c771781 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstd_Map_70813393,
}

impl Tstd_Tuple2_5c771781 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5c771781 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstd_Map_70813393 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9a28deb4 {
pub f_0: Tstrata_types_Result_6525f067,
pub f_1: Tstrata_kernel_evolution_PinBook,
}

impl Tstd_Tuple2_9a28deb4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9a28deb4 { f_0: Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) }, f_1: Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_c9bbe0e9 {
pub f_0: Tstrata_types_FieldId,
pub f_1: Tstrata_kernel_query_plan_FieldStats,
}

impl Tstd_Tuple2_c9bbe0e9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_c9bbe0e9 { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_query_plan_FieldStats { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_dd4faec6 {
pub f_0: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>,
pub f_1: Tstrata_kernel_dependencies_DependencyGraph,
}

impl Tstd_Tuple2_dd4faec6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_dd4faec6 { f_0: Arc::new(Vec::new()), f_1: Tstrata_kernel_dependencies_DependencyGraph { f_0: Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_dba5dd4e {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Arc<Vec<Tstrata_kernel_dependencies_Footprint>>,
pub f_2: u8,
}

impl Tstd_Tuple3_dba5dd4e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_dba5dd4e { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Arc::new(Vec::new()), f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstd_Tuple4_c72d3cc9 {
pub f_0: Tstd_Option_db8da725,
pub f_1: Tstd_Option_eb5e3c8e,
pub f_2: Tstd_Option_34ed3045,
pub f_3: Tstd_Option_34ed3045,
}

impl Tstd_Tuple4_c72d3cc9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple4_c72d3cc9 { f_0: Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) }, f_1: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) }, f_2: Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C0) }, f_3: Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_evolution_Rebase {
C0(Arc<Vec<Tstrata_kernel_dependencies_Assessment>>),
C1(Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, Tstd_Option_ac72a09a),
}
#[derive(Clone)]
pub struct Tstrata_kernel_evolution_Rebase { pub v: Arc<__nm_Tstrata_kernel_evolution_Rebase> }

impl Tstrata_kernel_evolution_Rebase {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_evolution_Touch {
pub f_0: Tstd_Set_bdc8c710,
pub f_1: Tstd_Set_ea0251ef,
pub f_2: Tstd_Set_af8caed9,
pub f_3: Tstd_Set_bdc8c710,
}

impl Tstrata_kernel_evolution_Touch {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_evolution_Touch { f_0: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Anonymised {
pub f_0: u64,
pub f_1: u64,
}

impl Tstrata_kernel_ledger_Anonymised {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Anonymised { f_0: 0u64, f_1: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_ledger_Reach {
C0,
C1,
}
#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Reach { pub v: Arc<__nm_Tstrata_kernel_ledger_Reach> }

impl Tstrata_kernel_ledger_Reach {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Replay {
pub f_0: i64,
pub f_1: u64,
pub f_2: Tstd_Option_dc91a3d8,
pub f_3: u8,
}

impl Tstrata_kernel_ledger_Replay {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Replay { f_0: 0i64, f_1: 0u64, f_2: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_3: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Explain {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_query_plan_ExplainedPlan,
pub f_2: Arc<String>,
pub f_3: Arc<Vec<Tstrata_kernel_query_plan_ExplainedPlan>>,
pub f_4: Tstd_Option_ac72a09a,
pub f_5: Tstd_Option_ac72a09a,
pub f_6: Tstd_Map_5e115935,
}

impl Tstrata_kernel_query_plan_Explain {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Explain { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_query_plan_ExplainedPlan { f_0: Arc::new(String::new()), f_1: 0u64 }, f_2: Arc::new(String::new()), f_3: Arc::new(Vec::new()), f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Map_5e115935 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_ExplainedPlan {
pub f_0: Arc<String>,
pub f_1: u64,
}

impl Tstrata_kernel_query_plan_ExplainedPlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_ExplainedPlan { f_0: Arc::new(String::new()), f_1: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_FieldStats {
pub f_0: u64,
pub f_1: u64,
pub f_2: u64,
pub f_3: Arc<Vec<Tstd_Tuple2_41d852a0>>,
}

impl Tstrata_kernel_query_plan_FieldStats {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_FieldStats { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_IndexPair {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_FieldId,
pub f_2: Arc<String>,
}

impl Tstrata_kernel_query_plan_IndexPair {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_IndexPair { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_2: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Resolved {
C0,
C1,
C2,
C3(Arc<Vec<Tstd_Tuple2_eb5678cb>>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Resolved { pub v: Arc<__nm_Tstrata_kernel_query_plan_Resolved> }

impl Tstrata_kernel_query_plan_Resolved {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Start {
C0,
C1(Tstrata_types_RecordId),
C2(Tstrata_types_IndexPosition),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Start { pub v: Arc<__nm_Tstrata_kernel_query_plan_Start> }

impl Tstrata_kernel_query_plan_Start {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_TypeStats {
pub f_0: u64,
pub f_1: Tstd_Map_1853843c,
}

impl Tstrata_kernel_query_plan_TypeStats {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_TypeStats { f_0: 0u64, f_1: Tstd_Map_1853843c { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_retention_DuePage {
pub f_0: Arc<Vec<Tstrata_types_Record>>,
pub f_1: Tstd_Option_7793767e,
pub f_2: u8,
}

impl Tstrata_kernel_retention_DuePage {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_retention_DuePage { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_2: 0u8 } }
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
pub enum __nm_Tstrata_types_Result_31667ca4 {
C0(Tstrata_kernel_query_plan_Explain),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_31667ca4 { pub v: Arc<__nm_Tstrata_types_Result_31667ca4> }

impl Tstrata_types_Result_31667ca4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C0(Tstrata_kernel_query_plan_Explain { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_query_plan_ExplainedPlan { f_0: Arc::new(String::new()), f_1: 0u64 }, f_2: Arc::new(String::new()), f_3: Arc::new(Vec::new()), f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Map_5e115935 { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_691c0f6f {
C0(Tstrata_kernel_ledger_Reach),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_691c0f6f { pub v: Arc<__nm_Tstrata_types_Result_691c0f6f> }

impl Tstrata_types_Result_691c0f6f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) })) } }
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

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_c073088e {
C0(Tstd_Tuple2_dd4faec6),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_c073088e { pub v: Arc<__nm_Tstrata_types_Result_c073088e> }

impl Tstrata_types_Result_c073088e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_c073088e { v: Arc::new(__nm_Tstrata_types_Result_c073088e::C0(Tstd_Tuple2_dd4faec6 { f_0: Arc::new(Vec::new()), f_1: Tstrata_kernel_dependencies_DependencyGraph { f_0: Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_faa702cf {
C0(Tstrata_kernel_retention_DuePage),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_faa702cf { pub v: Arc<__nm_Tstrata_types_Result_faa702cf> }

impl Tstrata_types_Result_faa702cf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(Tstrata_kernel_retention_DuePage { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_2: 0u8 })) } }
}

pub fn k_std_Tuple2_eq_4a1ef9e1(mut a0: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>> { k_std_Tuple2_eq_4a1ef9e1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_0(mut cp_12: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_3e60253a| -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> { k_std_Tuple2_eq_4a1ef9e1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_1(mut cp_10: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut cp_11: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>, mut a0: Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; let __c2 = cp_11; (Arc::new(move |_a0: Tstd_Tuple2_3e60253a| -> u8 { k_std_Tuple2_eq_4a1ef9e1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_2(mut cp_3: Tstd_Tuple2_3e60253a, mut cp_4: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>, mut a0: Tstd_Tuple2_3e60253a) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>;
let mut t_6: u8;
let mut r_9: u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
let mut t_8: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>;
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_array_any_cd89bbec_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>) -> u8 {
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
let mut t_1: Tstrata_kernel_query_plan_QueryPlan;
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

pub fn k_std_array_bsearch_4cbbffac_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_2d8b0419) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_2d8b0419>>, mut a3: Arc<String>) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_0300066b_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_5987092e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ec0dc7fe_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_8cc7a6d4_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>, mut a2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a3: Tstrata_kernel_query_plan_IndexPair) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_5568061c_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_b81fc6a1_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a3: Tstrata_types_FieldId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_3e771657_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_0300066b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_2d8b0419) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_2d8b0419>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_2d8b0419;
let mut t_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_2d8b0419) -> Arc<String>>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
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

pub fn k_std_array_bsearch_go_3e771657_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a3: Tstrata_types_FieldId, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_c9bbe0e9;
let mut t_8: Tstrata_types_FieldId;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut tcp_a3: Tstrata_types_FieldId;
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

pub fn k_std_array_bsearch_go_5568061c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>, mut a2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a3: Tstrata_kernel_query_plan_IndexPair, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstrata_kernel_query_plan_IndexPair;
let mut t_8: Tstrata_kernel_query_plan_IndexPair;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>;
let mut tcp_a2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut tcp_a3: Tstrata_kernel_query_plan_IndexPair;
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

pub fn k_std_array_concat_282a572b_u(mut a0: Arc<Vec<Tstd_Tuple2_2d8b0419>>, mut a1: Arc<Vec<Tstd_Tuple2_2d8b0419>>) -> Arc<Vec<Tstd_Tuple2_2d8b0419>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_2d8b0419;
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

pub fn k_std_array_concat_8b327ee1_u(mut a0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a1: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>) -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> {
let mut t_0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstrata_kernel_query_plan_IndexPair;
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

pub fn k_std_array_concat_e10d104d_u(mut a0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_c9bbe0e9;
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

pub fn k_std_array_filter_59a5e8fa_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_filter_59a5e8fa_u_kb0d60501();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
let mut t_2: Tstd_Tuple2_c9bbe0e9;
let mut t_6: u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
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

fn k_std_array_filter_59a5e8fa_u_kb0d60501__nm_init() -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
return Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
}

pub fn k_std_array_filter_59a5e8fa_u_kb0d60501() -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> { __nm_konst(16997801551142008703u64, "k_std_array_filter_59a5e8fa_u_kb0d60501", k_std_array_filter_59a5e8fa_u_kb0d60501__nm_init) }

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

pub fn k_std_array_insert_at_3526934f_u(mut a0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a1: Big, mut a2: Tstrata_kernel_query_plan_IndexPair) -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_3: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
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
return k_std_array_concat_8b327ee1_u(t_3, t_7);
}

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

pub fn k_std_array_insert_at_77751e1f_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Big, mut a2: Tstd_Tuple2_295394a8) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_295394a8>>;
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
return k_std_array_concat_023d3b52_u(t_3, t_7);
}

pub fn k_std_array_insert_at_87290542_u(mut a0: Arc<Vec<Tstd_Tuple2_2d8b0419>>, mut a1: Big, mut a2: Tstd_Tuple2_2d8b0419) -> Arc<Vec<Tstd_Tuple2_2d8b0419>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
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
return k_std_array_concat_282a572b_u(t_3, t_7);
}

pub fn k_std_array_insert_at_be62f8a2_u(mut a0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a1: Big, mut a2: Tstd_Tuple2_c9bbe0e9) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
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
return k_std_array_concat_e10d104d_u(t_3, t_7);
}

pub fn k_std_eq_array_d8b82723_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>, mut a1: Arc<Vec<Tstd_Tuple2_3e60253a>>, mut a2: Arc<Vec<Tstd_Tuple2_3e60253a>>) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_16: u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Tstd_Tuple2_1cc43dc5;
let mut t_5: Tstd_Tuple2_1cc43dc5;
let mut t_7: u64;
let mut t_8: u64;
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
let mut t_6: Tstd_Tuple2_3e60253a;
let mut r_13: u8;
let mut t_14: Big;
let mut t_15: Big;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
if (t_5.f_0) != 0 {
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>;
let mut t_11: Big;
let mut t_12: Tstd_Tuple2_3e60253a;
t_10 = (&*(a0.clone()))(t_6);
t_11 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_5.f_1.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_5.f_1.clone())))) != 0 {
__nm_fail("std.eq.array", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_12 = a2[__nm_ix(((__nm_btos(t_5.f_1.clone())) as u64))].clone();
r_13 = (&*(t_10))(t_12);
} else {
r_13 = 0u8;
}
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_5.f_1, t_14);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_13, f_1: t_15 };
t_7 = (t_7).wrapping_add(1u64);
}
r_16 = t_5.f_0;
} else {
r_16 = 0u8;
}
return r_16;
}

pub fn k_std_fst_454acc20(mut a0: Tstd_Tuple2_2d8b0419) -> Arc<String> {
return a0.f_0;
}

pub fn k_std_fst_bbfb9977(mut a0: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>> {
return a0.f_0;
}

pub fn k_std_fst_f0eba4ae(mut a0: Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId {
return a0.f_0;
}

fn k_std_map_empty_2919d26d__nm_init() -> Tstd_Map_5e115935 {
return k_std_map_empty_2919d26d_k15f88078();
}

pub fn k_std_map_empty_2919d26d() -> Tstd_Map_5e115935 { __nm_konst(15031397637440967132u64, "k_std_map_empty_2919d26d", k_std_map_empty_2919d26d__nm_init) }

fn k_std_map_empty_2919d26d_k15f88078__nm_init() -> Tstd_Map_5e115935 {
let mut t_0: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_2d8b0419>::new());
return Tstd_Map_5e115935 { f_0: t_0 };
}

pub fn k_std_map_empty_2919d26d_k15f88078() -> Tstd_Map_5e115935 { __nm_konst(997884980344046026u64, "k_std_map_empty_2919d26d_k15f88078", k_std_map_empty_2919d26d_k15f88078__nm_init) }

fn k_std_map_empty_c746780d__nm_init() -> Tstd_Map_1853843c {
return k_std_map_empty_c746780d_k70ac766d();
}

pub fn k_std_map_empty_c746780d() -> Tstd_Map_1853843c { __nm_konst(11609048726390684893u64, "k_std_map_empty_c746780d", k_std_map_empty_c746780d__nm_init) }

fn k_std_map_empty_c746780d_k70ac766d__nm_init() -> Tstd_Map_1853843c {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
return Tstd_Map_1853843c { f_0: t_0 };
}

pub fn k_std_map_empty_c746780d_k70ac766d() -> Tstd_Map_1853843c { __nm_konst(12118686571631764101u64, "k_std_map_empty_c746780d_k70ac766d", k_std_map_empty_c746780d_k70ac766d__nm_init) }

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

pub fn k_std_map_entries_192c32de(mut a0: Tstd_Map_1853843c) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
return a0.f_0;
}

pub fn k_std_map_entries_3d74ce94(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return a0.f_0;
}

pub fn k_std_map_entries_9e600e5b(mut a0: Tstd_Map_5e115935) -> Arc<Vec<Tstd_Tuple2_2d8b0419>> {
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

pub fn k_std_map_get_beae0477_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId) -> Tstd_Option_c7491922 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_c7491922;
x_0 = k_std_map_search_39e94165_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_c9bbe0e9;
t_3 = k_std_map_entries_192c32de(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_c7491922 { v: Arc::new(__nm_Tstd_Option_c7491922::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_beae0477_u_kaad802d5();
}
return r_6;
}

fn k_std_map_get_beae0477_u_kaad802d5__nm_init() -> Tstd_Option_c7491922 {
return Tstd_Option_c7491922 { v: Arc::new(__nm_Tstd_Option_c7491922::C0) };
}

pub fn k_std_map_get_beae0477_u_kaad802d5() -> Tstd_Option_c7491922 { __nm_konst(2796707795789280256u64, "k_std_map_get_beae0477_u_kaad802d5", k_std_map_get_beae0477_u_kaad802d5__nm_init) }

pub fn k_std_map_get_or_543c7d50_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstd_Map_59c400e5) -> Tstd_Map_59c400e5 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Map_59c400e5;
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_295394a8;
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get_or", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = t_5.f_1;
} else {
r_6 = a3;
}
return r_6;
}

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

pub fn k_std_map_insert_d3059cad_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_kernel_query_plan_FieldStats) -> Tstd_Map_1853843c {
let mut x_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
x_0 = k_std_map_entries_192c32de(a1.clone());
x_1 = k_std_map_search_39e94165_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_c9bbe0e9;
let mut t_5: Big;
t_4 = Tstd_Tuple2_c9bbe0e9 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_c9bbe0e9;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_c9bbe0e9 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_be62f8a2_u(x_0, t_8, t_9);
}
return Tstd_Map_1853843c { f_0: r_10 };
}

pub fn k_std_map_insert_e3fee5f9_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstd_Map_59c400e5) -> Tstd_Map_3fb0a56e {
let mut x_0: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_295394a8>>;
x_0 = k_std_map_entries_ea108baa(a1.clone());
x_1 = k_std_map_search_da43d36e_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_295394a8;
let mut t_5: Big;
t_4 = Tstd_Tuple2_295394a8 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_295394a8;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_295394a8 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_77751e1f_u(x_0, t_8, t_9);
}
return Tstd_Map_3fb0a56e { f_0: r_10 };
}

pub fn k_std_map_insert_f446c413_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_5e115935, mut a2: Arc<String>, mut a3: Tstrata_kernel_query_plan_FieldStats) -> Tstd_Map_5e115935 {
let mut x_0: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
x_0 = k_std_map_entries_9e600e5b(a1.clone());
x_1 = k_std_map_search_22feb5f3_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_2d8b0419;
let mut t_5: Big;
t_4 = Tstd_Tuple2_2d8b0419 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_2d8b0419;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_2d8b0419 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_87290542_u(x_0, t_8, t_9);
}
return Tstd_Map_5e115935 { f_0: r_10 };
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

pub fn k_std_map_of_entries_a4abe3f3_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_2d8b0419>>) -> Tstd_Map_5e115935 {
let mut t_0: Tstd_Map_5e115935;
let mut t_1: Tstd_Map_5e115935;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_empty_2919d26d();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.of_entries");
let mut t_2: Tstd_Tuple2_2d8b0419;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_map_insert_f446c413_u(a0.clone(), t_1, t_2.f_0, t_2.f_1);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_map_of_entries_b7e26fff_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>) -> Tstd_Map_1853843c {
let mut t_0: Tstd_Map_1853843c;
let mut t_1: Tstd_Map_1853843c;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_empty_c746780d();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.of_entries");
let mut t_2: Tstd_Tuple2_c9bbe0e9;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_map_insert_d3059cad_u(a0.clone(), t_1, t_2.f_0, t_2.f_1);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_map_search_1e9c4c68_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { k_std_fst_bbfb9977(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>) };
t_1 = k_std_map_entries_3d74ce94(a1);
return k_std_array_bsearch_5987092e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_22feb5f3_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_5e115935, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_2d8b0419) -> Arc<String>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_2d8b0419| -> Arc<String> { k_std_fst_454acc20(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2d8b0419) -> Arc<String>>) };
t_1 = k_std_map_entries_9e600e5b(a1);
return k_std_array_bsearch_4cbbffac_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_39e94165_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> Tstrata_types_FieldId { k_std_fst_f0eba4ae(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>) };
t_1 = k_std_map_entries_192c32de(a1);
return k_std_array_bsearch_b81fc6a1_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_69493af4(mut a0: Tstd_Map_e838bb02) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>>;
t_0 = k_std_map_entries_0733fae9(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_elements_944847fe(mut a0: Tstd_Set_79a5675e) -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> {
return a0.f_0;
}

fn k_std_set_empty_9c2f6ff5__nm_init() -> Tstd_Set_79a5675e {
return k_std_set_empty_9c2f6ff5_k0534a4de();
}

pub fn k_std_set_empty_9c2f6ff5() -> Tstd_Set_79a5675e { __nm_konst(3816057934997884889u64, "k_std_set_empty_9c2f6ff5", k_std_set_empty_9c2f6ff5__nm_init) }

fn k_std_set_empty_9c2f6ff5_k0534a4de__nm_init() -> Tstd_Set_79a5675e {
let mut t_0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_query_plan_IndexPair>::new());
return Tstd_Set_79a5675e { f_0: t_0 };
}

pub fn k_std_set_empty_9c2f6ff5_k0534a4de() -> Tstd_Set_79a5675e { __nm_konst(6300798522887993713u64, "k_std_set_empty_9c2f6ff5_k0534a4de", k_std_set_empty_9c2f6ff5_k0534a4de__nm_init) }

pub fn k_std_set_insert_f3a8705b_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>, mut a1: Tstd_Set_79a5675e, mut a2: Tstrata_kernel_query_plan_IndexPair) -> Tstd_Set_79a5675e {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>;
let mut t_2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_11: Tstd_Set_79a5675e;
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_query_plan_IndexPair| -> Tstrata_kernel_query_plan_IndexPair { k_std_set_insert_f3a8705b_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>) };
t_2 = k_std_set_elements_944847fe(a1.clone());
x_3 = k_std_array_bsearch_8cc7a6d4_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
let mut t_6: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
t_6 = k_std_set_elements_944847fe(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_3526934f_u(t_6, t_9, a2);
r_11 = Tstd_Set_79a5675e { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_f3a8705b_u_l_0(mut a0: Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair {
return a0;
}

pub fn k_std_set_of_array_b6f5ea9a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>) -> Tstd_Set_79a5675e {
let mut t_0: Tstd_Set_79a5675e;
let mut t_1: Tstd_Set_79a5675e;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_set_empty_9c2f6ff5();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
let mut t_2: Tstrata_kernel_query_plan_IndexPair;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_f3a8705b_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_set_union_d34b2283_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstd_Set_af8caed9) -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_1: Tstd_Set_af8caed9;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_set_elements_1e0e2f82(a2);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.union");
let mut t_2: Tstrata_kernel_dependencies_DependentId;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_a9d5ad60_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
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

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut t_1: Tstd_Set_af8caed9;
let mut t_2: Tstd_Set_af8caed9;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_1e9d8282(a0.f_0);
t_1 = k_std_set_empty_d71be67b();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
let mut t_3: Tstd_Tuple2_b38f3760;
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_11: Tstd_Set_bdc8c710;
let mut t_12: u8;
let mut r_14: Tstd_Set_af8caed9;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_8 = k_std_Tuple2_cmp_04ec56b6(t_7);
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = (&*(t_8))(t_9);
t_11 = t_3.f_1.f_1;
t_12 = k_std_set_has_fc4c0a4e_u(t_10, t_11, a1.clone());
if (t_12) != 0 {
let mut t_13: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
t_13 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
r_14 = k_std_set_insert_a9d5ad60_u(t_13, t_2, t_3.f_0);
} else {
r_14 = t_2;
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_Timestamp) -> Tstd_Option_f8e46209 {
let mut t_0: Tstd_Tuple2_0b3ecc69;
let mut r_2: Tstd_Option_f8e46209;
t_0 = k_strata_kernel_erasure_erase_record_8cf12002_u(a0, a1, a2, a3);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1f42cbea::C0 => {
r_2 = k_strata_kernel_erasure_erase_archived_3fddb9a2_u_k8a815cb5();
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
let mut v_1: Tstrata_kernel_erasure_Erased;
v_1 = __f0;
r_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_1.f_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_erasure_erase_archived_3fddb9a2_u_k8a815cb5__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_erasure_erase_archived_3fddb9a2_u_k8a815cb5() -> Tstd_Option_f8e46209 { __nm_konst(6354922623277874045u64, "k_strata_kernel_erasure_erase_archived_3fddb9a2_u_k8a815cb5", k_strata_kernel_erasure_erase_archived_3fddb9a2_u_k8a815cb5__nm_init) }

pub fn k_strata_kernel_evolution_PinBook_pin_at_64ed42ef_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstd_Map_59c400e5) -> Tstrata_kernel_evolution_PinBook {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Map_3fb0a56e;
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1 = k_std_map_insert_e3fee5f9_u(t_0, a0.f_1, a1, a2);
return Tstrata_kernel_evolution_PinBook { f_0: a0.f_0, f_1: t_1, f_2: a0.f_2 };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph;
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_4c40ffcd;
let mut r_17: Tstd_Map_59c400e5;
let mut x_18: Tstd_Map_59c400e5;
let mut t_19: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_20: Tstd_Map_3fb0a56e;
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2);
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_38f59e90_u(t_1, x_0.f_0, a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_17 = k_std_map_empty_8547e1e9();
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
let mut v_3: Tstrata_kernel_dependencies_Reads;
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_8: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16>;
let mut t_13: Arc<Vec<Tstd_Tuple2_8c5ecf16>>;
let mut t_14: u64;
let mut t_15: u64;
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = k_std_Tuple2_cmp_04ec56b6(t_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = (&*(t_5))(t_6);
t_8 = k_std_set_elements_e635f88a(v_3.f_1);
t_12 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8c5ecf16 { k_strata_kernel_evolution_PinBook_pin_f7786a8c_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16>) };
t_13 = Arc::new(Vec::<Tstd_Tuple2_8c5ecf16>::new());
t_14 = 0u64;
t_15 = (t_8.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.evolution.PinBook.pin");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(t_8[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.evolution.PinBook.pin", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
r_17 = k_std_map_of_entries_65a26e5d_u(t_7, t_13);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_20 = k_std_map_insert_e3fee5f9_u(t_19, a0.f_1, a1, x_18);
return Tstrata_kernel_evolution_PinBook { f_0: a0.f_0, f_1: t_20, f_2: a0.f_2 };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_u_l_9(mut cp_10: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16 {
let mut t_11: u64;
t_11 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_10, a0.clone());
return Tstd_Tuple2_8c5ecf16 { f_0: a0, f_1: t_11 };
}

pub fn k_strata_kernel_evolution_Touch_of_70ecbf44_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut a1: Tstrata_kernel_dependencies_DependencyGraph) -> Tstrata_kernel_evolution_Touch {
let mut t_0: Tstd_Set_bdc8c710;
let mut t_1: Tstd_Set_ea0251ef;
let mut t_2: Tstd_Set_af8caed9;
let mut t_3: Tstd_Set_bdc8c710;
let mut t_4: Tstrata_kernel_evolution_Touch;
let mut t_5: Tstrata_kernel_evolution_Touch;
let mut t_7: u64;
let mut t_8: u64;
t_0 = k_std_set_empty_3e935d9a();
t_1 = k_std_set_empty_a40026b3();
t_2 = k_std_set_empty_d71be67b();
t_3 = k_std_set_empty_3e935d9a();
t_4 = Tstrata_kernel_evolution_Touch { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.evolution.Touch.of");
let mut t_6: Tstrata_kernel_dependencies_Assessment;
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_15: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_17: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_18: Tstd_Set_bdc8c710;
let mut t_19: Tstd_Set_bdc8c710;
let mut t_20: Tstd_Set_bdc8c710;
let mut t_21: Tstd_Set_bdc8c710;
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Set_ea0251ef;
let mut t_24: Tstd_Set_ea0251ef;
let mut t_25: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_26: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_27: Tstd_Set_af8caed9;
let mut t_28: Tstd_Set_af8caed9;
let mut t_29: Tstd_Set_af8caed9;
let mut t_30: Tstd_Set_af8caed9;
let mut t_31: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_32: Tstd_Set_bdc8c710;
let mut t_34: u64;
let mut t_35: u64;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a0[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = k_std_Tuple2_cmp_04ec56b6(t_10);
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = (&*(t_11))(t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_15 = k_std_Tuple2_cmp_04ec56b6(t_14);
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = (&*(t_15))(t_16);
t_18 = t_6.f_0.f_0.clone();
t_19 = t_6.f_0.f_3.clone();
t_20 = k_std_set_union_27ba243d_u(t_17, t_18, t_19);
t_21 = k_std_set_union_27ba243d_u(t_13, t_5.f_0, t_20);
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = t_6.f_0.f_1.clone();
t_24 = k_std_set_union_60885a0e_u(t_22, t_5.f_1, t_23);
t_25 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_27 = t_6.f_0.f_2.clone();
t_28 = k_std_set_union_d34b2283_u(t_26, t_27, t_6.f_4);
t_29 = k_std_set_union_d34b2283_u(t_25, t_5.f_2, t_28);
t_30 = t_6.f_0.f_2;
t_31 = k_std_set_elements_1e0e2f82(t_30);
t_32 = t_5.f_3;
t_34 = 0u64;
t_35 = (t_31.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.evolution.Touch.of");
let mut t_33: Tstrata_kernel_dependencies_DependentId;
let mut t_37: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_38: Tstd_Option_4c40ffcd;
let mut r_44: Tstd_Set_bdc8c710;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_31[__nm_ix(t_34)].clone();
t_37 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_38 = k_std_map_get_38f59e90_u(t_37, a1.f_0.clone(), t_33);
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_44 = t_32;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
let mut v_39: Tstrata_kernel_dependencies_Reads;
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_41: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_42: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_43: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_41 = k_std_Tuple2_cmp_04ec56b6(t_40);
t_42 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_43 = (&*(t_41))(t_42);
r_44 = k_std_set_union_27ba243d_u(t_43, t_32, v_39.f_1);
}
_ => {
__nm_trap();
}
}
}
t_32 = r_44;
t_34 = (t_34).wrapping_add(1u64);
}
t_5 = Tstrata_kernel_evolution_Touch { f_0: t_21, f_1: t_24, f_2: t_29, f_3: t_32 };
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_u(mut a0: Tstrata_kernel_evolution_Touch, mut a1: Tstrata_kernel_evolution_Touch) -> u8 {
let mut t_0: Big;
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_4: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_5: Tstd_Set_bdc8c710;
let mut t_6: Big;
let mut t_7: u8;
let mut r_52: u8;
t_0 = Big::S(0i64);
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_Tuple2_cmp_04ec56b6(t_1);
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = (&*(t_2))(t_3);
t_5 = k_std_set_inter_84826825_u(t_4, a0.f_0.clone(), a1.f_0.clone());
t_6 = k_std_set_size_5167944a(t_5);
t_7 = __nm_blt(t_0, t_6);
if (t_7) != 0 {
r_52 = 1u8;
} else {
let mut t_8: Big;
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_10: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_13: Tstd_Set_bdc8c710;
let mut t_14: Big;
let mut t_15: u8;
let mut r_51: u8;
t_8 = Big::S(0i64);
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = k_std_Tuple2_cmp_04ec56b6(t_9);
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = (&*(t_10))(t_11);
t_13 = k_std_set_inter_84826825_u(t_12, a0.f_0.clone(), a1.f_3);
t_14 = k_std_set_size_5167944a(t_13);
t_15 = __nm_blt(t_8, t_14);
if (t_15) != 0 {
r_51 = 1u8;
} else {
let mut t_16: Big;
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_18: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_21: Tstd_Set_bdc8c710;
let mut t_22: Big;
let mut t_23: u8;
let mut r_50: u8;
t_16 = Big::S(0i64);
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = k_std_Tuple2_cmp_04ec56b6(t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_20 = (&*(t_18))(t_19);
t_21 = k_std_set_inter_84826825_u(t_20, a0.f_3, a1.f_0.clone());
t_22 = k_std_set_size_5167944a(t_21);
t_23 = __nm_blt(t_16, t_22);
if (t_23) != 0 {
r_50 = 1u8;
} else {
let mut t_24: Big;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_26: Tstd_Set_ea0251ef;
let mut t_27: Big;
let mut t_28: u8;
let mut r_49: u8;
t_24 = Big::S(0i64);
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_set_inter_dbadedf4_u(t_25, a0.f_1.clone(), a1.f_1.clone());
t_27 = k_std_set_size_6b6855a1(t_26);
t_28 = __nm_blt(t_24, t_27);
if (t_28) != 0 {
r_49 = 1u8;
} else {
let mut t_29: Big;
let mut t_30: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_31: Tstd_Set_af8caed9;
let mut t_32: Big;
let mut t_33: u8;
let mut r_48: u8;
t_29 = Big::S(0i64);
t_30 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_31 = k_std_set_inter_0cc153b5_u(t_30, a0.f_2, a1.f_2);
t_32 = k_std_set_size_103f45ab(t_31);
t_33 = __nm_blt(t_29, t_32);
if (t_33) != 0 {
r_48 = 1u8;
} else {
let mut t_37: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>;
let mut t_38: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_39: u8;
let mut r_47: u8;
t_37 = { let __c0 = a0.f_1; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_u_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_38 = k_std_set_elements_e635f88a(a1.f_0);
t_39 = k_std_array_any_d95f9cce_u(t_37, t_38);
if (t_39) != 0 {
r_47 = 1u8;
} else {
let mut t_43: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>;
let mut t_44: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_45: u8;
let mut r_46: u8;
t_43 = { let __c0 = a1.f_1; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_u_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_44 = k_std_set_elements_e635f88a(a0.f_0);
t_45 = k_std_array_any_d95f9cce_u(t_43, t_44);
if (t_45) != 0 {
r_46 = 1u8;
} else {
r_46 = 0u8;
}
r_47 = r_46;
}
r_48 = r_47;
}
r_49 = r_48;
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
return r_52;
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_u_l_34(mut cp_36: Tstd_Set_ea0251ef, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_35, cp_36, a0.f_0);
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_u_l_40(mut cp_42: Tstd_Set_ea0251ef, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_41, cp_42, a0.f_0);
}

pub fn k_strata_kernel_evolution_apply_all_bebcbee5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_8f3e5139 {
let mut t_0: Tstrata_types_Result_8f3e5139;
let mut t_1: Tstrata_types_Result_8f3e5139;
let mut t_3: u64;
let mut t_4: u64;
t_0 = Tstrata_types_Result_8f3e5139 { v: Arc::new(__nm_Tstrata_types_Result_8f3e5139::C0(a0)) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.evolution.apply_all");
let mut t_2: Tstrata_types_SchemaChange;
let mut r_12: Tstrata_types_Result_8f3e5139;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8f3e5139::C0(__f0) => {
let mut v_6: Tstrata_types_TenantSchema;
let mut t_7: Tstd_Tuple2_19b4253f;
let mut r_10: Tstrata_types_Result_8f3e5139;
v_6 = __f0.clone();
t_7 = k_strata_kernel_transition_apply_change_fec3a354_u(v_6, t_2);
{ let __nm_s = t_7.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_10 = Tstrata_types_Result_8f3e5139 { v: Arc::new(__nm_Tstrata_types_Result_8f3e5139::C0(t_7.f_1)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_9: Arc<String>;
v_9 = __f0;
r_10 = Tstrata_types_Result_8f3e5139 { v: Arc::new(__nm_Tstrata_types_Result_8f3e5139::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Result_8f3e5139::C1(__f0) => {
r_12 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_12;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_evolution_assess_on_133d72a0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_c073088e {
let mut t_0: Tstrata_types_Result_8f3e5139;
let mut r_18: Tstrata_types_Result_c073088e;
t_0 = k_strata_kernel_evolution_apply_all_bebcbee5_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8f3e5139::C0(__f0) => {
let mut v_1: Tstrata_types_TenantSchema;
let mut x_2: Arc<Vec<Arc<String>>>;
let mut x_3: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_16: Tstrata_types_Result_c073088e;
v_1 = __f0;
x_2 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(v_1.clone());
x_3 = k_strata_kernel_transition_assess_changes_d7975aed_u(a0, a1.clone(), v_1.clone());
t_4 = Big::S(0i64);
t_5 = __nm_bofu((((x_2.len() as u64)) as u128));
t_6 = __nm_blt(t_4, t_5);
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Arc<String>;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.assess_on", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_9 = {x_2}[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_16 = Tstrata_types_Result_c073088e { v: Arc::new(__nm_Tstrata_types_Result_c073088e::C1(t_9)) };
} else {
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut r_15: Tstrata_types_Result_c073088e;
t_10 = __nm_bofu((((x_3.len() as u64)) as u128));
t_11 = __nm_bofu(((({a1}.len() as u64)) as u128));
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
let mut t_13: Tstrata_kernel_dependencies_DependencyGraph;
let mut t_14: Tstd_Tuple2_dd4faec6;
t_13 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(v_1);
t_14 = Tstd_Tuple2_dd4faec6 { f_0: x_3, f_1: t_13 };
r_15 = Tstrata_types_Result_c073088e { v: Arc::new(__nm_Tstrata_types_Result_c073088e::C0(t_14)) };
} else {
r_15 = k_strata_kernel_evolution_assess_on_133d72a0_u_kdb58db18();
}
r_16 = r_15;
}
r_18 = r_16;
}
__nm_Tstrata_types_Result_8f3e5139::C1(__f0) => {
let mut v_17: Arc<String>;
v_17 = __f0;
r_18 = Tstrata_types_Result_c073088e { v: Arc::new(__nm_Tstrata_types_Result_c073088e::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

fn k_strata_kernel_evolution_assess_on_133d72a0_u_kdb58db18__nm_init() -> Tstrata_types_Result_c073088e {
return Tstrata_types_Result_c073088e { v: Arc::new(__nm_Tstrata_types_Result_c073088e::C1(Arc::new(String::from("a change does not apply")))) };
}

pub fn k_strata_kernel_evolution_assess_on_133d72a0_u_kdb58db18() -> Tstrata_types_Result_c073088e { __nm_konst(15108781877401057241u64, "k_strata_kernel_evolution_assess_on_133d72a0_u_kdb58db18", k_strata_kernel_evolution_assess_on_133d72a0_u_kdb58db18__nm_init) }

pub fn k_strata_kernel_evolution_footprints_6ec2ac2e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_Footprint>>;
let mut t_1: Tstd_Tuple3_dba5dd4e;
let mut t_2: Tstd_Tuple3_dba5dd4e;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_evolution_footprints_6ec2ac2e_u_kb19d9a75();
t_1 = Tstd_Tuple3_dba5dd4e { f_0: a0, f_1: t_0, f_2: 0u8 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.evolution.footprints");
let mut t_3: Tstrata_types_SchemaChange;
let mut r_13: Tstd_Tuple3_dba5dd4e;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
if (t_2.f_2.clone()) != 0 {
r_13 = t_2;
} else {
let mut x_7: Tstrata_kernel_dependencies_Footprint;
let mut x_8: Tstd_Tuple2_19b4253f;
let mut t_9: Arc<Vec<Tstrata_kernel_dependencies_Footprint>>;
let mut r_12: u8;
x_7 = k_strata_kernel_dependencies_footprint_f71459f1_u(t_3.clone(), t_2.f_0.clone());
x_8 = k_strata_kernel_transition_apply_change_fec3a354_u(t_2.f_0, t_3);
t_9 = { let mut __t = t_2.f_1; let __v = x_7; __nm_push("strata.kernel.evolution.footprints", &mut __t, __v); __t };
{ let __nm_s = x_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_12 = 0u8;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
r_12 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = Tstd_Tuple3_dba5dd4e { f_0: x_8.f_1, f_1: t_9, f_2: r_12 };
}
t_2 = r_13;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_1;
}

fn k_strata_kernel_evolution_footprints_6ec2ac2e_u_kb19d9a75__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_Footprint>::new());
}

pub fn k_strata_kernel_evolution_footprints_6ec2ac2e_u_kb19d9a75() -> Arc<Vec<Tstrata_kernel_dependencies_Footprint>> { __nm_konst(14363889698818909509u64, "k_strata_kernel_evolution_footprints_6ec2ac2e_u_kb19d9a75", k_strata_kernel_evolution_footprints_6ec2ac2e_u_kb19d9a75__nm_init) }

pub fn k_strata_kernel_evolution_has_left_inverse_06eba880(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut r_92: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
r_92 = 1u8;
}
_ => {
r_92 = 0u8;
}
}
}
return r_92;
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee {
let mut t_0: Tstd_Map_e50d5185;
let mut t_1: Arc<Vec<Tstd_Tuple2_d518395d>>;
let mut t_2: Tstrata_types_Result_bf4937ee;
let mut t_3: Tstrata_types_Result_bf4937ee;
let mut t_5: u64;
let mut t_6: u64;
t_0 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(a0.clone(), a1.clone());
t_1 = k_std_map_entries_ef1a3783(t_0);
t_2 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(a2.clone())) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.evolution.project_record");
let mut t_4: Tstd_Tuple2_d518395d;
let mut r_90: Tstrata_types_Result_bf4937ee;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf4937ee::C0(__f0) => {
let mut v_8: Tstrata_types_Record;
let mut t_9: Tstrata_types_ObjectTypeId;
let mut t_10: u8;
let mut t_11: u8;
let mut r_88: Tstrata_types_Result_bf4937ee;
v_8 = __f0.clone();
t_9 = t_4.f_0.f_0.clone();
t_10 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_9, a2.f_1.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
r_88 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_8)) };
} else {
let mut t_12: u64;
let mut t_13: Big;
let mut t_14: u64;
let mut t_15: Big;
let mut t_16: Big;
let mut t_22: Arc<dyn Fn(Big) -> Big>;
let mut t_23: Arc<Vec<Big>>;
let mut t_24: Tstrata_types_FieldId;
let mut t_25: Tstrata_types_Value;
let mut t_26: Tstrata_types_Result_fb6d630f;
let mut t_27: Tstrata_types_Result_fb6d630f;
let mut t_29: u64;
let mut t_30: u64;
let mut r_87: Tstrata_types_Result_bf4937ee;
t_12 = t_4.f_1.f_1.clone();
t_13 = __nm_bofu(((t_12) as u128));
t_14 = t_4.f_1.f_0.clone();
t_15 = __nm_bofu(((t_14) as u128));
t_16 = __nm_bsub(t_13, t_15);
t_22 = { let __c0 = t_4.f_1.f_1; (Arc::new(move |_a0: Big| -> Big { k_strata_kernel_evolution_project_record_2a5c76da_u_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_23 = k_std_array_tabulate_29d1614a_u(t_16, t_22);
t_24 = t_4.f_0.f_1.clone();
t_25 = k_strata_kernel_state_Record_get_4ef205d7_u(a2.clone(), t_24);
t_26 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_25)) };
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_23.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.evolution.project_record");
let mut t_28: Big;
let mut r_78: Tstrata_types_Result_fb6d630f;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_23[__nm_ix(t_29)].clone();
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_32: Tstrata_types_Value;
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_34: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>;
let mut t_38: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>;
let mut t_39: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>;
let mut t_40: Tstrata_types_ObjectTypeId;
let mut t_41: Tstrata_types_FieldId;
let mut t_42: Tstd_Tuple2_8f02d251;
let mut t_43: u64;
let mut t_44: Tstd_Tuple2_8c5ecf16;
let mut t_45: Tstd_Option_598fb299;
let mut r_76: Tstrata_types_Result_fb6d630f;
v_32 = __f0;
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = k_std_Tuple2_cmp_04ec56b6(t_33);
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = (&*(t_34))(t_35);
t_37 = k_std_Tuple2_cmp_9a099497(t_36);
t_38 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_39 = (&*(t_37))(t_38);
t_40 = t_4.f_0.f_0.clone();
t_41 = t_4.f_0.f_1.clone();
t_42 = Tstd_Tuple2_8f02d251 { f_0: t_40, f_1: t_41 };
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_28.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.project_record", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_43 = ((__nm_btos(t_28.clone())) as u64);
t_44 = Tstd_Tuple2_8c5ecf16 { f_0: t_42, f_1: t_43 };
t_45 = k_std_map_get_c5c3c554_u(t_39, a0.f_2.clone(), t_44);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Tstrata_types_ObjectTypeId;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Tstrata_types_FieldId;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_46 = k_strata_kernel_dependencies_DependentId_d_e324a192(a1.clone());
t_47 = k_strata_kernel_evolution_project_record_2a5c76da_u_k34d729ae();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = t_4.f_0.f_0.clone();
t_50 = __nm_cat(t_48, &*{t_49.f_0});
t_51 = k_strata_kernel_evolution_project_record_2a5c76da_u_kd1fd835b();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = t_4.f_0.f_1.clone();
t_54 = __nm_cat(t_52, &*{t_53.f_0});
t_55 = k_strata_kernel_evolution_project_record_2a5c76da_u_kd9ea7f49();
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = __nm_bdec(t_28);
t_58 = __nm_cat(t_56, &*{t_57});
r_76 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_58)) };
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
let mut v_59: Tstrata_kernel_evolution_Projection;
let mut r_63: u8;
let mut r_75: Tstrata_types_Result_fb6d630f;
v_59 = __f0;
{ let __nm_s = v_59.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_63 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_60: Tstrata_types_Timestamp;
let mut t_61: Tstd_Ordering;
let mut r_62: u8;
v_60 = __f0;
t_61 = k_strata_types_Timestamp_cmp_e930263a_u(v_60, a3.clone());
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_62 = 0u8;
}
_ => {
r_62 = 1u8;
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
if (r_63) != 0 {
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_ObjectTypeId;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Tstrata_types_FieldId;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
t_64 = k_strata_kernel_dependencies_DependentId_d_e324a192(a1.clone());
t_65 = k_strata_kernel_evolution_project_record_2a5c76da_u_k6fe46d40();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = t_4.f_0.f_0.clone();
t_68 = __nm_cat(t_66, &*{t_67.f_0});
t_69 = k_strata_kernel_evolution_project_record_2a5c76da_u_kd1fd835b();
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = t_4.f_0.f_1.clone();
t_72 = __nm_cat(t_70, &*{t_71.f_0});
t_73 = k_strata_kernel_evolution_project_record_2a5c76da_u_ka36c8e62();
t_74 = __nm_cat(t_72, &*{t_73});
r_75 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_74)) };
} else {
r_75 = k_strata_kernel_evolution_recode_6acddfe3_u(v_59.f_1, v_32, a3.clone());
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_78 = r_76;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
t_27 = r_78;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_79: Tstrata_types_Value;
let mut t_80: u8;
let mut r_85: Tstrata_types_Result_bf4937ee;
v_79 = __f0;
t_80 = k_strata_kernel_types_Value_is_null_1f043704(v_79.clone());
if (t_80) != 0 {
r_85 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_8)) };
} else {
let mut t_81: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_82: Tstrata_types_FieldId;
let mut t_83: Tstd_Map_53439446;
let mut t_84: Tstrata_types_Record;
t_81 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_82 = t_4.f_0.f_1;
t_83 = k_std_map_insert_a112722b_u(t_81, v_8.f_6, t_82, v_79);
t_84 = Tstrata_types_Record { f_0: v_8.f_0, f_1: v_8.f_1, f_2: v_8.f_2, f_3: v_8.f_3, f_4: v_8.f_4, f_5: v_8.f_5, f_6: t_83 };
r_85 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(t_84)) };
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_86: Arc<String>;
v_86 = __f0;
r_87 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C1(v_86)) };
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
__nm_Tstrata_types_Result_bf4937ee::C1(__f0) => {
r_90 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_90;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_evolution_project_record_2a5c76da_u_k34d729ae__nm_init() -> Arc<String> {
return Arc::new(String::from(": no projection of "));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u_k34d729ae() -> Arc<String> { __nm_konst(14383903845727724069u64, "k_strata_kernel_evolution_project_record_2a5c76da_u_k34d729ae", k_strata_kernel_evolution_project_record_2a5c76da_u_k34d729ae__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_u_k6fe46d40__nm_init() -> Arc<String> {
return Arc::new(String::from(": the deprecation window of "));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u_k6fe46d40() -> Arc<String> { __nm_konst(148297382279049493u64, "k_strata_kernel_evolution_project_record_2a5c76da_u_k6fe46d40", k_strata_kernel_evolution_project_record_2a5c76da_u_k6fe46d40__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_u_ka36c8e62__nm_init() -> Arc<String> {
return Arc::new(String::from(" closed; the dependent is refused (MIG-598)"));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u_ka36c8e62() -> Arc<String> { __nm_konst(12502720450576014765u64, "k_strata_kernel_evolution_project_record_2a5c76da_u_ka36c8e62", k_strata_kernel_evolution_project_record_2a5c76da_u_ka36c8e62__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_u_kd1fd835b__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u_kd1fd835b() -> Arc<String> { __nm_konst(10447700902767669135u64, "k_strata_kernel_evolution_project_record_2a5c76da_u_kd1fd835b", k_strata_kernel_evolution_project_record_2a5c76da_u_kd1fd835b__nm_init) }

fn k_strata_kernel_evolution_project_record_2a5c76da_u_kd9ea7f49__nm_init() -> Arc<String> {
return Arc::new(String::from(" to version "));
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u_kd9ea7f49() -> Arc<String> { __nm_konst(6954668658692029351u64, "k_strata_kernel_evolution_project_record_2a5c76da_u_kd9ea7f49", k_strata_kernel_evolution_project_record_2a5c76da_u_kd9ea7f49__nm_init) }

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u_l_17(mut cp_18: u64, mut a0: Big) -> Big {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Big;
t_19 = __nm_bofu(((cp_18) as u128));
t_20 = Big::S(1i64);
t_21 = __nm_bsub(t_19, t_20);
return __nm_bsub(t_21, a0);
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema, mut a3: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase {
let mut x_0: Tstrata_types_Result_c073088e;
let mut x_1: Tstrata_types_Result_c073088e;
let mut x_2: Tstrata_types_Result_c073088e;
let mut r_11: u8;
let mut x_12: u8;
let mut r_34: Tstrata_kernel_evolution_Rebase;
x_0 = k_strata_kernel_evolution_assess_on_133d72a0_u(a0.clone(), a3.clone());
x_1 = k_strata_kernel_evolution_assess_on_133d72a0_u(a0, a1);
x_2 = k_strata_kernel_evolution_assess_on_133d72a0_u(a2, a3);
{ let __nm_s = x_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
let mut v_3: Tstd_Tuple2_dd4faec6;
let mut r_9: u8;
v_3 = __f0.clone();
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
let mut v_4: Tstd_Tuple2_dd4faec6;
let mut t_5: Tstrata_kernel_evolution_Touch;
let mut t_6: Tstrata_kernel_evolution_Touch;
let mut t_7: u8;
v_4 = __f0;
t_5 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(v_3.f_0, v_3.f_1);
t_6 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(v_4.f_0, v_4.f_1);
t_7 = k_strata_kernel_evolution_Touch_overlaps_546de260_u(t_5, t_6);
r_9 = ((t_7) ^ (1u8));
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_11 = r_9;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
r_11 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
let mut v_13: Tstd_Tuple2_dd4faec6;
let mut r_23: Tstrata_kernel_evolution_Rebase;
v_13 = __f0.clone();
if (x_12) != 0 {
r_23 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C0(v_13.f_0)) };
} else {
let mut r_16: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>;
let mut r_19: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>;
let mut r_22: Tstd_Option_ac72a09a;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
let mut v_14: Tstd_Tuple2_dd4faec6;
v_14 = __f0;
r_16 = v_14.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
r_16 = k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
let mut v_17: Tstd_Tuple2_dd4faec6;
v_17 = __f0.clone();
r_19 = v_17.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
r_19 = k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
r_22 = k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
let mut v_21: Arc<String>;
v_21 = __f0;
r_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C1(r_16, r_19, r_22)) };
}
r_34 = r_23;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
let mut r_27: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>;
let mut r_30: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>;
let mut r_33: Tstd_Option_ac72a09a;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
let mut v_25: Tstd_Tuple2_dd4faec6;
v_25 = __f0;
r_27 = v_25.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
r_27 = k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
let mut v_28: Tstd_Tuple2_dd4faec6;
v_28 = __f0.clone();
r_30 = v_28.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
r_30 = k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
r_33 = k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
let mut v_32: Arc<String>;
v_32 = __f0;
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_32)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C1(r_27, r_30, r_33)) };
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

fn k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74() -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> { __nm_konst(16724548918741427667u64, "k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74", k_strata_kernel_evolution_rebase_f0bb5111_u_ke2d11b74__nm_init) }

fn k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3() -> Tstd_Option_ac72a09a { __nm_konst(3033994112171919689u64, "k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3", k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3__nm_init) }

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstd_Tuple2_8f02d251, mut a3: u64, mut a4: Arc<Vec<Tstrata_types_Value>>, mut a5: Tstrata_types_Timestamp) -> Tstd_Tuple2_9a28deb4 {
let mut x_0: u64;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut x_5: Arc<String>;
let mut t_6: u8;
let mut t_7: u8;
let mut r_142: Tstd_Tuple2_9a28deb4;
x_0 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(a0.clone(), a2.clone());
t_1 = a2.f_0.f_0.clone();
t_2 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke685004c();
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = a2.f_1.f_0.clone();
x_5 = __nm_cat(t_3, &*{t_4});
t_6 = (((a3) < (x_0)) as u8);
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Big;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_Result_6525f067;
t_8 = k_strata_kernel_evolution_switch_back_fc89d129_u_keed40c3d();
t_9 = __nm_cat(x_5, &*{t_8});
t_10 = __nm_bofu(((x_0) as u128));
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = k_strata_kernel_evolution_switch_back_fc89d129_u_k7b14c4ea();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_14)) };
r_142 = Tstd_Tuple2_9a28deb4 { f_0: t_15, f_1: a0 };
} else {
r_142 = k_strata_kernel_evolution_switch_back_fc89d129_u_o0(a4, x_0, a3, a2, a0, x_5, a5, a1);
}
return r_142;
}

fn k_strata_kernel_evolution_switch_back_fc89d129_u_k78bae54a__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_k78bae54a() -> Arc<String> { __nm_konst(14378157478373309986u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_k78bae54a", k_strata_kernel_evolution_switch_back_fc89d129_u_k78bae54a__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_k792114c8__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_k792114c8() -> Arc<String> { __nm_konst(5673408497395300973u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_k792114c8", k_strata_kernel_evolution_switch_back_fc89d129_u_k792114c8__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_k7b14c4ea__nm_init() -> Arc<String> {
return Arc::new(String::from("; nothing to switch back to"));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_k7b14c4ea() -> Arc<String> { __nm_konst(2763189316424819188u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_k7b14c4ea", k_strata_kernel_evolution_switch_back_fc89d129_u_k7b14c4ea__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_k7d019fb3__nm_init() -> Arc<String> {
return Arc::new(String::from(" reads as "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_k7d019fb3() -> Arc<String> { __nm_konst(684364402757926291u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_k7d019fb3", k_strata_kernel_evolution_switch_back_fc89d129_u_k7d019fb3__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_kd7a9ca83__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not it; the switch back would lose data (MIG-607)"));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_kd7a9ca83() -> Arc<String> { __nm_konst(5253238017683748218u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_kd7a9ca83", k_strata_kernel_evolution_switch_back_fc89d129_u_kd7a9ca83__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d() -> Tstrata_types_Result_6525f067 { __nm_konst(11430905777183822239u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d", k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_ke685004c__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_ke685004c() -> Arc<String> { __nm_konst(4398688108070151404u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_ke685004c", k_strata_kernel_evolution_switch_back_fc89d129_u_ke685004c__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_kee961a72__nm_init() -> Arc<String> {
return Arc::new(String::from("no projection of "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_kee961a72() -> Arc<String> { __nm_konst(8548873118171246951u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_kee961a72", k_strata_kernel_evolution_switch_back_fc89d129_u_kee961a72__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_keed40c3d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is at version "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_keed40c3d() -> Arc<String> { __nm_konst(2099402832726624023u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_keed40c3d", k_strata_kernel_evolution_switch_back_fc89d129_u_keed40c3d__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_keefb89a8__nm_init() -> Arc<String> {
return Arc::new(String::from(" in version "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_keefb89a8() -> Arc<String> { __nm_konst(11762189722983721472u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_keefb89a8", k_strata_kernel_evolution_switch_back_fc89d129_u_keefb89a8__nm_init) }

fn k_strata_kernel_evolution_switch_back_fc89d129_u_kf48d7875__nm_init() -> Arc<String> {
return Arc::new(String::from(" to version "));
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_kf48d7875() -> Arc<String> { __nm_konst(5651243788976556412u64, "k_strata_kernel_evolution_switch_back_fc89d129_u_kf48d7875", k_strata_kernel_evolution_switch_back_fc89d129_u_kf48d7875__nm_init) }

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_o0(mut a4: Arc<Vec<Tstrata_types_Value>>, mut x_0: u64, mut a3: u64, mut a2: Tstd_Tuple2_8f02d251, mut a0: Tstrata_kernel_evolution_PinBook, mut x_5: Arc<String>, mut a5: Tstrata_types_Timestamp, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Tuple2_9a28deb4 {
let mut t_16: Tstrata_types_Result_6525f067;
let mut t_17: Tstrata_types_Result_6525f067;
let mut t_19: u64;
let mut t_20: u64;
let mut r_141: Tstd_Tuple2_9a28deb4;
let mut r_142: Tstd_Tuple2_9a28deb4;
t_16 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d();
t_17 = t_16;
t_19 = 0u64;
t_20 = (a4.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.evolution.switch_back");
let mut t_18: Tstrata_types_Value;
let mut r_125: Tstrata_types_Result_6525f067;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = a4[__nm_ix(t_19)].clone();
{ let __nm_s = t_17.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_125 = k_strata_kernel_evolution_switch_back_fc89d129_u_o1(t_18, x_0, a3, a2.clone(), a0.clone(), x_5.clone(), a5.clone(), a1.clone());
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_125 = t_17;
}
_ => {
__nm_trap();
}
}
}
t_17 = r_125;
t_19 = (t_19).wrapping_add(1u64);
}
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_141 = k_strata_kernel_evolution_switch_back_fc89d129_u_o3(a0, a1, a2, a3);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_139: Arc<String>;
let mut t_140: Tstrata_types_Result_6525f067;
v_139 = __f0;
t_140 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_139)) };
r_141 = Tstd_Tuple2_9a28deb4 { f_0: t_140, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_141;
return r_142;
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_o1(mut t_18: Tstrata_types_Value, mut x_0: u64, mut a3: u64, mut a2: Tstd_Tuple2_8f02d251, mut a0: Tstrata_kernel_evolution_PinBook, mut x_5: Arc<String>, mut a5: Tstrata_types_Timestamp, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstrata_types_Result_6525f067 {
let mut r_29: u8;
let mut r_123: Tstrata_types_Result_6525f067;
let mut r_125: Tstrata_types_Result_6525f067;
{ let __nm_s = t_18.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_29 = 1u8;
}
_ => {
r_29 = 0u8;
}
}
}
if (r_29) != 0 {
r_123 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d();
} else {
r_123 = k_strata_kernel_evolution_switch_back_fc89d129_u_o2(x_0, a3, t_18, a2, a0, x_5, a5, a1);
}
r_125 = r_123;
return r_125;
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_o2(mut x_0: u64, mut a3: u64, mut t_18: Tstrata_types_Value, mut a2: Tstd_Tuple2_8f02d251, mut a0: Tstrata_kernel_evolution_PinBook, mut x_5: Arc<String>, mut a5: Tstrata_types_Timestamp, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstrata_types_Result_6525f067 {
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Arc<Vec<Big>>;
let mut t_35: Tstrata_types_Result_fb6d630f;
let mut t_36: Tstrata_types_Result_fb6d630f;
let mut t_38: u64;
let mut t_39: u64;
let mut r_122: Tstrata_types_Result_6525f067;
let mut r_123: Tstrata_types_Result_6525f067;
t_30 = Big::S(0i64);
t_31 = __nm_bofu(((x_0) as u128));
t_32 = __nm_bofu(((a3) as u128));
t_33 = __nm_bsub(t_31, t_32);
t_34 = k_std_array_range_b5e8a0dd_u(t_30, t_33);
t_35 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_18.clone())) };
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.evolution.switch_back");
let mut t_37: Big;
let mut r_66: Tstrata_types_Result_fb6d630f;
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_34[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_41: Tstrata_types_Value;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Big;
let mut x_46: u64;
let mut x_47: Tstd_Tuple2_8c5ecf16;
let mut t_48: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_49: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>;
let mut t_53: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>;
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>;
let mut t_55: Tstd_Option_598fb299;
let mut r_64: Tstrata_types_Result_fb6d630f;
v_41 = __f0.clone();
t_42 = __nm_bofu(((x_0) as u128));
t_43 = Big::S(1i64);
t_44 = __nm_bsub(t_42, t_43);
t_45 = __nm_bsub(t_44, t_37);
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_45.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.switch_back", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_46 = ((__nm_btos(t_45)) as u64);
x_47 = Tstd_Tuple2_8c5ecf16 { f_0: a2.clone(), f_1: x_46 };
t_48 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_49 = k_std_Tuple2_cmp_04ec56b6(t_48);
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = (&*(t_49))(t_50);
t_52 = k_std_Tuple2_cmp_9a099497(t_51);
t_53 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_54 = (&*(t_52))(t_53);
t_55 = k_std_map_get_c5c3c554_u(t_54, a0.f_2.clone(), x_47);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Big;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
t_56 = k_strata_kernel_evolution_switch_back_fc89d129_u_kee961a72();
t_57 = __nm_cat(t_56, &*{x_5.clone()});
t_58 = k_strata_kernel_evolution_switch_back_fc89d129_u_kf48d7875();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = __nm_bofu(((x_46) as u128));
t_61 = __nm_bdec(t_60);
t_62 = __nm_cat(t_59, &*{t_61});
r_64 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_62)) };
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
let mut v_63: Tstrata_kernel_evolution_Projection;
v_63 = __f0;
r_64 = k_strata_kernel_evolution_recode_6acddfe3_u(v_63.f_1, v_41, a5.clone());
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
r_66 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_66;
t_38 = (t_38).wrapping_add(1u64);
}
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_67: Tstrata_types_Value;
let mut t_68: Big;
let mut t_69: Big;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Arc<Vec<Big>>;
let mut t_73: Tstrata_types_Result_fb6d630f;
let mut t_74: Tstrata_types_Result_fb6d630f;
let mut t_76: u64;
let mut t_77: u64;
let mut r_120: Tstrata_types_Result_6525f067;
v_67 = __f0;
t_68 = Big::S(0i64);
t_69 = __nm_bofu(((x_0) as u128));
t_70 = __nm_bofu(((a3) as u128));
t_71 = __nm_bsub(t_69, t_70);
t_72 = k_std_array_range_b5e8a0dd_u(t_68, t_71);
t_73 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_67.clone())) };
t_74 = t_73;
t_76 = 0u64;
t_77 = (t_72.len() as u64);
'l_L_78: loop {
__nm_tick("strata.kernel.evolution.switch_back");
let mut t_75: Big;
let mut r_96: Tstrata_types_Result_fb6d630f;
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
t_75 = t_72[__nm_ix(t_76)].clone();
{ let __nm_s = t_74.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_79: Tstrata_types_Value;
let mut t_80: Big;
let mut t_81: Big;
let mut x_82: u64;
let mut x_83: Tstd_Tuple2_8c5ecf16;
let mut t_84: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_85: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_86: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_87: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_88: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>;
let mut t_89: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>;
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>;
let mut t_91: Tstd_Option_598fb299;
let mut r_94: Tstrata_types_Result_fb6d630f;
v_79 = __f0.clone();
t_80 = __nm_bofu(((a3) as u128));
t_81 = __nm_badd(t_80, t_75);
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_81.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.switch_back", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_82 = ((__nm_btos(t_81)) as u64);
x_83 = Tstd_Tuple2_8c5ecf16 { f_0: a2.clone(), f_1: x_82 };
t_84 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_85 = k_std_Tuple2_cmp_04ec56b6(t_84);
t_86 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_87 = (&*(t_85))(t_86);
t_88 = k_std_Tuple2_cmp_9a099497(t_87);
t_89 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_90 = (&*(t_88))(t_89);
t_91 = k_std_map_get_c5c3c554_u(t_90, a0.f_2.clone(), x_83);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
let mut r_92: Tstrata_types_Result_fb6d630f;
__nm_fail("strata.kernel.evolution.switch_back", &*{Arc::new(String::from("projection missing although the backward pass found it"))});
r_94 = r_92;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
let mut v_93: Tstrata_kernel_evolution_Projection;
v_93 = __f0;
r_94 = k_strata_kernel_evolution_recode_6acddfe3_u(v_93.f_0, v_79, a5.clone());
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
r_96 = t_74;
}
_ => {
__nm_trap();
}
}
}
t_74 = r_96;
t_76 = (t_76).wrapping_add(1u64);
}
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_97: Tstrata_types_Value;
let mut t_98: u8;
let mut r_118: Tstrata_types_Result_6525f067;
v_97 = __f0;
t_98 = k_strata_types_Value_eq_f48447d0_u(v_97, t_18.clone());
if (t_98) != 0 {
r_118 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d();
} else {
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Big;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
t_99 = k_strata_kernel_dependencies_DependentId_d_e324a192(a1);
t_100 = k_strata_kernel_evolution_switch_back_fc89d129_u_k792114c8();
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = k_strata_kernel_debug_types_Value_e585e563(t_18);
t_103 = __nm_cat(t_101, &*{t_102});
t_104 = k_strata_kernel_evolution_switch_back_fc89d129_u_k7d019fb3();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_debug_types_Value_e585e563(v_67);
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_evolution_switch_back_fc89d129_u_keefb89a8();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = __nm_bofu(((a3) as u128));
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(t_109, &*{t_111});
t_113 = k_strata_kernel_evolution_switch_back_fc89d129_u_k78bae54a();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = __nm_cat(t_114, &*{x_5});
t_116 = k_strata_kernel_evolution_switch_back_fc89d129_u_kd7a9ca83();
t_117 = __nm_cat(t_115, &*{t_116});
r_118 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_117)) };
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_121: Arc<String>;
v_121 = __f0;
r_122 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_evolution_switch_back_fc89d129_u_o3(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstd_Tuple2_8f02d251, mut a3: u64) -> Tstd_Tuple2_9a28deb4 {
let mut t_127: Tstrata_types_Result_6525f067;
let mut t_128: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_129: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_130: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_131: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_132: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_133: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_134: Tstd_Map_59c400e5;
let mut t_135: Tstd_Map_59c400e5;
let mut t_136: Tstd_Map_59c400e5;
let mut t_137: Tstd_Map_3fb0a56e;
let mut t_138: Tstrata_kernel_evolution_PinBook;
let mut r_141: Tstd_Tuple2_9a28deb4;
t_127 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d();
t_128 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_129 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_130 = k_std_Tuple2_cmp_04ec56b6(t_129);
t_131 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_132 = (&*(t_130))(t_131);
t_133 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_134 = k_std_map_empty_8547e1e9();
t_135 = k_std_map_get_or_543c7d50_u(t_133, a0.f_1.clone(), a1.clone(), t_134);
t_136 = k_std_map_insert_34d28360_u(t_132, t_135, a2, a3);
t_137 = k_std_map_insert_e3fee5f9_u(t_128, a0.f_1, a1, t_136);
t_138 = Tstrata_kernel_evolution_PinBook { f_0: a0.f_0, f_1: t_137, f_2: a0.f_2 };
r_141 = Tstd_Tuple2_9a28deb4 { f_0: t_127, f_1: t_138 };
return r_141;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a6: u64, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Option_8d0e0e39;
let mut r_3: Tstd_Option_e85340a8;
let mut x_4: Tstd_Option_e85340a8;
let mut r_315: Tstrata_types_Result_738e0f60;
t_0 = a1.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_3 = k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_1: Tstd_Map_1df81b76;
let mut t_2: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_6b3d96d6_u(t_2, v_1, a4.clone());
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e85340a8::C0 => {
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_DomainError;
t_5 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_6 = k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2();
t_7 = k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45();
t_8 = k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3();
t_9 = __nm_cat(t_8, &*{a4.f_0});
t_10 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_5, t_6, t_7, t_9);
r_315 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
let mut v_11: Tstrata_types_HeldOperation;
v_11 = __f0;
r_315 = k_strata_kernel_holds_decide_2123c8c5_u_o0(a2, v_11, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
__nm_trap();
}
}
}
return r_315;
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

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o0(mut a2: Tstrata_types_Context, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut r_314: Tstrata_types_Result_738e0f60;
let mut r_315: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_22: Tstrata_types_PrincipalId;
v_22 = __f0.clone();
r_314 = k_strata_kernel_holds_decide_2123c8c5_u_o1(v_22, a2, v_11, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
let mut t_12: Arc<Vec<Tstrata_types_Check>>;
let mut t_13: Tstrata_types_ErrorKind;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_DomainError;
t_12 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_13 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_14 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_15 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_16 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_12, t_13, t_14, t_15);
r_314 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_16)) };
}
}
}
r_315 = r_314;
return r_315;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o1(mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_23: Tstd_Option_ac72a09a;
let mut r_25: u8;
let mut t_26: Tstd_Option_ac72a09a;
let mut r_28: u8;
let mut r_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut r_313: Tstrata_types_Result_738e0f60;
let mut r_314: Tstrata_types_Result_738e0f60;
t_23 = k_strata_kernel_automation_automation_name_41922c09(v_22.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_25 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_26 = k_strata_kernel_agents_agent_named_60dd6bb0(v_22.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_30 = 1u8;
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
r_30 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_31 = ((r_28) & (r_30));
t_32 = ((r_25) & (t_31));
if (t_32) != 0 {
r_313 = k_strata_kernel_holds_decide_2123c8c5_u_o2(v_22, v_11, a1, a2, a4, a6, a5, a7, a0, a3);
} else {
let mut t_308: Arc<Vec<Tstrata_types_Check>>;
let mut t_309: Tstrata_types_ErrorKind;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Tstrata_types_DomainError;
t_308 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_309 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_310 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_311 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_312 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_308, t_309, t_310, t_311);
r_313 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_312)) };
}
r_314 = r_313;
return r_314;
}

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

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o11(mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut v_11: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_150: Tstrata_kernel_rules_Lookup;
let mut t_151: Tstrata_types_Result_e830d00b;
let mut r_281: Tstrata_types_Result_738e0f60;
let mut r_282: Tstrata_types_Result_738e0f60;
t_150 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2.clone() };
t_151 = k_strata_kernel_holds_input_hash_829adf54_u(t_150, v_11.f_3.clone());
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_152: Arc<String>;
v_152 = __f0;
r_281 = k_strata_kernel_holds_decide_2123c8c5_u_o12(v_152, v_11, a4, x_131, a2, a0, a3, v_22, a7, a1);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_280: Tstrata_types_DomainError;
v_280 = __f0;
r_281 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_280)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
return r_282;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o12(mut v_152: Arc<String>, mut v_11: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState) -> Tstrata_types_Result_738e0f60 {
let mut t_153: u8;
let mut t_154: u8;
let mut r_279: Tstrata_types_Result_738e0f60;
let mut r_281: Tstrata_types_Result_738e0f60;
t_153 = __nm_seq(&*{v_152}, &*{v_11.f_8.clone()});
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
let mut t_155: Tstrata_types_ErrorKind;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Tstrata_types_DomainError;
t_155 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_156 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_157 = k_strata_kernel_holds_decide_2123c8c5_u_k5398562b();
t_158 = k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46();
t_159 = __nm_cat(a4.f_0, &*{t_158});
t_160 = __nm_cat(t_157, &*{t_159});
t_161 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_131, t_155, t_156, t_160);
r_279 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_161)) };
} else {
r_279 = k_strata_kernel_holds_decide_2123c8c5_u_o13(v_11, x_131, a2, a0, a3, v_22, a7, a1, a4);
}
r_281 = r_279;
return r_281;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o13(mut v_11: Tstrata_types_HeldOperation, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId) -> Tstrata_types_Result_738e0f60 {
let mut t_162: Arc<String>;
let mut t_163: Tstrata_types_Check;
let mut x_164: Arc<Vec<Tstrata_types_Check>>;
let mut t_165: Tstrata_types_Principal;
let mut t_166: Tstd_Option_a1cfebd0;
let mut x_167: Tstrata_types_Context;
let mut t_168: Tstrata_types_Intent;
let mut x_169: Tstrata_types_Result_738e0f60;
let mut r_278: Tstrata_types_Result_738e0f60;
let mut r_279: Tstrata_types_Result_738e0f60;
t_162 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_163 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_162, v_11.f_8.clone());
x_164 = { let mut __t = x_131; let __v = t_163; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_165 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_11.f_4.clone())) };
t_166 = k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1();
x_167 = Tstrata_types_Context { f_0: a2.f_0, f_1: t_165, f_2: t_166, f_3: a2.f_3.clone(), f_4: a2.f_4, f_5: a2.f_5, f_6: a2.f_6, f_7: a2.f_7, f_8: a2.f_8, f_9: a2.f_9 };
t_168 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
x_169 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0, t_168, x_167, a3);
{ let __nm_s = x_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_170: Tstrata_types_TransitionResult;
let mut t_171: u64;
let mut t_172: Tstrata_types_HoldState;
let mut t_173: Tstd_Option_1e1b3699;
let mut t_174: Tstd_Option_b2614e51;
let mut x_175: Tstrata_types_HeldOperation;
let mut x_176: Tstrata_types_StateDelta;
let mut x_177: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Arc<Vec<Big>>;
let mut t_181: Tstd_Option_fe180200;
let mut t_182: Tstd_Option_fe180200;
let mut t_184: u64;
let mut t_185: u64;
let mut x_206: Tstd_Option_fe180200;
let mut r_250: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_251: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_252: Tstrata_types_StateDelta;
let mut t_253: Arc<Vec<Tstrata_types_Check>>;
let mut t_254: Tstrata_types_HoldState;
let mut t_255: u64;
let mut t_256: Tstrata_types_Output;
let mut t_257: Tstrata_types_TransitionResult;
v_170 = __f0;
t_171 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_171) < (v_11.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_172 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_173 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_22)) };
t_174 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_175 = Tstrata_types_HeldOperation { f_0: v_11.f_0.clone(), f_1: v_11.f_1, f_2: v_11.f_2, f_3: v_11.f_3, f_4: v_11.f_4, f_5: v_11.f_5, f_6: v_11.f_6, f_7: v_11.f_7, f_8: v_11.f_8, f_9: t_171, f_10: t_172, f_11: t_173, f_12: t_174, f_13: a7, f_14: v_11.f_14 };
x_176 = v_170.f_0;
x_177 = x_176.f_5;
t_178 = Big::S(0i64);
t_179 = __nm_bofu((((x_177.len() as u64)) as u128));
t_180 = k_std_array_range_b5e8a0dd_u(t_178, t_179);
t_181 = k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9();
t_182 = t_181;
t_184 = 0u64;
t_185 = (t_180.len() as u64);
'l_L_186: loop {
__nm_tick("strata.kernel.holds.decide");
let mut t_183: Big;
let mut t_187: Big;
let mut t_188: Tstrata_types_DeltaOp;
let mut r_204: u8;
let mut r_205: Tstd_Option_fe180200;
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_180[__nm_ix(t_184)].clone();
t_187 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(t_183.clone(), Big::S(0i64))) | (__nm_ble(t_187, t_183.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_188 = x_177[__nm_ix(((__nm_btos(t_183.clone())) as u64))].clone();
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
r_204 = 1u8;
}
_ => {
r_204 = 0u8;
}
}
}
if (r_204) != 0 {
r_205 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_183)) };
} else {
r_205 = t_182;
}
t_182 = r_205;
t_184 = (t_184).wrapping_add(1u64);
}
x_206 = t_182;
{ let __nm_s = x_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_207: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_208: Tstd_Option_8d0e0e39;
let mut r_210: Tstd_Map_1df81b76;
let mut t_211: Tstd_Map_1df81b76;
let mut t_212: Tstd_Option_8d0e0e39;
let mut t_213: Tstrata_types_TenantSchema;
let mut t_214: Tstrata_types_DeltaOp;
t_207 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_208 = a1.f_5.f_23.clone();
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_210 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_209: Tstd_Map_1df81b76;
v_209 = __f0;
r_210 = v_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = k_std_map_insert_391452eb_u(t_207, r_210, v_11.f_0.clone(), x_175);
t_212 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_211)) };
t_213 = Tstrata_types_TenantSchema { f_23: t_212, ..a1.f_5 };
t_214 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_213)) };
r_250 = { let mut __t = x_177; let __v = t_214; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_215: Big;
let mut t_216: Big;
let mut t_217: Tstrata_types_DeltaOp;
let mut r_248: Tstrata_types_DeltaOp;
let mut t_249: Big;
v_215 = __f0;
t_216 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_216, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_217 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
{ let __nm_s = t_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_220: Tstrata_types_TenantSchema;
let mut t_221: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut r_223: Tstd_Map_1df81b76;
let mut t_224: Tstd_Map_1df81b76;
let mut t_225: Tstd_Option_8d0e0e39;
let mut t_226: Tstrata_types_TenantSchema;
v_220 = __f0;
t_221 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
{ let __nm_s = v_220.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_223 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_222: Tstd_Map_1df81b76;
v_222 = __f0;
r_223 = v_222;
}
_ => {
__nm_trap();
}
}
}
t_224 = k_std_map_insert_391452eb_u(t_221, r_223, v_11.f_0.clone(), x_175);
t_225 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_224)) };
t_226 = Tstrata_types_TenantSchema { f_0: v_220.f_0, f_1: v_220.f_1, f_2: v_220.f_2, f_3: v_220.f_3, f_4: v_220.f_4, f_5: v_220.f_5, f_6: v_220.f_6, f_7: v_220.f_7, f_8: v_220.f_8, f_9: v_220.f_9, f_10: v_220.f_10, f_11: v_220.f_11, f_12: v_220.f_12, f_13: v_220.f_13, f_14: v_220.f_14, f_15: v_220.f_15, f_16: v_220.f_16, f_17: v_220.f_17, f_18: v_220.f_18, f_19: v_220.f_19, f_20: v_220.f_20, f_21: v_220.f_21, f_22: v_220.f_22, f_23: t_225, f_24: v_220.f_24 };
r_248 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_226)) };
}
_ => {
let mut t_219: Big;
t_219 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_219, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
}
}
t_249 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_249, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_250 = { let mut __t = x_177; let __i = __nm_ix(((__nm_btos(v_215)) as u64)); let __v = r_248; __nm_set("strata.kernel.holds.decide", &mut __t, __i, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_251 = r_250;
t_252 = Tstrata_types_StateDelta { f_0: x_176.f_0, f_1: x_176.f_1, f_2: x_176.f_2, f_3: x_176.f_3, f_4: x_176.f_4, f_5: x_251 };
t_253 = k_std_array_concat_a022c4f7_u(x_164, v_170.f_3);
t_254 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_255 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_255) < (v_11.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_256 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_11.f_0, t_254, t_255)) };
t_257 = Tstrata_types_TransitionResult { f_0: t_252, f_1: v_170.f_1, f_2: v_170.f_2, f_3: t_253, f_4: t_256 };
r_278 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_257)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_258: Tstrata_types_DomainError;
let mut t_259: Tstrata_types_ErrorKind;
let mut t_260: u8;
let mut r_277: Tstrata_types_Result_738e0f60;
v_258 = __f0;
t_259 = k_strata_kernel_holds_decide_2123c8c5_u_k23b35884();
t_260 = k_strata_types_ErrorKind_eq_2f326402_u(v_258.f_0.clone(), t_259);
if (t_260) != 0 {
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_258)) };
} else {
let mut t_261: Tstrata_types_ErrorKind;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Tstrata_types_DomainError;
let mut t_266: Arc<Vec<Tstrata_types_Check>>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut t_271: Arc<String>;
let mut t_272: Arc<String>;
let mut t_273: Arc<String>;
let mut t_274: Tstrata_types_Check;
let mut t_275: Arc<Vec<Tstrata_types_Check>>;
let mut t_276: Tstrata_types_DomainError;
t_261 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_262 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_263 = __nm_cat(t_262, &*{v_258.f_1.clone()});
t_264 = __nm_cat(a4.f_0, &*{t_263});
t_265 = k_strata_kernel_intent_DomainError_new_996df661_u(t_261, t_264);
t_266 = k_std_array_concat_a022c4f7_u(x_164, v_258.f_2);
t_267 = k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe();
t_268 = k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11();
t_269 = v_11.f_4.f_0;
t_270 = k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592();
t_271 = __nm_cat(t_270, &*{v_258.f_1});
t_272 = __nm_cat(t_269, &*{t_271});
t_273 = __nm_cat(t_268, &*{t_272});
t_274 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_267, t_273);
t_275 = { let mut __t = t_266; let __v = t_274; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_276 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_265, t_275);
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_276)) };
}
r_278 = r_277;
}
_ => {
__nm_trap();
}
}
}
r_279 = r_278;
return r_279;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o2(mut v_22: Tstrata_types_PrincipalId, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_33: Arc<Vec<Tstrata_types_Check>>;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_Check;
let mut x_36: Arc<Vec<Tstrata_types_Check>>;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Grant;
let mut t_39: Tstd_Set_1aa56dfa;
let mut t_40: u8;
let mut r_307: Tstrata_types_Result_738e0f60;
let mut r_313: Tstrata_types_Result_738e0f60;
t_33 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_34 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_34, v_22.f_0.clone());
x_36 = { let mut __t = t_33; let __v = t_35; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_37 = v_11.f_2.f_0.clone();
t_38 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_37)) };
t_39 = k_std_set_singleton_448112f6(t_38);
t_40 = k_strata_kernel_rules_holds_any_eacfda35_u(a1.clone(), a2.f_1.clone(), t_39);
if (t_40) != 0 {
r_307 = k_strata_kernel_holds_decide_2123c8c5_u_o3(v_11, x_36, a1, a2, v_22, a4, a6, a5, a7, a0, a3);
} else {
let mut t_298: Tstrata_types_ErrorKind;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Tstrata_types_DomainError;
t_298 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_299 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_300 = k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c();
t_301 = k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52();
t_302 = v_11.f_2.f_0;
t_303 = __nm_cat(t_301, &*{t_302});
t_304 = __nm_cat(a4.f_0, &*{t_303});
t_305 = __nm_cat(t_300, &*{t_304});
t_306 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_36, t_298, t_299, t_305);
r_307 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_306)) };
}
r_313 = r_307;
return r_313;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o3(mut v_11: Tstrata_types_HeldOperation, mut x_36: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut v_22: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_types_Check;
let mut x_44: Arc<Vec<Tstrata_types_Check>>;
let mut t_45: u8;
let mut r_46: Tstd_Option_6699705b;
let mut x_47: Tstd_Option_6699705b;
let mut r_297: Tstrata_types_Result_738e0f60;
let mut r_307: Tstrata_types_Result_738e0f60;
t_41 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_42 = v_11.f_2.f_0.clone();
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_41, t_42);
x_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_45 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_45) != 0 {
r_46 = k_strata_kernel_ledger_transaction_approva_8343325b_u(a2.f_1.clone(), v_11.f_4.clone(), v_11.f_5.clone());
} else {
r_46 = k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_297 = k_strata_kernel_holds_decide_2123c8c5_u_o4(a1, v_11, x_44, v_22, a4, a6, a2, a5, a7, a0, a3);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_294: Tstrata_types_DomainError;
let mut t_295: Arc<Vec<Tstrata_types_Check>>;
let mut t_296: Tstrata_types_DomainError;
v_294 = __f0;
t_295 = k_std_array_concat_a022c4f7_u(x_44, v_294.f_2);
t_296 = Tstrata_types_DomainError { f_0: v_294.f_0, f_1: v_294.f_1, f_2: t_295, f_3: v_294.f_3 };
r_297 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_296)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_297;
return r_307;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o4(mut a1: Tstrata_types_TenantState, mut v_11: Tstrata_types_HeldOperation, mut x_44: Arc<Vec<Tstrata_types_Check>>, mut v_22: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_48: u8;
let mut r_52: Arc<Vec<Tstrata_types_Check>>;
let mut x_53: Arc<Vec<Tstrata_types_Check>>;
let mut t_54: u8;
let mut r_56: u8;
let mut t_57: u8;
let mut r_293: Tstrata_types_Result_738e0f60;
let mut r_297: Tstrata_types_Result_738e0f60;
t_48 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_48) != 0 {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstrata_types_Check;
t_49 = k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c();
t_50 = k_strata_kernel_holds_decide_2123c8c5_u_kd5257847();
t_51 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_49, t_50);
r_52 = { let mut __t = x_44; let __v = t_51; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
} else {
r_52 = x_44;
}
x_53 = r_52;
t_54 = k_strata_types_PrincipalId_eq_f32e258b_u(v_22.clone(), v_11.f_4.clone());
{ let __nm_s = v_11.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_55: Tstrata_types_PrincipalId;
v_55 = __f0.clone();
r_56 = k_strata_types_PrincipalId_eq_f32e258b_u(v_55, v_22.clone());
}
_ => {
__nm_trap();
}
}
}
t_57 = ((t_54) | (r_56));
if (t_57) != 0 {
let mut t_58: Tstrata_types_ErrorKind;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_DomainError;
t_58 = k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58();
t_59 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_60 = k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3();
t_61 = k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e();
t_62 = __nm_cat(a4.f_0, &*{t_61});
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = __nm_cat(v_22.f_0, &*{t_63});
t_65 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_53, t_58, t_59, t_64);
r_293 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_65)) };
} else {
r_293 = k_strata_kernel_holds_decide_2123c8c5_u_o5(v_22, x_53, v_11, a6, a4, a2, a5, a1, a7, a0, a3);
}
r_297 = r_293;
return r_297;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o5(mut v_22: Tstrata_types_PrincipalId, mut x_53: Arc<Vec<Tstrata_types_Check>>, mut v_11: Tstrata_types_HeldOperation, mut a6: u64, mut a4: Tstrata_types_HeldOperationId, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_Check;
let mut x_68: Arc<Vec<Tstrata_types_Check>>;
let mut t_69: Tstrata_types_HoldState;
let mut t_70: u8;
let mut t_71: u8;
let mut t_72: u8;
let mut t_73: u8;
let mut t_74: u8;
let mut r_292: Tstrata_types_Result_738e0f60;
let mut r_293: Tstrata_types_Result_738e0f60;
t_66 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_67 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_66, v_22.f_0.clone());
x_68 = { let mut __t = x_53; let __v = t_67; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_69 = k_strata_kernel_holds_decide_2123c8c5_u_k221209e7();
t_70 = k_strata_types_HoldState_eq_953db6cf_u(v_11.f_10.clone(), t_69);
t_71 = ((t_70) ^ (1u8));
t_72 = (((v_11.f_9.clone()) == (a6)) as u8);
t_73 = ((t_72) ^ (1u8));
t_74 = ((t_71) | (t_73));
if (t_74) != 0 {
r_292 = k_strata_kernel_holds_decide_2123c8c5_u_o6(v_11, a6, a4, x_68);
} else {
r_292 = k_strata_kernel_holds_decide_2123c8c5_u_o7(a6, x_68, v_11, a2, a4, a5, a1, v_22, a7, a0, a3);
}
r_293 = r_292;
return r_293;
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

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o7(mut a6: u64, mut x_68: Arc<Vec<Tstrata_types_Check>>, mut v_11: Tstrata_types_HeldOperation, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_92: Arc<String>;
let mut t_93: Big;
let mut t_94: Arc<String>;
let mut t_95: Tstrata_types_Check;
let mut x_96: Arc<Vec<Tstrata_types_Check>>;
let mut t_97: i64;
let mut t_98: Big;
let mut t_99: i64;
let mut t_100: Big;
let mut t_101: u8;
let mut r_291: Tstrata_types_Result_738e0f60;
let mut r_292: Tstrata_types_Result_738e0f60;
t_92 = k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb();
t_93 = __nm_bofu(((a6) as u128));
t_94 = __nm_bdec(t_93);
t_95 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_92, t_94);
x_96 = { let mut __t = x_68; let __v = t_95; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_97 = v_11.f_7.f_0.clone();
t_98 = __nm_bofs(((t_97) as i128));
t_99 = a2.f_3.f_0.clone();
t_100 = __nm_bofs(((t_99) as i128));
t_101 = __nm_blt(t_98, t_100);
if (t_101) != 0 {
let mut t_102: Tstrata_types_ErrorKind;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: i64;
let mut t_106: Big;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_DomainError;
t_102 = k_strata_kernel_holds_decide_2123c8c5_u_k5558f534();
t_103 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_104 = k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a();
t_105 = v_11.f_7.f_0;
t_106 = __nm_bofs(((t_105) as i128));
t_107 = __nm_bdec(t_106);
t_108 = __nm_cat(t_104, &*{t_107});
t_109 = __nm_cat(a4.f_0, &*{t_108});
t_110 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_96, t_102, t_103, t_109);
r_291 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_110)) };
} else {
r_291 = k_strata_kernel_holds_decide_2123c8c5_u_o8(v_11, x_96, a5, a1, v_22, a2, a7, a0, a4, a3);
}
r_292 = r_291;
return r_292;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o8(mut v_11: Tstrata_types_HeldOperation, mut x_96: Arc<Vec<Tstrata_types_Check>>, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_111: Arc<String>;
let mut t_112: i64;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Tstrata_types_Check;
let mut x_116: Arc<Vec<Tstrata_types_Check>>;
let mut t_117: Tstrata_types_HoldDecision;
let mut t_118: u8;
let mut r_122: Tstd_Option_ac72a09a;
let mut x_123: Tstd_Option_ac72a09a;
let mut r_290: Tstrata_types_Result_738e0f60;
let mut r_291: Tstrata_types_Result_738e0f60;
t_111 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_112 = v_11.f_7.f_0.clone();
t_113 = __nm_bofs(((t_112) as i128));
t_114 = __nm_bdec(t_113);
t_115 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_111, t_114);
x_116 = { let mut __t = x_96; let __v = t_115; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_117 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_118 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_117);
if (t_118) != 0 {
let mut r_121: Tstd_Option_ac72a09a;
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_121 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_119: Tstrata_types_PrincipalId;
let mut t_120: Tstrata_types_Intent;
v_119 = __f0.clone();
t_120 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
r_121 = k_strata_kernel_agents_recheck_7d5b1f0e_u(a1.clone(), v_119, t_120);
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
} else {
r_122 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
x_123 = r_122;
{ let __nm_s = x_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_290 = k_strata_kernel_holds_decide_2123c8c5_u_o9(a5, v_11, x_116, v_22, a2, a7, a1, a0, a4, a3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_283: Arc<String>;
let mut t_284: Tstrata_types_ErrorKind;
let mut t_285: Arc<String>;
let mut t_286: Arc<String>;
let mut t_287: Arc<String>;
let mut t_288: Arc<String>;
let mut t_289: Tstrata_types_DomainError;
v_283 = __f0;
t_284 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_285 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_286 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_287 = __nm_cat(t_286, &*{v_283});
t_288 = __nm_cat(a4.f_0, &*{t_287});
t_289 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_116, t_284, t_285, t_288);
r_290 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_289)) };
}
_ => {
__nm_trap();
}
}
}
r_291 = r_290;
return r_291;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o9(mut a5: Tstrata_types_HoldDecision, mut v_11: Tstrata_types_HeldOperation, mut x_116: Arc<Vec<Tstrata_types_Check>>, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_124: Tstrata_types_HoldDecision;
let mut t_125: u8;
let mut r_130: Arc<Vec<Tstrata_types_Check>>;
let mut x_131: Arc<Vec<Tstrata_types_Check>>;
let mut t_132: Tstrata_types_HoldDecision;
let mut t_133: u8;
let mut r_282: Tstrata_types_Result_738e0f60;
let mut r_290: Tstrata_types_Result_738e0f60;
t_124 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_125 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_124);
if (t_125) != 0 {
let mut r_129: Arc<Vec<Tstrata_types_Check>>;
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_129 = x_116;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_126: Tstrata_types_PrincipalId;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_Check;
v_126 = __f0.clone();
t_127 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_128 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_127, v_126.f_0);
r_129 = { let mut __t = x_116; let __v = t_128; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
} else {
r_130 = x_116;
}
x_131 = r_130;
t_132 = k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf();
t_133 = k_strata_types_HoldDecision_eq_7f08681b_u(a5, t_132);
if (t_133) != 0 {
r_282 = k_strata_kernel_holds_decide_2123c8c5_u_o10(v_11, v_22, a2, a7, a1, x_131);
} else {
r_282 = k_strata_kernel_holds_decide_2123c8c5_u_o11(a1, a0, v_11, a4, x_131, a2, a3, v_22, a7);
}
r_290 = r_282;
return r_290;
}

pub fn k_strata_kernel_holds_file_a8909d19_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldChange, mut a5: Tstrata_types_CapabilityName, mut a6: Tstd_Option_f944c8a9, mut a7: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut r_1: Tstd_Option_1e1b3699;
let mut x_2: Tstd_Option_1e1b3699;
let mut r_151: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_1 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_0: Tstrata_types_AgentCall;
v_0 = __f0.clone();
r_1 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_0.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_13: Tstrata_types_PrincipalId;
v_13 = __f0.clone();
r_151 = k_strata_kernel_holds_file_a8909d19_u_o0(v_13, a6, a1, a5, a4, a0, a2, a3, a7, x_2);
}
_ => {
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_3 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_4 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_5 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_6 = k_strata_kernel_holds_file_a8909d19_u_k28a4d935();
t_7 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_3, t_4, t_5, t_6);
r_151 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
}
}
return r_151;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o0(mut v_13: Tstrata_types_PrincipalId, mut a6: Tstd_Option_f944c8a9, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut t_14: Arc<Vec<Tstrata_types_Check>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Check;
let mut x_17: Arc<Vec<Tstrata_types_Check>>;
let mut r_19: Tstd_Option_ac72a09a;
let mut x_20: Tstd_Option_ac72a09a;
let mut r_150: Tstrata_types_Result_738e0f60;
let mut r_151: Tstrata_types_Result_738e0f60;
t_14 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_15 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_16 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_15, v_13.f_0.clone());
x_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
r_19 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a1.f_5.clone(), a5.f_0.clone());
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
r_19 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_150 = k_strata_kernel_holds_file_a8909d19_u_o1(a1, x_17, a4, a0, a2, a3, a5, v_13, a7, x_2, a6);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_146: Arc<String>;
let mut t_147: Tstrata_types_ErrorKind;
let mut t_148: Arc<String>;
let mut t_149: Tstrata_types_DomainError;
v_146 = __f0;
t_147 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_148 = k_strata_kernel_holds_file_a8909d19_u_k6b1e9161();
t_149 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_147, t_148, v_146);
r_150 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_149)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
return r_151;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o1(mut a1: Tstrata_types_TenantState, mut x_17: Arc<Vec<Tstrata_types_Check>>, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a5: Tstrata_types_CapabilityName, mut v_13: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_21: Tstd_Option_8d0e0e39;
let mut r_23: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_24: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut t_27: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>;
let mut t_28: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_145: Tstrata_types_Result_738e0f60;
let mut r_150: Tstrata_types_Result_738e0f60;
t_21 = a1.f_5.f_23.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_23 = k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_22: Tstd_Map_1df81b76;
v_22 = __f0;
r_23 = k_std_map_values_074bcf29(v_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_27 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_28 = k_std_array_filter_006e2f36_u(t_27, x_24);
x_29 = __nm_bofu(((({t_28}.len() as u64)) as u128));
t_30 = k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(0u8);
t_31 = __nm_ble(t_30, x_29.clone());
if (t_31) != 0 {
let mut t_32: Tstrata_types_ErrorKind;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_DomainError;
t_32 = k_strata_kernel_holds_file_a8909d19_u_k333c4262();
t_33 = k_strata_kernel_holds_file_a8909d19_u_ka3a622f3();
t_34 = __nm_bdec(x_29);
t_35 = k_strata_kernel_holds_file_a8909d19_u_k198988e5();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_32, t_33, t_36);
r_145 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_37)) };
} else {
r_145 = k_strata_kernel_holds_file_a8909d19_u_o2(a4, a0, a2, a3, x_17, a1, a5, v_13, a7, x_2, a6);
}
r_150 = r_145;
return r_150;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o2(mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut x_17: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut v_13: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_38: Tstrata_types_Intent;
let mut t_39: Tstrata_types_Result_738e0f60;
let mut r_144: Tstrata_types_Result_738e0f60;
let mut r_145: Tstrata_types_Result_738e0f60;
t_38 = k_strata_kernel_holds_intent_of_c57e0e9d(a4.clone());
t_39 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0.clone(), t_38, a2.clone(), a3);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_40: Tstrata_types_TransitionResult;
let mut x_41: Arc<Vec<Tstrata_types_Check>>;
let mut t_42: Tstrata_kernel_rules_Lookup;
let mut t_43: Tstrata_types_Result_e830d00b;
let mut r_142: Tstrata_types_Result_738e0f60;
v_40 = __f0;
x_41 = k_std_array_concat_a022c4f7_u(x_17, v_40.f_3);
t_42 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2 };
t_43 = k_strata_kernel_holds_input_hash_829adf54_u(t_42, a4.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_44: Arc<String>;
let mut t_45: Tstd_Option_8d0e0e39;
let mut r_47: Tstd_Map_1df81b76;
let mut x_48: Tstd_Map_1df81b76;
let mut t_49: Arc<Vec<Tstrata_types_HeldOperationId>>;
let mut t_50: u64;
let mut t_52: u64;
let mut t_53: u64;
let mut x_58: u64;
let mut t_59: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>;
let mut t_79: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut t_80: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut x_81: Tstd_Map_1df81b76;
let mut t_82: Arc<String>;
let mut t_83: u64;
let mut t_84: Big;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_Result_07e2054f;
let mut r_91: Tstrata_types_HeldOperationId;
let mut x_92: Tstrata_types_HeldOperationId;
let mut t_93: i64;
let mut t_94: Big;
let mut t_95: i64;
let mut t_96: Big;
let mut x_97: Big;
let mut t_98: Big;
let mut t_99: u8;
let mut r_103: Big;
let mut x_104: Big;
let mut t_105: i64;
let mut x_106: Tstrata_types_Timestamp;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Tstrata_types_Check;
let mut x_124: Arc<Vec<Tstrata_types_Check>>;
let mut r_128: Tstd_Option_1e1b3699;
let mut x_129: Tstd_Option_1e1b3699;
let mut t_130: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_131: Tstrata_types_HoldState;
let mut t_132: Tstd_Option_1e1b3699;
let mut t_133: Tstd_Option_b2614e51;
let mut t_134: Tstd_Option_ac72a09a;
let mut t_135: Tstrata_types_HeldOperation;
let mut t_136: Tstd_Map_1df81b76;
let mut t_137: Tstd_Option_8d0e0e39;
let mut t_138: Tstrata_types_TenantSchema;
let mut t_139: Tstrata_types_Output;
let mut t_140: Tstrata_types_TransitionResult;
v_44 = __f0;
t_45 = a1.f_5.f_23.clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_47 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_46: Tstd_Map_1df81b76;
v_46 = __f0;
r_47 = v_46;
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = k_std_map_keys_5249b320(x_48.clone());
t_50 = 0u64;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.holds.file");
let mut t_51: Tstrata_types_HeldOperationId;
let mut x_55: u64;
let mut t_56: u8;
let mut r_57: u64;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
x_55 = k_strata_kernel_holds_number_of_8700ed1c(t_51);
t_56 = (((t_50) < (x_55)) as u8);
if (t_56) != 0 {
r_57 = x_55;
} else {
r_57 = t_50;
}
t_50 = r_57;
t_52 = (t_52).wrapping_add(1u64);
}
x_58 = t_50;
t_59 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_78 = { let __c0 = x_58; let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_60(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_79 = k_std_map_entries_8e3646ce(x_48);
t_80 = k_std_array_filter_3eb33eb5_u(t_78, t_79);
x_81 = k_std_map_of_entries_752415e7_u(t_59, t_80);
t_82 = k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61();
t_83 = (x_58).wrapping_add(1u64);
if ((((t_83) < (x_58)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_84 = __nm_bofu(((t_83) as u128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(t_82, &*{t_85});
t_87 = k_strata_kernel_model_HeldOperationId_new_11c7084d(t_86);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_07e2054f::C0(__f0) => {
let mut v_88: Tstrata_types_HeldOperationId;
v_88 = __f0;
r_91 = v_88;
}
__nm_Tstrata_types_Result_07e2054f::C1(__f0) => {
let mut r_90: Tstrata_types_HeldOperationId;
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("h-<n> is a hold id"))});
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_93 = a2.f_3.f_0.clone();
t_94 = __nm_bofs(((t_93) as i128));
t_95 = k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(0u8);
t_96 = __nm_bofs(((t_95) as i128));
x_97 = __nm_badd(t_94, t_96);
t_98 = Big::S(9223372036854775807i64);
t_99 = __nm_blt(t_98, x_97.clone());
if (t_99) != 0 {
r_103 = Big::S(9223372036854775807i64);
} else {
let mut t_100: Big;
let mut t_101: u8;
let mut r_102: Big;
t_100 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
t_101 = __nm_blt(x_97.clone(), t_100);
if (t_101) != 0 {
r_102 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
} else {
r_102 = x_97;
}
r_103 = r_102;
}
x_104 = r_103;
if (((__nm_blt(x_104.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_104.clone())))) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_105 = ((__nm_btos(x_104)) as i64);
x_106 = Tstrata_types_Timestamp { f_0: t_105 };
t_107 = k_strata_kernel_holds_file_a8909d19_u_k3515895d();
t_108 = k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e();
t_109 = k_strata_kernel_holds_file_a8909d19_u_kfd40b843();
t_110 = k_strata_kernel_holds_intent_name_02dcf8c8(a4.clone());
t_111 = k_strata_kernel_holds_file_a8909d19_u_ke791b547();
t_112 = k_strata_kernel_holds_file_a8909d19_u_kcd049a68();
t_113 = __nm_bofs(((x_106.f_0.clone()) as i128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(t_112, &*{t_114});
t_116 = __nm_cat(a5.f_0.clone(), &*{t_115});
t_117 = __nm_cat(t_111, &*{t_116});
t_118 = __nm_cat(t_110, &*{t_117});
t_119 = __nm_cat(t_109, &*{t_118});
t_120 = __nm_cat(v_13.f_0.clone(), &*{t_119});
t_121 = __nm_cat(t_108, &*{t_120});
t_122 = __nm_cat(x_92.f_0.clone(), &*{t_121});
t_123 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_107, t_122);
x_124 = { let mut __t = x_41; let __v = t_123; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut r_126: Tstd_Option_1e1b3699;
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_126 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_126 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_13.clone())) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_127: Tstrata_types_PrincipalId;
v_127 = __f0;
r_128 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_131 = k_strata_kernel_holds_file_a8909d19_u_k5e1bf241();
t_132 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
t_133 = k_strata_kernel_holds_file_a8909d19_u_k701dabcd();
t_134 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
t_135 = Tstrata_types_HeldOperation { f_0: x_92.clone(), f_1: a6, f_2: a5.clone(), f_3: a4, f_4: v_13, f_5: x_129, f_6: a2.f_3, f_7: x_106.clone(), f_8: v_44, f_9: 1u64, f_10: t_131, f_11: t_132, f_12: t_133, f_13: t_134, f_14: x_2 };
t_136 = k_std_map_insert_391452eb_u(t_130, x_81, x_92.clone(), t_135);
t_137 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_136)) };
t_138 = Tstrata_types_TenantSchema { f_23: t_137, ..a1.f_5.clone() };
t_139 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C11(x_92, a5, x_106)) };
t_140 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_138, x_124, t_139);
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_140)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_141: Tstrata_types_DomainError;
v_141 = __f0;
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_143: Tstrata_types_DomainError;
v_143 = __f0;
r_144 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
return r_145;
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

pub fn k_strata_kernel_holds_pending_for_0743032f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>> {
let mut t_0: Tstd_Option_8d0e0e39;
let mut r_25: Arc<Vec<Tstrata_types_HeldOperation>>;
t_0 = a0.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_25 = k_strata_kernel_holds_pending_for_0743032f_u_kc7eadf43();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_1: Tstd_Map_1df81b76;
let mut t_23: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>;
let mut t_24: Arc<Vec<Tstrata_types_HeldOperation>>;
v_1 = __f0;
t_23 = { let __c0 = a2; let __c1 = a0; let __c2 = a1; (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_pending_for_0743032f_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_24 = k_std_map_values_074bcf29(v_1);
r_25 = k_std_array_filter_006e2f36_u(t_23, t_24);
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

fn k_strata_kernel_holds_pending_for_0743032f_u_kad29be3f__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
}

pub fn k_strata_kernel_holds_pending_for_0743032f_u_kad29be3f() -> Tstrata_types_HoldState { __nm_konst(7700881476573343635u64, "k_strata_kernel_holds_pending_for_0743032f_u_kad29be3f", k_strata_kernel_holds_pending_for_0743032f_u_kad29be3f__nm_init) }

fn k_strata_kernel_holds_pending_for_0743032f_u_kc7eadf43__nm_init() -> Arc<Vec<Tstrata_types_HeldOperation>> {
return Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
}

pub fn k_strata_kernel_holds_pending_for_0743032f_u_kc7eadf43() -> Arc<Vec<Tstrata_types_HeldOperation>> { __nm_konst(8762310087107514868u64, "k_strata_kernel_holds_pending_for_0743032f_u_kc7eadf43", k_strata_kernel_holds_pending_for_0743032f_u_kc7eadf43__nm_init) }

pub fn k_strata_kernel_holds_pending_for_0743032f_u_l_2(mut cp_5: Tstrata_types_Timestamp, mut cp_9: Tstrata_types_TenantState, mut cp_10: Tstrata_types_PrincipalId, mut a0: Tstrata_types_HeldOperation) -> u8 {
let mut t_3: Tstrata_types_HoldState;
let mut t_4: u8;
let mut t_6: Tstd_Ordering;
let mut r_7: u8;
let mut t_8: u8;
let mut t_11: Tstrata_types_Principal;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_Grant;
let mut t_14: Tstd_Set_1aa56dfa;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut t_18: u8;
let mut r_21: u8;
let mut t_22: u8;
t_3 = k_strata_kernel_holds_pending_for_0743032f_u_kad29be3f();
t_4 = k_strata_types_HoldState_eq_953db6cf_u(a0.f_10, t_3);
t_6 = k_strata_types_Timestamp_cmp_e930263a_u(cp_5, a0.f_7);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_7 = 0u8;
}
_ => {
r_7 = 1u8;
}
}
}
t_8 = ((t_4) & (r_7));
t_11 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_10.clone())) };
t_12 = a0.f_2.f_0;
t_13 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_12)) };
t_14 = k_std_set_singleton_448112f6(t_13);
t_15 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_9, t_11, t_14);
t_16 = ((t_8) & (t_15));
t_17 = k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_4, cp_10.clone());
t_18 = ((t_17) ^ (1u8));
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_21 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_19: Tstrata_types_PrincipalId;
let mut t_20: u8;
v_19 = __f0;
t_20 = k_strata_types_PrincipalId_eq_f32e258b_u(v_19, cp_10);
r_21 = ((t_20) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
t_22 = ((t_18) & (r_21));
return ((t_16) & (t_22));
}

pub fn k_strata_kernel_json_de_array_41429bb6_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>, mut a1: Tstrata_types_Json) -> Tstrata_types_Result_0b843d97 {
let mut r_24: Tstrata_types_Result_0b843d97;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
let mut t_8: Tstrata_types_Result_0b843d97;
let mut t_9: Tstrata_types_Result_0b843d97;
let mut t_11: u64;
let mut t_12: u64;
v_7 = __f0.clone();
t_8 = k_strata_kernel_json_de_array_41429bb6_u_kbd88ea64();
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.json.de.array");
let mut t_10: Tstrata_types_Json;
let mut r_21: Tstrata_types_Result_0b843d97;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_Value>>;
let mut t_15: Tstrata_types_Result_fb6d630f;
let mut r_19: Tstrata_types_Result_0b843d97;
v_14 = __f0;
t_15 = (&*(a0.clone()))(t_10);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_16: Tstrata_types_Value;
let mut t_17: Arc<Vec<Tstrata_types_Value>>;
v_16 = __f0;
t_17 = { let mut __t = v_14; let __v = v_16; __nm_push("strata.kernel.json.de.array", &mut __t, __v); __t };
r_19 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C0(t_17)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_21;
t_11 = (t_11).wrapping_add(1u64);
}
r_24 = t_9;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_array_41429bb6_u_k8b498649();
r_24 = k_strata_kernel_json_de_invalid_49af1a4e_u(a1, t_0);
}
}
}
return r_24;
}

pub fn k_strata_kernel_json_de_bool_96e37f39(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f41683d1 {
let mut r_10: Tstrata_types_Result_f41683d1;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_1: u8;
v_1 = __f0.clone();
r_10 = Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C0(v_1)) };
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_bool_96e37f39_kfe345795();
r_10 = k_strata_kernel_json_de_invalid_84724ead_u(a0, t_0);
}
}
}
return r_10;
}

fn k_strata_kernel_json_de_bool_96e37f39_kfe345795__nm_init() -> Arc<String> {
return Arc::new(String::from("a boolean"));
}

pub fn k_strata_kernel_json_de_bool_96e37f39_kfe345795() -> Arc<String> { __nm_konst(10217334848272212456u64, "k_strata_kernel_json_de_bool_96e37f39_kfe345795", k_strata_kernel_json_de_bool_96e37f39_kfe345795__nm_init) }

pub fn k_strata_kernel_json_de_digits_f95934e7(mut a0: Arc<String>) -> Tstd_Option_fe180200 {
let mut t_0: Arc<String>;
let mut x_1: u8;
let mut r_8: Arc<String>;
let mut x_9: Arc<String>;
let mut t_10: Arc<Vec<u32>>;
let mut t_11: Tstd_Option_fe180200;
let mut t_12: Tstd_Option_fe180200;
let mut t_14: u64;
let mut t_15: u64;
let mut x_31: Tstd_Option_fe180200;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstd_Option_fe180200;
t_0 = k_strata_kernel_json_de_digits_f95934e7_kf5296183();
x_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (x_1) != 0 {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u64;
t_2 = Big::S(1i64);
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(1i64);
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.json.de.digits", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_8 = __nm_sslice(&*{a0}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
} else {
r_8 = a0;
}
x_9 = r_8;
t_10 = k_std_str_chars_34ebed42(x_9.clone());
t_11 = k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.de.digits");
let mut t_13: u32;
let mut x_17: Big;
let mut r_30: Tstd_Option_fe180200;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
x_17 = k_std_char_code_b1b749bb(t_13);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_30 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut r_29: Tstd_Option_fe180200;
v_18 = __f0;
t_19 = Big::S(48i64);
t_20 = __nm_blt(x_17.clone(), t_19);
if (t_20) != 0 {
r_29 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
let mut t_21: Big;
let mut t_22: u8;
let mut r_28: Tstd_Option_fe180200;
t_21 = Big::S(57i64);
t_22 = __nm_blt(t_21, x_17.clone());
if (t_22) != 0 {
r_28 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Big;
t_23 = Big::S(10i64);
t_24 = __nm_bmul(v_18, t_23);
t_25 = Big::S(48i64);
t_26 = __nm_bsub(x_17, t_25);
t_27 = __nm_badd(t_24, t_26);
r_28 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_27)) };
}
r_29 = r_28;
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_30;
t_14 = (t_14).wrapping_add(1u64);
}
x_31 = t_12;
t_32 = __nm_bofu(((__nm_sblen(&*{x_9})) as u128));
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
r_38 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
} else {
let mut r_37: Tstd_Option_fe180200;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_37 = k_strata_kernel_json_de_digits_f95934e7_k585292fc();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_35: Big;
let mut r_36: Big;
v_35 = __f0;
if (x_1) != 0 {
r_36 = __nm_bneg(v_35);
} else {
r_36 = v_35;
}
r_37 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_36)) };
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

fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init() -> Tstd_Option_fe180200 {
let mut t_0: Big;
t_0 = Big::S(0i64);
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_0)) };
}

pub fn k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7() -> Tstd_Option_fe180200 { __nm_konst(4767207979346903744u64, "k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7", k_strata_kernel_json_de_digits_f95934e7_k3c9a1ef7__nm_init) }

fn k_strata_kernel_json_de_digits_f95934e7_k585292fc__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_kernel_json_de_digits_f95934e7_k585292fc() -> Tstd_Option_fe180200 { __nm_konst(15676023325414375907u64, "k_strata_kernel_json_de_digits_f95934e7_k585292fc", k_strata_kernel_json_de_digits_f95934e7_k585292fc__nm_init) }

fn k_strata_kernel_json_de_digits_f95934e7_kf5296183__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_json_de_digits_f95934e7_kf5296183() -> Arc<String> { __nm_konst(8088984042418690541u64, "k_strata_kernel_json_de_digits_f95934e7_kf5296183", k_strata_kernel_json_de_digits_f95934e7_kf5296183__nm_init) }

pub fn k_strata_kernel_json_de_i64_43d11b9f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4dad7280 {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Tstrata_types_Result_c9d0406d;
let mut r_7: Tstrata_types_Result_4dad7280;
t_0 = k_strata_kernel_json_de_i64_43d11b9f_kec420154();
t_1 = Big::S(-9223372036854775808i64);
t_2 = Big::S(9223372036854775807i64);
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_4: Big;
let mut t_5: i64;
v_4 = __f0;
if (((__nm_blt(v_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), v_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.i64", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_5 = ((__nm_btos(v_4)) as i64);
r_7 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C0(t_5)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_6: Arc<String>;
v_6 = __f0;
r_7 = Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_json_de_i64_43d11b9f_kec420154__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_json_de_i64_43d11b9f_kec420154() -> Arc<String> { __nm_konst(4222760959476481016u64, "k_strata_kernel_json_de_i64_43d11b9f_kec420154", k_strata_kernel_json_de_i64_43d11b9f_kec420154__nm_init) }

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>, mut a2: Big, mut a3: Big) -> Tstrata_types_Result_c9d0406d {
let mut r_27: Tstrata_types_Result_c9d0406d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstd_Option_fe180200;
let mut r_23: Tstrata_types_Result_c9d0406d;
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_de_digits_f95934e7(v_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca();
t_4 = __nm_cat(t_3, &*{v_1});
t_5 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_6, &*{a1});
r_23 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_7)) };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_8: Big;
let mut t_9: u8;
let mut r_22: Tstrata_types_Result_c9d0406d;
v_8 = __f0;
t_9 = __nm_blt(v_8.clone(), a2);
if (t_9) != 0 {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_10 = k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d();
t_11 = __nm_cat(t_10, &*{v_1});
t_12 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{a1});
r_22 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_14)) };
} else {
let mut t_15: u8;
let mut r_21: Tstrata_types_Result_c9d0406d;
t_15 = __nm_blt(a3, v_8.clone());
if (t_15) != 0 {
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_16 = k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d();
t_17 = __nm_cat(t_16, &*{v_1});
t_18 = k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{a1});
r_21 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_20)) };
} else {
r_21 = Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C0(v_8)) };
}
r_22 = r_21;
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_23;
}
_ => {
r_27 = k_strata_kernel_json_de_invalid_02255516_u(a0, a1);
}
}
}
return r_27;
}

fn k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid value: integer `"));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d() -> Arc<String> { __nm_konst(11235791131933335032u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d", k_strata_kernel_json_de_int_in_510dcb2c_u_k3f8a378d__nm_init) }

fn k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid type: floating point `"));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca() -> Arc<String> { __nm_konst(15922979714911002320u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca", k_strata_kernel_json_de_int_in_510dcb2c_u_kcedef7ca__nm_init) }

fn k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected "));
}

pub fn k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026() -> Arc<String> { __nm_konst(6110381554457584074u64, "k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026", k_strata_kernel_json_de_int_in_510dcb2c_u_kf9e6a026__nm_init) }

pub fn k_strata_kernel_json_de_invalid_019033de_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_019033de_u_k59f81895();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_019033de_u_k375f1af1();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_5)) };
}

pub fn k_strata_kernel_json_de_invalid_02255516_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_c9d0406d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_02255516_u_kb6823eb7();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_02255516_u_k516d32f5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_c9d0406d { v: Arc::new(__nm_Tstrata_types_Result_c9d0406d::C1(t_5)) };
}

pub fn k_strata_kernel_json_de_invalid_49af1a4e_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_0b843d97 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_49af1a4e_u_k6cf5bc51();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_49af1a4e_u_kefb1bec4();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(t_5)) };
}

pub fn k_strata_kernel_json_de_invalid_84724ead_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_f41683d1 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_84724ead_u_kec8666c0();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_84724ead_u_k3dee40a0();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(t_5)) };
}

pub fn k_strata_kernel_json_de_invalid_d25104b3_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_d25104b3_u_k6dc127f3();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_d25104b3_u_k769bac39();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_5)) };
}

pub fn k_strata_kernel_json_de_str_172dcb3a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bf59562b {
let mut r_10: Tstrata_types_Result_bf59562b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_10 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_5)) };
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_str_172dcb3a_k56f74746();
r_10 = k_strata_kernel_json_de_invalid_019033de_u(a0, t_0);
}
}
}
return r_10;
}

fn k_strata_kernel_json_de_str_172dcb3a_k56f74746__nm_init() -> Arc<String> {
return Arc::new(String::from("a string"));
}

pub fn k_strata_kernel_json_de_str_172dcb3a_k56f74746() -> Arc<String> { __nm_konst(2434009307693942619u64, "k_strata_kernel_json_de_str_172dcb3a_k56f74746", k_strata_kernel_json_de_str_172dcb3a_k56f74746__nm_init) }

pub fn k_strata_kernel_json_de_types_RecordId_0407b064(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_79d3f3e4 {
let mut t_0: Tstrata_types_Result_e6c1e447;
let mut r_4: Tstrata_types_Result_79d3f3e4;
t_0 = k_strata_kernel_json_de_u64_9b9d55e9(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e6c1e447::C0(__f0) => {
let mut v_1: u64;
let mut t_2: Tstrata_types_RecordId;
v_1 = __f0;
t_2 = Tstrata_types_RecordId { f_0: v_1 };
r_4 = Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C0(t_2)) };
}
__nm_Tstrata_types_Result_e6c1e447::C1(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_4 = Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f {
let mut r_110: Tstrata_types_Result_fb6d630f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_110 = k_strata_kernel_json_de_types_Value_ac36a9ea_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_34: Tstd_Map_3e2222ea;
v_34 = __f0.clone();
r_110 = k_strata_kernel_json_de_types_Value_ac36a9ea_o1(v_34);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809();
r_110 = k_strata_kernel_json_de_invalid_d25104b3_u(a0, t_0);
}
}
}
return r_110;
}

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca__nm_init() -> Arc<String> {
return Arc::new(String::from("Str"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca() -> Arc<String> { __nm_konst(17383562942393876628u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca", k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6() -> Arc<String> { __nm_konst(14150009308756284818u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6", k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1__nm_init() -> Arc<String> {
return Arc::new(String::from("Null"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1() -> Arc<String> { __nm_konst(11159783602398655734u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1", k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174() -> Arc<String> { __nm_konst(3939253470010579730u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174", k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9__nm_init() -> Arc<String> {
return Arc::new(String::from("Int"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9() -> Arc<String> { __nm_konst(2277352768610538390u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9", k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6__nm_init() -> Tstrata_types_Result_fb6d630f {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6() -> Tstrata_types_Result_fb6d630f { __nm_konst(18312708381477712760u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6", k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1() -> Arc<String> { __nm_konst(16687994307633511110u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1", k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809() -> Arc<String> { __nm_konst(12452614486980714348u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809", k_strata_kernel_json_de_types_Value_ac36a9ea_k6a00d809__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f() -> Arc<String> { __nm_konst(16577188784046322179u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f", k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1__nm_init() -> Arc<String> {
return Arc::new(String::from("Time"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1() -> Arc<String> { __nm_konst(272204008697611620u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1", k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218() -> Arc<String> { __nm_konst(16183893852892221862u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218", k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Null`, `Bool`, `Int`, `Str`, `Time`, `Ref`, `List`"));
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa() -> Arc<String> { __nm_konst(15523993931414277657u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa", k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817() -> Tstrata_types_Result_fb6d630f { __nm_konst(14753763243402454039u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817", k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817__nm_init) }

fn k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("invalid type: unit variant, expected newtype variant")))) };
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a() -> Tstrata_types_Result_fb6d630f { __nm_konst(9417880130601541350u64, "k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a", k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a__nm_init) }

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_31: Tstrata_types_Result_fb6d630f;
let mut r_110: Tstrata_types_Result_fb6d630f;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_31 = k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_30: Tstrata_types_Result_fb6d630f;
t_9 = k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_30 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_29: Tstrata_types_Result_fb6d630f;
t_11 = k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_29 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_28: Tstrata_types_Result_fb6d630f;
t_13 = k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_28 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_27: Tstrata_types_Result_fb6d630f;
t_15 = k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_27 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_26: Tstrata_types_Result_fb6d630f;
t_17 = k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_26 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
let mut t_19: Arc<String>;
let mut t_20: u8;
let mut r_25: Tstrata_types_Result_fb6d630f;
t_19 = k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174();
t_20 = __nm_seq(&*{x_6.clone()}, &*{t_19});
if (t_20) != 0 {
r_25 = k_strata_kernel_json_de_types_Value_ac36a9ea_kfa69ce0a();
} else {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_21 = k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f();
t_22 = __nm_cat(t_21, &*{x_6});
t_23 = k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa();
t_24 = __nm_cat(t_22, &*{t_23});
r_25 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_24)) };
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
r_29 = r_28;
}
r_30 = r_29;
}
r_31 = r_30;
}
r_110 = r_31;
return r_110;
}

pub fn k_strata_kernel_json_de_types_Value_ac36a9ea_o1(mut v_34: Tstd_Map_3e2222ea) -> Tstrata_types_Result_fb6d630f {
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut r_109: Tstrata_types_Result_fb6d630f;
let mut r_110: Tstrata_types_Result_fb6d630f;
t_35 = k_std_map_size_a9803e75(v_34.clone());
t_36 = Big::S(1i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
let mut t_38: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Tstd_Tuple2_10f8778a;
let mut t_42: Arc<String>;
let mut t_43: u8;
let mut r_108: Tstrata_types_Result_fb6d630f;
t_38 = k_std_map_entries_cdcfb600(v_34);
t_39 = Big::S(0i64);
t_40 = __nm_bofu((((t_38.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_39.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Value", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_41 = {t_38}[__nm_ix(((__nm_btos(t_39)) as u64))].clone();
t_42 = k_strata_kernel_json_de_types_Value_ac36a9ea_k1cace8a1();
t_43 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_42});
if (t_43) != 0 {
let mut r_54: Tstrata_types_Result_fb6d630f;
{ let __nm_s = t_41.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_54 = k_strata_kernel_json_de_types_Value_ac36a9ea_k4fbd2fa6();
}
_ => {
let mut t_45: Arc<String>;
t_45 = k_strata_kernel_json_de_types_Value_ac36a9ea_k9a1d8218();
r_54 = k_strata_kernel_json_de_invalid_d25104b3_u(t_41.f_1, t_45);
}
}
}
r_108 = r_54;
} else {
let mut t_55: Arc<String>;
let mut t_56: u8;
let mut r_107: Tstrata_types_Result_fb6d630f;
t_55 = k_strata_kernel_json_de_types_Value_ac36a9ea_k5eb63cc1();
t_56 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_55});
if (t_56) != 0 {
let mut t_57: Tstrata_types_Result_f41683d1;
let mut r_61: Tstrata_types_Result_fb6d630f;
t_57 = k_strata_kernel_json_de_bool_96e37f39(t_41.f_1);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_58: u8;
let mut t_59: Tstrata_types_Value;
v_58 = __f0;
t_59 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_58)) };
r_61 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_59)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_60: Arc<String>;
v_60 = __f0;
r_61 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_61;
} else {
let mut t_62: Arc<String>;
let mut t_63: u8;
let mut r_106: Tstrata_types_Result_fb6d630f;
t_62 = k_strata_kernel_json_de_types_Value_ac36a9ea_k49508cf9();
t_63 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_62});
if (t_63) != 0 {
let mut t_64: Tstrata_types_Result_4dad7280;
let mut r_68: Tstrata_types_Result_fb6d630f;
t_64 = k_strata_kernel_json_de_i64_43d11b9f(t_41.f_1);
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_65: i64;
let mut t_66: Tstrata_types_Value;
v_65 = __f0;
t_66 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_65)) };
r_68 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_66)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_68;
} else {
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut r_105: Tstrata_types_Result_fb6d630f;
t_69 = k_strata_kernel_json_de_types_Value_ac36a9ea_k0c1841ca();
t_70 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_69});
if (t_70) != 0 {
let mut t_71: Tstrata_types_Result_bf59562b;
let mut r_75: Tstrata_types_Result_fb6d630f;
t_71 = k_strata_kernel_json_de_str_172dcb3a(t_41.f_1);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_72: Arc<String>;
let mut t_73: Tstrata_types_Value;
v_72 = __f0;
t_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_72)) };
r_75 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_73)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_74: Arc<String>;
v_74 = __f0;
r_75 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_74)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_75;
} else {
let mut t_76: Arc<String>;
let mut t_77: u8;
let mut r_104: Tstrata_types_Result_fb6d630f;
t_76 = k_strata_kernel_json_de_types_Value_ac36a9ea_k83c10fe1();
t_77 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_76});
if (t_77) != 0 {
let mut t_78: Tstrata_types_Result_4dad7280;
let mut r_82: Tstrata_types_Result_fb6d630f;
t_78 = k_strata_kernel_json_de_i64_43d11b9f(t_41.f_1);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_79: i64;
let mut t_80: Tstrata_types_Value;
v_79 = __f0;
t_80 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_79)) };
r_82 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_80)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_81: Arc<String>;
v_81 = __f0;
r_82 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_82;
} else {
let mut t_83: Arc<String>;
let mut t_84: u8;
let mut r_103: Tstrata_types_Result_fb6d630f;
t_83 = k_strata_kernel_json_de_types_Value_ac36a9ea_k16e0f4a6();
t_84 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_83});
if (t_84) != 0 {
let mut t_85: Tstrata_types_Result_79d3f3e4;
let mut r_89: Tstrata_types_Result_fb6d630f;
t_85 = k_strata_kernel_json_de_types_RecordId_0407b064(t_41.f_1);
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
let mut v_86: Tstrata_types_RecordId;
let mut t_87: Tstrata_types_Value;
v_86 = __f0;
t_87 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_86)) };
r_89 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_87)) };
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
let mut v_88: Arc<String>;
v_88 = __f0;
r_89 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_89;
} else {
let mut t_90: Arc<String>;
let mut t_91: u8;
let mut r_102: Tstrata_types_Result_fb6d630f;
t_90 = k_strata_kernel_json_de_types_Value_ac36a9ea_k260ad174();
t_91 = __nm_seq(&*{t_41.f_0.clone()}, &*{t_90});
if (t_91) != 0 {
let mut t_92: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>;
let mut t_93: Tstrata_types_Result_0b843d97;
let mut r_97: Tstrata_types_Result_fb6d630f;
t_92 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_json_de_types_Value_ac36a9ea(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>) };
t_93 = k_strata_kernel_json_de_array_41429bb6_u(t_92, t_41.f_1);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
let mut v_94: Arc<Vec<Tstrata_types_Value>>;
let mut t_95: Tstrata_types_Value;
v_94 = __f0;
t_95 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(v_94)) };
r_97 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_95)) };
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
let mut v_96: Arc<String>;
v_96 = __f0;
r_97 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_97;
} else {
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
t_98 = k_strata_kernel_json_de_types_Value_ac36a9ea_k82fccd9f();
t_99 = __nm_cat(t_98, &*{t_41.f_0});
t_100 = k_strata_kernel_json_de_types_Value_ac36a9ea_kacd0b3aa();
t_101 = __nm_cat(t_99, &*{t_100});
r_102 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_101)) };
}
r_103 = r_102;
}
r_104 = r_103;
}
r_105 = r_104;
}
r_106 = r_105;
}
r_107 = r_106;
}
r_108 = r_107;
}
r_109 = r_108;
} else {
r_109 = k_strata_kernel_json_de_types_Value_ac36a9ea_kc645e817();
}
r_110 = r_109;
return r_110;
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447 {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Tstrata_types_Result_c9d0406d;
let mut r_7: Tstrata_types_Result_e6c1e447;
t_0 = k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc();
t_1 = Big::S(0i64);
t_2 = k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99();
t_3 = k_strata_kernel_json_de_int_in_510dcb2c_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c9d0406d::C0(__f0) => {
let mut v_4: Big;
let mut t_5: u64;
v_4 = __f0;
if (((__nm_blt(v_4.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), v_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.u64", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_5 = ((__nm_btos(v_4)) as u64);
r_7 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C0(t_5)) };
}
__nm_Tstrata_types_Result_c9d0406d::C1(__f0) => {
let mut v_6: Arc<String>;
v_6 = __f0;
r_7 = Tstrata_types_Result_e6c1e447 { v: Arc::new(__nm_Tstrata_types_Result_e6c1e447::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc__nm_init() -> Arc<String> {
return Arc::new(String::from("u64"));
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc() -> Arc<String> { __nm_konst(3825031607750154488u64, "k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc", k_strata_kernel_json_de_u64_9b9d55e9_ke263ebdc__nm_init) }

fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99() -> Big { __nm_konst(13648737306515279346u64, "k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99", k_strata_kernel_json_de_u64_9b9d55e9_kfc9a1c99__nm_init) }

pub fn k_strata_kernel_json_de_unexpected_c6831017(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut r_11: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_11 = k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc();
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
let mut r_1: Arc<String>;
v_0 = __f0;
if (v_0) != 0 {
r_1 = k_strata_kernel_json_de_unexpected_c6831017_k63c24b64();
} else {
r_1 = k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b();
}
r_11 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_2 = __f0;
t_3 = k_strata_kernel_json_de_unexpected_c6831017_k870735b5();
t_4 = __nm_cat(t_3, &*{v_2});
t_5 = k_strata_kernel_json_de_unexpected_c6831017_k3c55273c();
r_11 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_json_de_unexpected_c6831017_k0430f682();
t_8 = k_strata_kernel_debug_str_366768f8(v_6);
r_11 = __nm_cat(t_7, &*{t_8});
}
__nm_Tstrata_types_Json::C4(__f0) => {
r_11 = k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86();
}
__nm_Tstrata_types_Json::C5(__f0) => {
r_11 = k_strata_kernel_json_de_unexpected_c6831017_k44b67a46();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_json_de_unexpected_c6831017_k0430f682__nm_init() -> Arc<String> {
return Arc::new(String::from("string "));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k0430f682() -> Arc<String> { __nm_konst(9211717752552426670u64, "k_strata_kernel_json_de_unexpected_c6831017_k0430f682", k_strata_kernel_json_de_unexpected_c6831017_k0430f682__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k3c55273c__nm_init() -> Arc<String> {
return Arc::new(String::from("`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k3c55273c() -> Arc<String> { __nm_konst(17363268235066852173u64, "k_strata_kernel_json_de_unexpected_c6831017_k3c55273c", k_strata_kernel_json_de_unexpected_c6831017_k3c55273c__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k44b67a46__nm_init() -> Arc<String> {
return Arc::new(String::from("map"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k44b67a46() -> Arc<String> { __nm_konst(12185511739221615340u64, "k_strata_kernel_json_de_unexpected_c6831017_k44b67a46", k_strata_kernel_json_de_unexpected_c6831017_k44b67a46__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k63c24b64__nm_init() -> Arc<String> {
return Arc::new(String::from("boolean `true`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k63c24b64() -> Arc<String> { __nm_konst(5657529847133680717u64, "k_strata_kernel_json_de_unexpected_c6831017_k63c24b64", k_strata_kernel_json_de_unexpected_c6831017_k63c24b64__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_k870735b5__nm_init() -> Arc<String> {
return Arc::new(String::from("integer `"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_k870735b5() -> Arc<String> { __nm_konst(9702171233208173098u64, "k_strata_kernel_json_de_unexpected_c6831017_k870735b5", k_strata_kernel_json_de_unexpected_c6831017_k870735b5__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc() -> Arc<String> { __nm_konst(2257658340238572193u64, "k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc", k_strata_kernel_json_de_unexpected_c6831017_ka393c7cc__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b__nm_init() -> Arc<String> {
return Arc::new(String::from("boolean `false`"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b() -> Arc<String> { __nm_konst(10319533493851956167u64, "k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b", k_strata_kernel_json_de_unexpected_c6831017_kdf0c528b__nm_init) }

fn k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86__nm_init() -> Arc<String> {
return Arc::new(String::from("sequence"));
}

pub fn k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86() -> Arc<String> { __nm_konst(5398152563278108852u64, "k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86", k_strata_kernel_json_de_unexpected_c6831017_ke1b9fa86__nm_init) }

pub fn k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(mut a0: u8) -> u32 {
return 20u32;
}

pub fn k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_Reach_eq_a68607cf_u(mut a0: Tstrata_kernel_ledger_Reach, mut a1: Tstrata_kernel_ledger_Reach) -> u8 {
let mut r_0: Big;
let mut x_1: Big;
let mut r_2: Big;
let mut x_3: Big;
let mut t_4: u8;
let mut r_6: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
r_0 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
r_2 = Big::S(1i64);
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

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_u(mut a0: Tstrata_kernel_ledger_Replay, mut a1: i64, mut a2: u64) -> u8 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_3: u8;
let mut t_4: u8;
t_0 = (((a0.f_0) == (a1)) as u8);
t_1 = (((a0.f_1) == (a2)) as u8);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_3 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_4 = ((t_1) & (r_3));
return ((t_0) & (t_4));
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_u(mut a0: Tstrata_kernel_ledger_Replay, mut a1: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay {
let mut t_0: Tstrata_kernel_ledger_Replay;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.ledger.Replay.feed");
let mut t_1: Tstrata_types_LedgerEntry;
let mut r_27: Tstrata_kernel_ledger_Replay;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __nm_s = t_0.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut x_8: u64;
let mut t_9: u8;
let mut t_10: u8;
let mut r_25: Tstrata_kernel_ledger_Replay;
t_5 = __nm_bofu(((t_0.f_1.clone()) as u128));
t_6 = Big::S(1i64);
t_7 = __nm_badd(t_5, t_6);
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_7.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_8 = ((__nm_btos(t_7)) as u64);
t_9 = (((t_1.f_1) == (x_8)) as u8);
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
let mut t_11: Tstd_Option_dc91a3d8;
t_11 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_8)) };
r_25 = Tstrata_kernel_ledger_Replay { f_0: t_0.f_0, f_1: t_0.f_1, f_2: t_11, f_3: t_0.f_3 };
} else {
let mut x_12: i64;
let mut t_13: Big;
let mut t_14: Big;
let mut x_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut t_18: Big;
let mut t_19: u8;
let mut t_20: u8;
let mut r_24: Tstrata_kernel_ledger_Replay;
x_12 = t_1.f_2.f_0;
t_13 = __nm_bofs(((t_0.f_0.clone()) as i128));
t_14 = __nm_bofs(((x_12) as i128));
x_15 = __nm_badd(t_13, t_14);
t_16 = Big::S(9223372036854775807i64);
t_17 = __nm_blt(t_16, x_15.clone());
t_18 = k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3();
t_19 = __nm_blt(x_15.clone(), t_18);
t_20 = ((t_17) | (t_19));
if (t_20) != 0 {
let mut t_21: Tstd_Option_dc91a3d8;
t_21 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_8)) };
r_24 = Tstrata_kernel_ledger_Replay { f_0: t_0.f_0, f_1: t_0.f_1, f_2: t_21, f_3: 1u8 };
} else {
let mut t_22: i64;
let mut t_23: Tstd_Option_dc91a3d8;
if (((__nm_blt(x_15.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_15.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_22 = ((__nm_btos(x_15)) as i64);
t_23 = k_strata_kernel_ledger_Replay_feed_c7d8f452_u_k863a1e72();
r_24 = Tstrata_kernel_ledger_Replay { f_0: t_22, f_1: x_8, f_2: t_23, f_3: t_0.f_3 };
}
r_25 = r_24;
}
r_27 = r_25;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
r_27 = t_0;
}
_ => {
__nm_trap();
}
}
}
t_0 = r_27;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

fn k_strata_kernel_ledger_Replay_feed_c7d8f452_u_k863a1e72__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_u_k863a1e72() -> Tstd_Option_dc91a3d8 { __nm_konst(6550521899196771027u64, "k_strata_kernel_ledger_Replay_feed_c7d8f452_u_k863a1e72", k_strata_kernel_ledger_Replay_feed_c7d8f452_u_k863a1e72__nm_init) }

fn k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3() -> Big { __nm_konst(10147012015776476911u64, "k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3", k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3__nm_init) }

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b {
let mut x_0: Arc<Vec<Tstd_Tuple2_ca22d448>>;
let mut x_1: Arc<Vec<Tstd_Tuple2_9239d91d>>;
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>;
let mut t_11: Arc<Vec<Tstd_Tuple2_ca22d448>>;
let mut t_12: Big;
let mut x_13: u64;
let mut t_14: Big;
let mut t_15: Big;
let mut t_17: u64;
let mut t_18: u64;
let mut x_27: Big;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>;
let mut t_49: Arc<Vec<Tstd_Tuple2_ca22d448>>;
let mut t_50: u64;
let mut t_51: u64;
let mut x_53: Tstd_Map_6a04d885;
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>;
let mut t_68: Arc<Vec<Tstd_Tuple2_9239d91d>>;
let mut t_69: u64;
let mut t_70: u64;
let mut x_72: Tstd_Map_928d38c4;
let mut r_83: Tstd_Option_e6c55bcd;
let mut x_84: Tstd_Option_e6c55bcd;
let mut t_85: u64;
let mut t_86: Tstrata_kernel_ledger_Anonymised;
let mut t_87: Tstrata_types_LedgerState;
x_0 = k_std_map_entries_220faf6d(a0.f_0);
x_1 = k_std_map_entries_8d0dbad6(a0.f_1);
t_10 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>) };
t_11 = k_std_array_filter_b97a3bee_u(t_10, x_0.clone());
t_12 = __nm_bofu(((({t_11}.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_12.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_13 = ((__nm_btos(t_12)) as u64);
t_14 = Big::S(0i64);
t_15 = t_14;
t_17 = 0u64;
t_18 = (x_1.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.ledger.anonymise");
let mut t_16: Tstd_Tuple2_9239d91d;
let mut t_24: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_25: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_26: Big;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = x_1[__nm_ix(t_17)].clone();
t_24 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_20(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_25 = k_std_array_filter_b5f35768_u(t_24, t_16.f_1);
t_26 = __nm_bofu(((({t_25}.len() as u64)) as u128));
t_15 = __nm_badd(t_15, t_26);
t_17 = (t_17).wrapping_add(1u64);
}
x_27 = t_15;
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_29(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>) };
t_49 = Arc::new(Vec::<Tstd_Tuple2_ca22d448>::new());
t_50 = 0u64;
t_51 = (x_0.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
{ let __v = (&*(t_48.clone()))(x_0[__nm_ix(t_50)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_49, __v); }
t_50 = (t_50).wrapping_add(1u64);
}
x_53 = k_std_map_of_entries_bc4067ae_u(t_28, t_49);
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { k_strata_kernel_ledger_anonymise_f4715a41_u_l_55(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>) };
t_68 = Arc::new(Vec::<Tstd_Tuple2_9239d91d>::new());
t_69 = 0u64;
t_70 = (x_1.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
{ let __v = (&*(t_67.clone()))(x_1[__nm_ix(t_69)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_68, __v); }
t_69 = (t_69).wrapping_add(1u64);
}
x_72 = k_std_map_of_entries_ef714055_u(t_54, t_68);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_83 = k_strata_kernel_ledger_anonymise_f4715a41_u_k3e17b1d3();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
let mut v_73: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_81: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut t_82: Arc<Vec<Tstrata_types_LedgerLimit>>;
v_73 = __f0;
t_81 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_74(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_82 = k_std_array_filter_8eab7c17_u(t_81, v_73);
r_83 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
if (((__nm_blt(x_27.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_27.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_85 = ((__nm_btos(x_27)) as u64);
t_86 = Tstrata_kernel_ledger_Anonymised { f_0: x_13, f_1: t_85 };
t_87 = Tstrata_types_LedgerState { f_0: x_53, f_1: x_72, f_2: x_84 };
return Tstd_Tuple2_32d9ac6b { f_0: t_86, f_1: t_87 };
}

fn k_strata_kernel_ledger_anonymise_f4715a41_u_k3e17b1d3__nm_init() -> Tstd_Option_e6c55bcd {
return Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_k3e17b1d3() -> Tstd_Option_e6c55bcd { __nm_konst(17572926315068826325u64, "k_strata_kernel_ledger_anonymise_f4715a41_u_k3e17b1d3", k_strata_kernel_ledger_anonymise_f4715a41_u_k3e17b1d3__nm_init) }

fn k_strata_kernel_ledger_anonymise_f4715a41_u_k9d483c10__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_k9d483c10() -> Tstd_Option_1e1b3699 { __nm_konst(6262950803530409371u64, "k_strata_kernel_ledger_anonymise_f4715a41_u_k9d483c10", k_strata_kernel_ledger_anonymise_f4715a41_u_k9d483c10__nm_init) }

fn k_strata_kernel_ledger_anonymise_f4715a41_u_kaca12a05__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_kaca12a05() -> Tstd_Option_fa0a2375 { __nm_konst(17666761130501164994u64, "k_strata_kernel_ledger_anonymise_f4715a41_u_kaca12a05", k_strata_kernel_ledger_anonymise_f4715a41_u_kaca12a05__nm_init) }

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_2(mut cp_6: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> u8 {
let mut t_3: Tstd_Option_fa0a2375;
let mut r_9: u8;
t_3 = a0.f_1.f_1;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_4: Tstrata_types_LedgerOwner;
let mut r_8: u8;
v_4 = __f0;
{ let __nm_s = v_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_5: Tstrata_types_PrincipalId;
v_5 = __f0;
r_8 = k_strata_types_PrincipalId_eq_f32e258b_u(v_5, cp_6);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_8 = 0u8;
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
return r_9;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_20(mut cp_22: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut r_23: u8;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_21: Tstrata_types_PrincipalId;
v_21 = __f0;
r_23 = k_strata_types_PrincipalId_eq_f32e258b_u(v_21, cp_22);
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_29(mut cp_34: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448 {
let mut t_30: Tstrata_types_LedgerAccountId;
let mut t_31: Tstd_Option_fa0a2375;
let mut r_37: u8;
let mut r_38: Tstd_Option_fa0a2375;
let mut t_39: Tstrata_types_LedgerUnit;
let mut t_40: Tstrata_types_LedgerScope;
let mut t_41: Tstrata_types_LedgerAmount;
let mut t_42: u64;
let mut t_43: Tstrata_types_Timestamp;
let mut t_44: Arc<Vec<Tstrata_types_LedgerPeriodTotal>>;
let mut t_45: Tstd_Option_3b775134;
let mut t_46: Tstd_Option_ac72a09a;
let mut t_47: Tstrata_types_LedgerAccount;
t_30 = a0.f_1.f_0.clone();
t_31 = a0.f_1.f_1.clone();
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_37 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_32: Tstrata_types_LedgerOwner;
let mut r_36: u8;
v_32 = __f0;
{ let __nm_s = v_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_33: Tstrata_types_PrincipalId;
v_33 = __f0;
r_36 = k_strata_types_PrincipalId_eq_f32e258b_u(v_33, cp_34);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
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
if (r_37) != 0 {
r_38 = k_strata_kernel_ledger_anonymise_f4715a41_u_kaca12a05();
} else {
r_38 = a0.f_1.f_1.clone();
}
t_39 = a0.f_1.f_2.clone();
t_40 = a0.f_1.f_3.clone();
t_41 = a0.f_1.f_4.clone();
t_42 = a0.f_1.f_5.clone();
t_43 = a0.f_1.f_6.clone();
t_44 = a0.f_1.f_7.clone();
t_45 = a0.f_1.f_8.clone();
t_46 = a0.f_1.f_9;
t_47 = Tstrata_types_LedgerAccount { f_0: t_30, f_1: r_38, f_2: t_39, f_3: t_40, f_4: t_41, f_5: t_42, f_6: t_43, f_7: t_44, f_8: t_45, f_9: t_46 };
return Tstd_Tuple2_ca22d448 { f_0: a0.f_0, f_1: t_47 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_55(mut cp_61: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d {
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>;
let mut t_63: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_64: u64;
let mut t_65: u64;
t_62 = { let __c0 = cp_61; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { k_strata_kernel_ledger_anonymise_f4715a41_u_l_56(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>) };
t_63 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_64 = 0u64;
t_65 = (a0.f_1.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
{ let __v = (&*(t_62.clone()))(a0.f_1[__nm_ix(t_64)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_63, __v); }
t_64 = (t_64).wrapping_add(1u64);
}
return Tstd_Tuple2_9239d91d { f_0: a0.f_0, f_1: t_63 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_56(mut cp_58: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry {
let mut r_59: u8;
let mut r_60: Tstd_Option_1e1b3699;
{ let __nm_s = a0.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_57: Tstrata_types_PrincipalId;
v_57 = __f0.clone();
r_59 = k_strata_types_PrincipalId_eq_f32e258b_u(v_57, cp_58);
}
_ => {
__nm_trap();
}
}
}
if (r_59) != 0 {
r_60 = k_strata_kernel_ledger_anonymise_f4715a41_u_k9d483c10();
} else {
r_60 = a0.f_5;
}
return Tstrata_types_LedgerEntry { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: r_60, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_74(mut cp_77: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut r_80: u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_80 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_75: Tstrata_types_LedgerOwner;
let mut r_79: u8;
v_75 = __f0;
{ let __nm_s = v_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_76: Tstrata_types_PrincipalId;
v_76 = __f0;
r_79 = k_strata_types_PrincipalId_eq_f32e258b_u(v_76, cp_77);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_79 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
return ((r_80) ^ (1u8));
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_1: Tstrata_types_LedgerAccountId;
let mut t_2: Tstrata_types_LedgerNeed;
let mut t_3: Tstrata_types_StateNeed;
t_0 = k_strata_kernel_ledger_balance_needs_54d19970_u_kf5c55b00();
t_1 = k_strata_kernel_ledger_account_id_baae09fe_u(a0, a1, a2, a3);
t_2 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_1)) };
t_3 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_2)) };
return { let mut __t = t_0; let __v = t_3; __nm_push("strata.kernel.ledger.balance_needs", &mut __t, __v); __t };
}

fn k_strata_kernel_ledger_balance_needs_54d19970_u_kf5c55b00__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_u_kf5c55b00() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(1201900437459442501u64, "k_strata_kernel_ledger_balance_needs_54d19970_u_kf5c55b00", k_strata_kernel_ledger_balance_needs_54d19970_u_kf5c55b00__nm_init) }

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d(mut a0: Tstd_Option_7f437f1b) -> Tstd_Map_b2ba5ea5 {
let mut r_12: Tstd_Map_b2ba5ea5;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_12 = k_std_map_empty_9f156b34();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerState;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<Vec<Tstd_Tuple2_ca22d448>>;
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>;
let mut t_8: Arc<Vec<Tstd_Tuple2_9ec58984>>;
let mut t_9: u64;
let mut t_10: u64;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_entries_220faf6d(v_0.f_0);
t_7 = { (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_9ec58984 { k_strata_kernel_ledger_chain_heads_b1605b4d_l_3(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>) };
t_8 = Arc::new(Vec::<Tstd_Tuple2_9ec58984>::new());
t_9 = 0u64;
t_10 = (t_2.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.ledger_chain.heads");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(t_2[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.ledger_chain.heads", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
r_12 = k_std_map_of_entries_301b10ef_u(t_1, t_8);
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d_l_3(mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984 {
let mut t_4: u64;
let mut t_5: Tstd_Option_ac72a09a;
let mut t_6: Tstd_Tuple2_0f71ec24;
t_4 = a0.f_1.f_5.clone();
t_5 = a0.f_1.f_9;
t_6 = Tstd_Tuple2_0f71ec24 { f_0: t_4, f_1: t_5 };
return Tstd_Tuple2_9ec58984 { f_0: a0.f_0, f_1: t_6 };
}

pub fn k_strata_kernel_ledger_declarations_91c22ab5(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_LedgerDeclarations {
let mut r_1: Tstrata_types_LedgerDeclarations;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_1 = k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5();
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerDeclarations;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5__nm_init() -> Tstrata_types_LedgerDeclarations {
let mut t_0: Tstd_Map_918c0c4a;
let mut t_1: Tstd_Map_19741f96;
let mut t_2: Arc<Vec<Tstrata_types_LedgerLimit>>;
t_0 = k_std_map_empty_51f5c724();
t_1 = k_std_map_empty_80467b7b();
t_2 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
return Tstrata_types_LedgerDeclarations { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5() -> Tstrata_types_LedgerDeclarations { __nm_konst(13370446059208605495u64, "k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5", k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5__nm_init) }

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_0: u32;
let mut t_1: u32;
let mut t_2: Tstrata_types_Result_3de91a2c;
let mut r_14: Tstrata_types_Result_2444e8aa;
t_0 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_1 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_2 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_0, t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
let mut v_3: u32;
let mut x_4: Tstrata_types_LedgerAccountId;
let mut x_5: u32;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_7: Tstrata_types_LedgerNeed;
let mut t_8: Tstrata_types_StateNeed;
let mut t_9: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_10: Tstrata_types_LedgerNeed;
let mut t_11: Tstrata_types_StateNeed;
let mut t_12: Arc<Vec<Tstrata_types_StateNeed>>;
v_3 = __f0;
x_4 = k_strata_kernel_ledger_account_id_baae09fe_u(a0, a1, a2, a3);
x_5 = (v_3).wrapping_add(1u32);
t_6 = k_strata_kernel_ledger_entries_needs_f369df3b_u_kf5484e0a();
t_7 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_4.clone())) };
t_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_7)) };
t_9 = { let mut __t = t_6; let __v = t_8; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
t_10 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_4, a4, x_5)) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_10)) };
t_12 = { let mut __t = t_9; let __v = t_11; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
r_14 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_12)) };
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
let mut v_13: Tstrata_types_DomainError;
v_13 = __f0;
r_14 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_ledger_entries_needs_f369df3b_u_kf5484e0a__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_u_kf5484e0a() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(17213047680740054486u64, "k_strata_kernel_ledger_entries_needs_f369df3b_u_kf5484e0a", k_strata_kernel_ledger_entries_needs_f369df3b_u_kf5484e0a__nm_init) }

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut r_1: Arc<Vec<Tstrata_types_LedgerEntry>>;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_1 = k_strata_kernel_ledger_entries_of_8fb5aec8_u_k9dc1f81d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
v_0 = __f0;
r_1 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_entries_of_8fb5aec8_u_k9dc1f81d__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8_u_k9dc1f81d() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(15543163768576260029u64, "k_strata_kernel_ledger_entries_of_8fb5aec8_u_k9dc1f81d", k_strata_kernel_ledger_entries_of_8fb5aec8_u_k9dc1f81d__nm_init) }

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

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2_u(mut a0: Tstrata_types_LedgerExpiry, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: i64;
t_0 = ((a0.f_1) as i64);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(a0.f_0, a1, t_0);
}

pub fn k_strata_kernel_ledger_header_of_0af356f5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut r_1: Tstd_Option_ddb9eb7d;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_1 = k_strata_kernel_ledger_header_of_0af356f5_u_k1d549843();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
v_0 = __f0;
r_1 = k_strata_kernel_ledger_header_1054e0dd_u(v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_header_of_0af356f5_u_k1d549843__nm_init() -> Tstd_Option_ddb9eb7d {
return Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}

pub fn k_strata_kernel_ledger_header_of_0af356f5_u_k1d549843() -> Tstd_Option_ddb9eb7d { __nm_konst(12251462638194013143u64, "k_strata_kernel_ledger_header_of_0af356f5_u_k1d549843", k_strata_kernel_ledger_header_of_0af356f5_u_k1d549843__nm_init) }

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_u(mut a0: Tstrata_types_TenantId, mut a1: Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_3: u64;
let mut t_4: u64;
let mut x_7: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_9: Tstd_Set_434a496e;
t_0 = k_strata_kernel_ledger_intent_needs_b95cc166_u_kd1f820c5();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.intent_needs");
let mut t_2: Tstrata_types_LedgerPostingRequest;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_ledger_posting_needs_ea575041_u(a0.clone(), t_2);
t_1 = k_std_array_concat_9cd32787_u(t_1, t_6);
t_3 = (t_3).wrapping_add(1u64);
}
x_7 = t_1;
t_8 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_9 = k_std_set_of_array_e6506419_u(t_8, x_7);
return k_std_set_elements_51b64cf8(t_9);
}

fn k_strata_kernel_ledger_intent_needs_b95cc166_u_kd1f820c5__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_u_kd1f820c5() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(6020628375744237782u64, "k_strata_kernel_ledger_intent_needs_b95cc166_u_kd1f820c5", k_strata_kernel_ledger_intent_needs_b95cc166_u_kd1f820c5__nm_init) }

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
let mut t_0: Tstd_Option_fa0a2375;
let mut t_1: Tstrata_types_Result_691c0f6f;
let mut r_6: u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3.clone())) };
t_1 = k_strata_kernel_ledger_may_read_98ad4855_u(a0.clone(), a1.clone(), t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
let mut v_2: Tstrata_kernel_ledger_Reach;
let mut r_4: u8;
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_4 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
let mut t_3: Tstd_Option_fa0a2375;
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3)) };
r_4 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(a0, a1, a2, t_3, a4, a5);
}
_ => {
__nm_trap();
}
}
}
r_6 = r_4;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Option_fa0a2375) -> Tstrata_types_Result_691c0f6f {
let mut x_0: u8;
let mut t_1: Arc<String>;
let mut t_2: u8;
let mut r_7: Tstrata_types_Result_691c0f6f;
x_0 = k_strata_kernel_ledger_policy_bounded_285f5a72_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_2 = k_strata_kernel_ledger_holds_d112e576_u(a0, a1.clone(), t_1);
if (t_2) != 0 {
let mut r_3: Tstrata_kernel_ledger_Reach;
if (x_0) != 0 {
r_3 = k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de();
} else {
r_3 = k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5();
}
r_7 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(r_3)) };
} else {
let mut r_6: Tstrata_types_Result_691c0f6f;
if (x_0) != 0 {
r_6 = k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a();
} else {
let mut t_4: u8;
let mut r_5: Tstrata_types_Result_691c0f6f;
t_4 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1, a2);
if (t_4) != 0 {
r_5 = k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3();
} else {
r_5 = k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799();
}
r_6 = r_5;
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_kernel_ledger_Reach;
t_0 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3() -> Tstrata_types_Result_691c0f6f { __nm_konst(14712566402968681144u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3", k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5() -> Tstrata_kernel_ledger_Reach { __nm_konst(868762527646771696u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5", k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstd_Option_d7d56b19;
let mut t_5: Tstrata_types_DomainError;
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: Arc::new(String::from("permission:capability:ledger-read")), f_1: 0u8, f_2: Arc::new(String::from("does not hold ledger-read")) };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.may_read", &mut __t, __v); __t };
t_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_5 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("a read of the ledger needs ledger-read")), f_2: t_3, f_3: t_4 };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C1(t_5)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799() -> Tstrata_types_Result_691c0f6f { __nm_konst(13586694895114511828u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799", k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de() -> Tstrata_kernel_ledger_Reach { __nm_konst(6057783843586825752u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de", k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_kernel_ledger_Reach;
t_0 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a() -> Tstrata_types_Result_691c0f6f { __nm_konst(16170728760046858104u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a", k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a__nm_init) }

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_LedgerOwner) -> u8 {
let mut t_0: Tstd_Option_fa0a2375;
let mut t_1: Tstrata_types_Result_691c0f6f;
let mut r_4: u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a2)) };
t_1 = k_strata_kernel_ledger_may_read_98ad4855_u(a0, a1, t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
r_4 = 1u8;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_no_account_9eef99d8(mut a0: u8) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_0 = k_strata_kernel_ledger_no_account_9eef99d8_k1e6d1aea();
t_1 = k_strata_kernel_ledger_no_account_9eef99d8_ke2d04b23();
t_2 = k_strata_kernel_ledger_no_account_9eef99d8_k117218e1();
return k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
}

fn k_strata_kernel_ledger_no_account_9eef99d8_k117218e1__nm_init() -> Arc<String> {
return Arc::new(String::from("no such ledger account"));
}

pub fn k_strata_kernel_ledger_no_account_9eef99d8_k117218e1() -> Arc<String> { __nm_konst(16551881656287148565u64, "k_strata_kernel_ledger_no_account_9eef99d8_k117218e1", k_strata_kernel_ledger_no_account_9eef99d8_k117218e1__nm_init) }

fn k_strata_kernel_ledger_no_account_9eef99d8_k1e6d1aea__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_no_account_9eef99d8_k1e6d1aea() -> Tstrata_types_ErrorKind { __nm_konst(5075625759139824124u64, "k_strata_kernel_ledger_no_account_9eef99d8_k1e6d1aea", k_strata_kernel_ledger_no_account_9eef99d8_k1e6d1aea__nm_init) }

fn k_strata_kernel_ledger_no_account_9eef99d8_ke2d04b23__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-account"));
}

pub fn k_strata_kernel_ledger_no_account_9eef99d8_ke2d04b23() -> Arc<String> { __nm_konst(6042440058932154309u64, "k_strata_kernel_ledger_no_account_9eef99d8_ke2d04b23", k_strata_kernel_ledger_no_account_9eef99d8_ke2d04b23__nm_init) }

pub fn k_strata_kernel_ledger_own_owner_6b1aac48(mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3847f1f4 {
let mut r_2: Tstrata_types_Result_3847f1f4;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Tstrata_types_LedgerOwner;
v_0 = __f0;
t_1 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_0)) };
r_2 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_1)) };
}
_ => {
r_2 = k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9();
}
}
}
return r_2;
}

fn k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9__nm_init() -> Tstrata_types_Result_3847f1f4 {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstd_Option_d7d56b19;
let mut t_5: Tstrata_types_DomainError;
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: Arc::new(String::from("permission:capability:ledger-read-own")), f_1: 0u8, f_2: Arc::new(String::from("no signed-in person")) };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.own_owner", &mut __t, __v); __t };
t_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_5 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("a read of one's own ledger account needs a signed-in person")), f_2: t_3, f_3: t_4 };
return Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(t_5)) };
}

pub fn k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9() -> Tstrata_types_Result_3847f1f4 { __nm_konst(6297443579457835u64, "k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9", k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9__nm_init) }

pub fn k_strata_kernel_ledger_page_d6bef7f7_u(mut a0: Tstd_Option_e029f5cd, mut a1: u32, mut a2: u32) -> Tstrata_types_Result_3de91a2c {
let mut r_1: u32;
let mut x_2: u32;
let mut t_3: u8;
let mut r_19: Tstrata_types_Result_3de91a2c;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_1 = a1;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_0: u32;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = (((x_2) == (0u32)) as u8);
if (t_3) != 0 {
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_4 = k_strata_kernel_ledger_page_d6bef7f7_u_k9e530cf6();
t_5 = k_strata_kernel_ledger_page_d6bef7f7_u_k83076c0c();
t_6 = k_strata_kernel_ledger_page_d6bef7f7_u_k15c222fd();
t_7 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_4, t_5, t_6);
r_19 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_7)) };
} else {
let mut t_8: u8;
let mut r_18: Tstrata_types_Result_3de91a2c;
t_8 = (((a2) < (x_2)) as u8);
if (t_8) != 0 {
let mut t_9: Tstrata_types_ErrorKind;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Big;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_DomainError;
t_9 = k_strata_kernel_ledger_page_d6bef7f7_u_k9e530cf6();
t_10 = k_strata_kernel_ledger_page_d6bef7f7_u_k83076c0c();
t_11 = k_strata_kernel_ledger_page_d6bef7f7_u_k0bdcc75b();
t_12 = __nm_bofu(((a2) as u128));
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(t_11, &*{t_13});
t_15 = k_strata_kernel_ledger_page_d6bef7f7_u_kd689aa22();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_9, t_10, t_16);
r_18 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_17)) };
} else {
r_18 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C0(x_2)) };
}
r_19 = r_18;
}
return r_19;
}

fn k_strata_kernel_ledger_page_d6bef7f7_u_k0bdcc75b__nm_init() -> Arc<String> {
return Arc::new(String::from("a page holds at most "));
}

pub fn k_strata_kernel_ledger_page_d6bef7f7_u_k0bdcc75b() -> Arc<String> { __nm_konst(14037741551242121494u64, "k_strata_kernel_ledger_page_d6bef7f7_u_k0bdcc75b", k_strata_kernel_ledger_page_d6bef7f7_u_k0bdcc75b__nm_init) }

fn k_strata_kernel_ledger_page_d6bef7f7_u_k15c222fd__nm_init() -> Arc<String> {
return Arc::new(String::from("a page holds at least one item"));
}

pub fn k_strata_kernel_ledger_page_d6bef7f7_u_k15c222fd() -> Arc<String> { __nm_konst(1095528665805571085u64, "k_strata_kernel_ledger_page_d6bef7f7_u_k15c222fd", k_strata_kernel_ledger_page_d6bef7f7_u_k15c222fd__nm_init) }

fn k_strata_kernel_ledger_page_d6bef7f7_u_k83076c0c__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:page"));
}

pub fn k_strata_kernel_ledger_page_d6bef7f7_u_k83076c0c() -> Arc<String> { __nm_konst(2521711289059001023u64, "k_strata_kernel_ledger_page_d6bef7f7_u_k83076c0c", k_strata_kernel_ledger_page_d6bef7f7_u_k83076c0c__nm_init) }

fn k_strata_kernel_ledger_page_d6bef7f7_u_k9e530cf6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_ledger_page_d6bef7f7_u_k9e530cf6() -> Tstrata_types_ErrorKind { __nm_konst(17815084646494034074u64, "k_strata_kernel_ledger_page_d6bef7f7_u_k9e530cf6", k_strata_kernel_ledger_page_d6bef7f7_u_k9e530cf6__nm_init) }

fn k_strata_kernel_ledger_page_d6bef7f7_u_kd689aa22__nm_init() -> Arc<String> {
return Arc::new(String::from(" items"));
}

pub fn k_strata_kernel_ledger_page_d6bef7f7_u_kd689aa22() -> Arc<String> { __nm_konst(2474299623516578783u64, "k_strata_kernel_ledger_page_d6bef7f7_u_kd689aa22", k_strata_kernel_ledger_page_d6bef7f7_u_kd689aa22__nm_init) }

pub fn k_strata_kernel_ledger_partial_523eab0e_u(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_LedgerNeed, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut r_318: Tstrata_types_LedgerState;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
let mut v_0: Tstrata_types_LedgerAccountId;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstd_Option_ddb9eb7d;
let mut r_8: Tstrata_types_LedgerState;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_ledger_account_key_30bdee25(v_0);
t_3 = k_std_map_get_e55d82a7_u(t_1, a0.f_0, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_8 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_4: Tstrata_types_LedgerAccount;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstd_Map_6a04d885;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_ledger_account_key_30bdee25(v_4.f_0.clone());
t_7 = k_std_map_insert_c33152ce_u(t_5, a2.f_0, t_6, v_4);
r_8 = Tstrata_types_LedgerState { f_0: t_7, f_1: a2.f_1, f_2: a2.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_318 = r_8;
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
let mut v_9: Tstrata_types_LedgerAccountId;
let mut v_10: Arc<String>;
v_9 = __f0;
v_10 = __f1;
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o0(v_9, a0, v_10, a2);
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
let mut v_63: Tstrata_types_LedgerAccountId;
let mut v_64: Tstd_Option_dc91a3d8;
let mut v_65: u32;
v_63 = __f0;
v_64 = __f1;
v_65 = __f2;
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o1(v_63, a0, v_64, v_65, a2);
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
let mut v_123: Tstrata_types_LedgerUnit;
let mut v_124: Tstrata_types_LedgerScope;
let mut v_125: Tstrata_types_LedgerOrder;
let mut v_126: u32;
let mut v_127: u32;
v_123 = __f0;
v_124 = __f1;
v_125 = __f2;
v_126 = __f3;
v_127 = __f4;
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o2(v_123, v_124, a0, v_125, v_126, v_127, a2);
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
let mut v_176: Tstrata_types_LedgerUnit;
v_176 = __f0;
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o3(a0, v_176, a2);
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
let mut v_194: Tstrata_types_LedgerPoolName;
v_194 = __f0;
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o4(a0, v_194, a2);
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
let mut v_216: Tstrata_types_LedgerOwner;
let mut v_217: Tstrata_types_LedgerUnit;
let mut v_218: Tstrata_types_LedgerScope;
v_216 = __f0;
v_217 = __f1;
v_218 = __f2;
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o5(a0, v_216, v_217, v_218, a2);
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o6(a0, a2);
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
let mut v_303: Tstrata_types_LedgerUnit;
let mut v_304: i64;
let mut v_305: u32;
v_303 = __f0;
v_304 = __f1;
v_305 = __f2;
r_318 = k_strata_kernel_ledger_partial_523eab0e_u_o7(a0, v_304, v_305, v_303, a2);
}
_ => {
__nm_trap();
}
}
}
return r_318;
}

fn k_strata_kernel_ledger_partial_523eab0e_u_k49f76bb2__nm_init() -> Arc<Vec<Tstrata_types_LedgerAccount>> {
return Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_k49f76bb2() -> Arc<Vec<Tstrata_types_LedgerAccount>> { __nm_konst(8826780224867937436u64, "k_strata_kernel_ledger_partial_523eab0e_u_k49f76bb2", k_strata_kernel_ledger_partial_523eab0e_u_k49f76bb2__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_u_k7071718e__nm_init() -> Tstd_Option_7a827052 {
return Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_k7071718e() -> Tstd_Option_7a827052 { __nm_konst(4438152108059435666u64, "k_strata_kernel_ledger_partial_523eab0e_u_k7071718e", k_strata_kernel_ledger_partial_523eab0e_u_k7071718e__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(12735351481867876908u64, "k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85", k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c__nm_init() -> Tstd_Option_ddb9eb7d {
return Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c() -> Tstd_Option_ddb9eb7d { __nm_konst(259161872294309000u64, "k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c", k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_u_kc83db249__nm_init() -> Tstd_Option_93418ad5 {
return Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_kc83db249() -> Tstd_Option_93418ad5 { __nm_konst(2156962240221737914u64, "k_strata_kernel_ledger_partial_523eab0e_u_kc83db249", k_strata_kernel_ledger_partial_523eab0e_u_kc83db249__nm_init) }

fn k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(14503874165099403728u64, "k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03", k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03__nm_init) }

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_107(mut cp_108: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_109: u8;
t_109 = (((cp_108.f_1) < (a0.f_1)) as u8);
return ((t_109) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_115(mut cp_116: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_117: u8;
let mut t_118: u8;
t_117 = (((cp_116.f_1) < (a0.f_1)) as u8);
t_118 = ((t_117) ^ (1u8));
return ((t_118) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_128(mut cp_129: Tstrata_types_LedgerUnit, mut cp_131: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_130: u8;
let mut t_132: u8;
t_130 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_2, cp_129);
t_132 = k_strata_types_LedgerScope_eq_0e7e183a_u(a0.f_3, cp_131);
return ((t_130) & (t_132));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_142(mut cp_143: Tstrata_types_LedgerOrder, mut cp_144: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_145: Tstd_Ordering;
let mut r_146: u8;
t_145 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_143, a0, cp_144);
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_146 = 0u8;
}
_ => {
r_146 = 1u8;
}
}
}
return r_146;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_152(mut cp_153: Tstrata_types_LedgerOrder, mut cp_154: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_155: Tstd_Ordering;
let mut r_156: u8;
t_155 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_153, a0, cp_154);
{ let __nm_s = t_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_156 = 0u8;
}
_ => {
r_156 = 1u8;
}
}
}
return ((r_156) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_236(mut cp_237: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_237);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_247(mut cp_248: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_249: Tstd_Ordering;
let mut r_250: u8;
t_249 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_248);
{ let __nm_s = t_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_250 = 0u8;
}
_ => {
r_250 = 1u8;
}
}
}
return r_250;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_256(mut cp_257: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_258: Tstd_Ordering;
let mut r_259: u8;
t_258 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_257);
{ let __nm_s = t_258;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_259 = 0u8;
}
_ => {
r_259 = 1u8;
}
}
}
return ((r_259) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_275(mut cp_276: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_276);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_286(mut cp_287: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_288: Tstd_Ordering;
let mut r_289: u8;
t_288 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_287);
{ let __nm_s = t_288;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_289 = 0u8;
}
_ => {
r_289 = 1u8;
}
}
}
return r_289;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_295(mut cp_296: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_297: Tstd_Ordering;
let mut r_298: u8;
t_297 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_296);
{ let __nm_s = t_297;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_298 = 0u8;
}
_ => {
r_298 = 1u8;
}
}
}
return ((r_298) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_35(mut cp_36: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return (((a0.f_1) == (cp_36.f_1)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_46(mut cp_47: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_48: u8;
t_48 = (((cp_47.f_1) < (a0.f_1)) as u8);
return ((t_48) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_54(mut cp_55: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_56: u8;
let mut t_57: u8;
t_56 = (((cp_55.f_1) < (a0.f_1)) as u8);
t_57 = ((t_56) ^ (1u8));
return ((t_57) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_72(mut cp_73: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut r_75: u8;
{ let __nm_s = cp_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_75 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_74: u64;
v_74 = __f0;
r_75 = (((v_74) < (a0.f_1)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_75;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_96(mut cp_97: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return (((a0.f_1) == (cp_97.f_1)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o0(mut v_9: Tstrata_types_LedgerAccountId, mut a0: Tstrata_types_LedgerState, mut v_10: Arc<String>, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<String>;
let mut t_13: Tstd_Option_b0fec59b;
let mut r_25: Tstd_Option_7a827052;
let mut x_26: Tstd_Option_7a827052;
let mut r_62: Tstrata_types_LedgerState;
let mut r_318: Tstrata_types_LedgerState;
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_ledger_account_key_30bdee25(v_9);
t_13 = k_std_map_get_1c58c2e9_u(t_11, a0.f_1, t_12);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_25 = k_strata_kernel_ledger_partial_523eab0e_u_k7071718e();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_15: Tstd_Option_7a827052;
let mut t_16: Tstd_Option_7a827052;
let mut t_18: u64;
let mut t_19: u64;
v_14 = __f0;
t_15 = k_strata_kernel_ledger_partial_523eab0e_u_k7071718e();
t_16 = t_15;
t_18 = 0u64;
t_19 = (v_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_17: Tstrata_types_LedgerEntry;
let mut r_24: Tstd_Option_7a827052;
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = v_14[__nm_ix(t_18)].clone();
{ let __nm_s = t_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
let mut t_21: u8;
let mut r_22: Tstd_Option_7a827052;
t_21 = __nm_seq(&*{t_17.f_3.clone()}, &*{v_10.clone()});
if (t_21) != 0 {
r_22 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_17)) };
} else {
r_22 = k_strata_kernel_ledger_partial_523eab0e_u_k7071718e();
}
r_24 = r_22;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
r_24 = t_16;
}
_ => {
__nm_trap();
}
}
}
t_16 = r_24;
t_18 = (t_18).wrapping_add(1u64);
}
r_25 = t_16;
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
{ let __nm_s = x_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_62 = a2;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_27: Tstrata_types_LedgerEntry;
let mut x_28: Arc<String>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Tstd_Option_b0fec59b;
let mut r_32: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut x_33: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_38: u8;
let mut r_60: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_61: Tstd_Map_928d38c4;
v_27 = __f0;
x_28 = k_strata_kernel_ledger_account_key_30bdee25(v_27.f_0.clone());
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_std_map_get_1c58c2e9_u(t_29, a2.f_1.clone(), x_28.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_32 = k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
let mut v_31: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_31 = __f0;
r_32 = v_31;
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = { let __c0 = v_27.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_35(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_38 = k_std_array_any_618d8fc9_u(t_37, x_33.clone());
if (t_38) != 0 {
r_60 = x_33;
} else {
let mut t_39: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_40: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_41: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_43: u64;
let mut t_44: u64;
t_39 = { let mut __t = x_33; let __v = v_27; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_40 = k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03();
t_41 = t_40;
t_43 = 0u64;
t_44 = (t_39.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_42: Tstrata_types_LedgerEntry;
let mut t_49: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_50: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_51: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_52: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_53: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_58: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_59: Arc<Vec<Tstrata_types_LedgerEntry>>;
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = t_39[__nm_ix(t_43)].clone();
t_49 = { let __c0 = t_42.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_46(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_50 = k_std_array_filter_b5f35768_u(t_49, t_41.clone());
t_51 = k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03();
t_52 = { let mut __t = t_51; let __v = t_42.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_53 = k_std_array_concat_da9859ec_u(t_50, t_52);
t_58 = { let __c0 = t_42; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_54(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_59 = k_std_array_filter_b5f35768_u(t_58, t_41);
t_41 = k_std_array_concat_da9859ec_u(t_53, t_59);
t_43 = (t_43).wrapping_add(1u64);
}
r_60 = t_41;
}
t_61 = k_std_map_insert_9dcaf6ae_u(t_34, a2.f_1, x_28, r_60);
r_62 = Tstrata_types_LedgerState { f_0: a2.f_0, f_1: t_61, f_2: a2.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_318 = r_62;
return r_318;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o1(mut v_63: Tstrata_types_LedgerAccountId, mut a0: Tstrata_types_LedgerState, mut v_64: Tstd_Option_dc91a3d8, mut v_65: u32, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Arc<String>;
let mut t_68: Tstd_Option_b0fec59b;
let mut r_70: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut x_71: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_76: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut x_77: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_84: Tstrata_types_LedgerState;
let mut t_86: u64;
let mut t_87: u64;
let mut r_318: Tstrata_types_LedgerState;
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_ledger_account_key_30bdee25(v_63);
t_68 = k_std_map_get_1c58c2e9_u(t_66, a0.f_1, t_67);
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_70 = k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
let mut v_69: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_69 = __f0;
r_70 = v_69;
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_76 = { let __c0 = v_64; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_72(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
x_77 = k_std_array_filter_b5f35768_u(t_76, x_71);
t_78 = Big::S(0i64);
t_79 = __nm_bofu((((x_77.len() as u64)) as u128));
t_80 = __nm_bofu(((v_65) as u128));
t_81 = k_std_int_min_dc475d91_u(t_79, t_80);
t_82 = __nm_bofu((((x_77.len() as u64)) as u128));
if (((__nm_blt(t_78.clone(), Big::S(0i64))) | (((__nm_blt(t_81.clone(), Big::S(0i64))) | (((__nm_blt(t_82.clone(), t_78.clone())) | (__nm_blt(__nm_bsub(t_82.clone(), t_78.clone()), t_81.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_83 = __nm_arr_slice("strata.kernel.ledger.partial", x_77, ((__nm_btos(t_78)) as u64), ((__nm_btos(t_81)) as u64));
t_84 = a2;
t_86 = 0u64;
t_87 = (t_83.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_85: Tstrata_types_LedgerEntry;
let mut x_89: Arc<String>;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_91: Tstd_Option_b0fec59b;
let mut r_93: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut x_94: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_99: u8;
let mut r_121: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_122: Tstd_Map_928d38c4;
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_83[__nm_ix(t_86)].clone();
x_89 = k_strata_kernel_ledger_account_key_30bdee25(t_85.f_0.clone());
t_90 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_91 = k_std_map_get_1c58c2e9_u(t_90, t_84.f_1.clone(), x_89.clone());
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_93 = k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
let mut v_92: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_92 = __f0;
r_93 = v_92;
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = { let __c0 = t_85.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_96(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_99 = k_std_array_any_618d8fc9_u(t_98, x_94.clone());
if (t_99) != 0 {
r_121 = x_94;
} else {
let mut t_100: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_101: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_102: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_104: u64;
let mut t_105: u64;
t_100 = { let mut __t = x_94; let __v = t_85; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_101 = k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03();
t_102 = t_101;
t_104 = 0u64;
t_105 = (t_100.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_103: Tstrata_types_LedgerEntry;
let mut t_110: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_111: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_112: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_113: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_114: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_119: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_120: Arc<Vec<Tstrata_types_LedgerEntry>>;
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_100[__nm_ix(t_104)].clone();
t_110 = { let __c0 = t_103.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_107(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_111 = k_std_array_filter_b5f35768_u(t_110, t_102.clone());
t_112 = k_strata_kernel_ledger_partial_523eab0e_u_kf05bfd03();
t_113 = { let mut __t = t_112; let __v = t_103.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_114 = k_std_array_concat_da9859ec_u(t_111, t_113);
t_119 = { let __c0 = t_103; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_115(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_120 = k_std_array_filter_b5f35768_u(t_119, t_102);
t_102 = k_std_array_concat_da9859ec_u(t_114, t_120);
t_104 = (t_104).wrapping_add(1u64);
}
r_121 = t_102;
}
t_122 = k_std_map_insert_9dcaf6ae_u(t_95, t_84.f_1, x_89, r_121);
t_84 = Tstrata_types_LedgerState { f_0: t_84.f_0, f_1: t_122, f_2: t_84.f_2 };
t_86 = (t_86).wrapping_add(1u64);
}
r_318 = t_84;
return r_318;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o2(mut v_123: Tstrata_types_LedgerUnit, mut v_124: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerState, mut v_125: Tstrata_types_LedgerOrder, mut v_126: u32, mut v_127: u32, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut t_133: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>;
let mut t_134: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut x_135: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_136: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_137: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_139: u64;
let mut t_140: u64;
let mut x_159: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_160: Big;
let mut t_161: Big;
let mut t_162: Big;
let mut t_163: Big;
let mut t_164: Big;
let mut t_165: Big;
let mut t_166: Big;
let mut t_167: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_168: Tstrata_types_LedgerState;
let mut t_170: u64;
let mut t_171: u64;
let mut r_318: Tstrata_types_LedgerState;
t_133 = { let __c0 = v_123; let __c1 = v_124; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_128(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_134 = k_std_map_values_0d00efc3(a0.f_0);
x_135 = k_std_array_filter_aa6cae92_u(t_133, t_134);
t_136 = k_strata_kernel_ledger_partial_523eab0e_u_k49f76bb2();
t_137 = t_136;
t_139 = 0u64;
t_140 = (x_135.len() as u64);
'l_L_141: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_138: Tstrata_types_LedgerAccount;
let mut t_147: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>;
let mut t_148: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_149: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_150: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_151: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_157: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>;
let mut t_158: Arc<Vec<Tstrata_types_LedgerAccount>>;
if ((((t_139) >= (t_140)) as u8)) != 0 {
break 'l_L_141;
} else {
}
t_138 = x_135[__nm_ix(t_139)].clone();
t_147 = { let __c0 = v_125.clone(); let __c1 = t_138.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_142(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_148 = k_std_array_filter_aa6cae92_u(t_147, t_137.clone());
t_149 = k_strata_kernel_ledger_partial_523eab0e_u_k49f76bb2();
t_150 = { let mut __t = t_149; let __v = t_138.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_151 = k_std_array_concat_bc870d85_u(t_148, t_150);
t_157 = { let __c0 = v_125.clone(); let __c1 = t_138; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_152(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_158 = k_std_array_filter_aa6cae92_u(t_157, t_137);
t_137 = k_std_array_concat_bc870d85_u(t_151, t_158);
t_139 = (t_139).wrapping_add(1u64);
}
x_159 = t_137;
t_160 = Big::S(0i64);
t_161 = __nm_bofu((((x_159.len() as u64)) as u128));
t_162 = __nm_bofu(((v_126) as u128));
t_163 = __nm_bofu(((v_127) as u128));
t_164 = __nm_badd(t_162, t_163);
t_165 = k_std_int_min_dc475d91_u(t_161, t_164);
t_166 = __nm_bofu((((x_159.len() as u64)) as u128));
if (((__nm_blt(t_160.clone(), Big::S(0i64))) | (((__nm_blt(t_165.clone(), Big::S(0i64))) | (((__nm_blt(t_166.clone(), t_160.clone())) | (__nm_blt(__nm_bsub(t_166.clone(), t_160.clone()), t_165.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_167 = __nm_arr_slice("strata.kernel.ledger.partial", x_159, ((__nm_btos(t_160)) as u64), ((__nm_btos(t_165)) as u64));
t_168 = a2;
t_170 = 0u64;
t_171 = (t_167.len() as u64);
'l_L_172: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_169: Tstrata_types_LedgerAccount;
let mut t_173: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_174: Arc<String>;
let mut t_175: Tstd_Map_6a04d885;
if ((((t_170) >= (t_171)) as u8)) != 0 {
break 'l_L_172;
} else {
}
t_169 = t_167[__nm_ix(t_170)].clone();
t_173 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = k_strata_kernel_ledger_account_key_30bdee25(t_169.f_0.clone());
t_175 = k_std_map_insert_c33152ce_u(t_173, t_168.f_0, t_174, t_169);
t_168 = Tstrata_types_LedgerState { f_0: t_175, f_1: t_168.f_1, f_2: t_168.f_2 };
t_170 = (t_170).wrapping_add(1u64);
}
r_318 = t_168;
return r_318;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o3(mut a0: Tstrata_types_LedgerState, mut v_176: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut t_177: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_178: Tstd_Option_ddb9eb7d;
let mut t_179: Tstd_Option_ddb9eb7d;
let mut t_181: u64;
let mut t_182: u64;
let mut x_188: Tstd_Option_ddb9eb7d;
let mut r_193: Tstrata_types_LedgerState;
let mut r_318: Tstrata_types_LedgerState;
t_177 = k_std_map_values_0d00efc3(a0.f_0);
t_178 = k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c();
t_179 = t_178;
t_181 = 0u64;
t_182 = (t_177.len() as u64);
'l_L_183: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_180: Tstrata_types_LedgerAccount;
let mut r_187: Tstd_Option_ddb9eb7d;
if ((((t_181) >= (t_182)) as u8)) != 0 {
break 'l_L_183;
} else {
}
t_180 = t_177[__nm_ix(t_181)].clone();
{ let __nm_s = t_179.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
let mut t_184: u8;
let mut r_185: Tstd_Option_ddb9eb7d;
t_184 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_180.f_2.clone(), v_176.clone());
if (t_184) != 0 {
r_185 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_180)) };
} else {
r_185 = k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c();
}
r_187 = r_185;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
r_187 = t_179;
}
_ => {
__nm_trap();
}
}
}
t_179 = r_187;
t_181 = (t_181).wrapping_add(1u64);
}
x_188 = t_179;
{ let __nm_s = x_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_193 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_189: Tstrata_types_LedgerAccount;
let mut t_190: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_191: Arc<String>;
let mut t_192: Tstd_Map_6a04d885;
v_189 = __f0;
t_190 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_191 = k_strata_kernel_ledger_account_key_30bdee25(v_189.f_0.clone());
t_192 = k_std_map_insert_c33152ce_u(t_190, a2.f_0, t_191, v_189);
r_193 = Tstrata_types_LedgerState { f_0: t_192, f_1: a2.f_1, f_2: a2.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_318 = r_193;
return r_318;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o4(mut a0: Tstrata_types_LedgerState, mut v_194: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut t_195: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_196: Tstd_Option_ddb9eb7d;
let mut t_197: Tstd_Option_ddb9eb7d;
let mut t_199: u64;
let mut t_200: u64;
let mut x_210: Tstd_Option_ddb9eb7d;
let mut r_215: Tstrata_types_LedgerState;
let mut r_318: Tstrata_types_LedgerState;
t_195 = k_std_map_values_0d00efc3(a0.f_0);
t_196 = k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c();
t_197 = t_196;
t_199 = 0u64;
t_200 = (t_195.len() as u64);
'l_L_201: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_198: Tstrata_types_LedgerAccount;
let mut r_209: Tstd_Option_ddb9eb7d;
if ((((t_199) >= (t_200)) as u8)) != 0 {
break 'l_L_201;
} else {
}
t_198 = t_195[__nm_ix(t_199)].clone();
{ let __nm_s = t_197.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
let mut r_206: u8;
let mut r_207: Tstd_Option_ddb9eb7d;
{ let __nm_s = t_198.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_206 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_202: Tstrata_types_LedgerOwner;
let mut r_205: u8;
v_202 = __f0.clone();
{ let __nm_s = v_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
r_205 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_204: Tstrata_types_LedgerPoolName;
v_204 = __f0;
r_205 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_204, v_194.clone());
}
_ => {
__nm_trap();
}
}
}
r_206 = r_205;
}
_ => {
__nm_trap();
}
}
}
if (r_206) != 0 {
r_207 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_198)) };
} else {
r_207 = k_strata_kernel_ledger_partial_523eab0e_u_kc3d2879c();
}
r_209 = r_207;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
r_209 = t_197;
}
_ => {
__nm_trap();
}
}
}
t_197 = r_209;
t_199 = (t_199).wrapping_add(1u64);
}
x_210 = t_197;
{ let __nm_s = x_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_215 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_211: Tstrata_types_LedgerAccount;
let mut t_212: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_213: Arc<String>;
let mut t_214: Tstd_Map_6a04d885;
v_211 = __f0;
t_212 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_213 = k_strata_kernel_ledger_account_key_30bdee25(v_211.f_0.clone());
t_214 = k_std_map_insert_c33152ce_u(t_212, a2.f_0, t_213, v_211);
r_215 = Tstrata_types_LedgerState { f_0: t_214, f_1: a2.f_1, f_2: a2.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_318 = r_215;
return r_318;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o5(mut a0: Tstrata_types_LedgerState, mut v_216: Tstrata_types_LedgerOwner, mut v_217: Tstrata_types_LedgerUnit, mut v_218: Tstrata_types_LedgerScope, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut r_220: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_221: Tstd_Option_93418ad5;
let mut t_222: Tstd_Option_93418ad5;
let mut t_224: u64;
let mut t_225: u64;
let mut x_231: Tstd_Option_93418ad5;
let mut r_264: Tstrata_types_LedgerState;
let mut r_318: Tstrata_types_LedgerState;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_220 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
let mut v_219: Arc<Vec<Tstrata_types_LedgerLimit>>;
v_219 = __f0;
r_220 = v_219;
}
_ => {
__nm_trap();
}
}
}
t_221 = k_strata_kernel_ledger_partial_523eab0e_u_kc83db249();
t_222 = t_221;
t_224 = 0u64;
t_225 = (r_220.len() as u64);
'l_L_226: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_223: Tstrata_types_LedgerLimit;
let mut r_230: Tstd_Option_93418ad5;
if ((((t_224) >= (t_225)) as u8)) != 0 {
break 'l_L_226;
} else {
}
t_223 = r_220[__nm_ix(t_224)].clone();
{ let __nm_s = t_222.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
let mut t_227: u8;
let mut r_228: Tstd_Option_93418ad5;
t_227 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_223.clone(), v_216.clone(), v_217.clone(), v_218.f_0.clone());
if (t_227) != 0 {
r_228 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_223)) };
} else {
r_228 = k_strata_kernel_ledger_partial_523eab0e_u_kc83db249();
}
r_230 = r_228;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
r_230 = t_222;
}
_ => {
__nm_trap();
}
}
}
t_222 = r_230;
t_224 = (t_224).wrapping_add(1u64);
}
x_231 = t_222;
{ let __nm_s = x_231;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_93418ad5::C0 => {
r_264 = a2;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_232: Tstrata_types_LedgerLimit;
let mut r_234: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut x_235: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_238: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut t_239: u8;
let mut r_262: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_263: Tstd_Option_e6c55bcd;
v_232 = __f0;
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_234 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
let mut v_233: Arc<Vec<Tstrata_types_LedgerLimit>>;
v_233 = __f0;
r_234 = v_233;
}
_ => {
__nm_trap();
}
}
}
x_235 = r_234;
t_238 = { let __c0 = v_232.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_236(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_239 = k_std_array_any_b535d3c4_u(t_238, x_235.clone());
if (t_239) != 0 {
r_262 = x_235;
} else {
let mut t_240: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_241: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_242: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_244: u64;
let mut t_245: u64;
t_240 = { let mut __t = x_235; let __v = v_232; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_241 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
t_242 = t_241;
t_244 = 0u64;
t_245 = (t_240.len() as u64);
'l_L_246: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_243: Tstrata_types_LedgerLimit;
let mut t_251: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut t_252: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_253: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_254: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_255: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_260: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut t_261: Arc<Vec<Tstrata_types_LedgerLimit>>;
if ((((t_244) >= (t_245)) as u8)) != 0 {
break 'l_L_246;
} else {
}
t_243 = t_240[__nm_ix(t_244)].clone();
t_251 = { let __c0 = t_243.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_247(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_252 = k_std_array_filter_8eab7c17_u(t_251, t_242.clone());
t_253 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
t_254 = { let mut __t = t_253; let __v = t_243.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_255 = k_std_array_concat_006338b0_u(t_252, t_254);
t_260 = { let __c0 = t_243; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_256(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_261 = k_std_array_filter_8eab7c17_u(t_260, t_242);
t_242 = k_std_array_concat_006338b0_u(t_255, t_261);
t_244 = (t_244).wrapping_add(1u64);
}
r_262 = t_242;
}
t_263 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_262)) };
r_264 = Tstrata_types_LedgerState { f_0: a2.f_0, f_1: a2.f_1, f_2: t_263 };
}
_ => {
__nm_trap();
}
}
}
r_318 = r_264;
return r_318;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o6(mut a0: Tstrata_types_LedgerState, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut r_266: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_267: Tstrata_types_LedgerState;
let mut t_269: u64;
let mut t_270: u64;
let mut r_318: Tstrata_types_LedgerState;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_266 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
let mut v_265: Arc<Vec<Tstrata_types_LedgerLimit>>;
v_265 = __f0;
r_266 = v_265;
}
_ => {
__nm_trap();
}
}
}
t_267 = a2;
t_269 = 0u64;
t_270 = (r_266.len() as u64);
'l_L_271: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_268: Tstrata_types_LedgerLimit;
let mut r_273: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut x_274: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_277: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut t_278: u8;
let mut r_301: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_302: Tstd_Option_e6c55bcd;
if ((((t_269) >= (t_270)) as u8)) != 0 {
break 'l_L_271;
} else {
}
t_268 = r_266[__nm_ix(t_269)].clone();
{ let __nm_s = t_267.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_273 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
let mut v_272: Arc<Vec<Tstrata_types_LedgerLimit>>;
v_272 = __f0;
r_273 = v_272;
}
_ => {
__nm_trap();
}
}
}
x_274 = r_273;
t_277 = { let __c0 = t_268.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_275(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_278 = k_std_array_any_b535d3c4_u(t_277, x_274.clone());
if (t_278) != 0 {
r_301 = x_274;
} else {
let mut t_279: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_280: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_281: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_283: u64;
let mut t_284: u64;
t_279 = { let mut __t = x_274; let __v = t_268; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_280 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
t_281 = t_280;
t_283 = 0u64;
t_284 = (t_279.len() as u64);
'l_L_285: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_282: Tstrata_types_LedgerLimit;
let mut t_290: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut t_291: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_292: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_293: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_294: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_299: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut t_300: Arc<Vec<Tstrata_types_LedgerLimit>>;
if ((((t_283) >= (t_284)) as u8)) != 0 {
break 'l_L_285;
} else {
}
t_282 = t_279[__nm_ix(t_283)].clone();
t_290 = { let __c0 = t_282.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_286(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_291 = k_std_array_filter_8eab7c17_u(t_290, t_281.clone());
t_292 = k_strata_kernel_ledger_partial_523eab0e_u_ka9136a85();
t_293 = { let mut __t = t_292; let __v = t_282.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_294 = k_std_array_concat_006338b0_u(t_291, t_293);
t_299 = { let __c0 = t_282; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_295(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_300 = k_std_array_filter_8eab7c17_u(t_299, t_281);
t_281 = k_std_array_concat_006338b0_u(t_294, t_300);
t_283 = (t_283).wrapping_add(1u64);
}
r_301 = t_281;
}
t_302 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_301)) };
t_267 = Tstrata_types_LedgerState { f_0: t_267.f_0, f_1: t_267.f_1, f_2: t_302 };
t_269 = (t_269).wrapping_add(1u64);
}
r_318 = t_267;
return r_318;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_o7(mut a0: Tstrata_types_LedgerState, mut v_304: i64, mut v_305: u32, mut v_303: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut t_306: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_307: Tstrata_types_Timestamp;
let mut t_308: Big;
let mut x_309: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_310: Tstrata_types_LedgerState;
let mut t_312: u64;
let mut t_313: u64;
let mut r_318: Tstrata_types_LedgerState;
t_306 = k_std_map_values_0d00efc3(a0.f_0);
t_307 = Tstrata_types_Timestamp { f_0: v_304 };
t_308 = __nm_bofu(((v_305) as u128));
x_309 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(t_306, v_303, t_307, t_308);
t_310 = a2;
t_312 = 0u64;
t_313 = (x_309.len() as u64);
'l_L_314: loop {
__nm_tick("strata.kernel.ledger.partial");
let mut t_311: Tstrata_types_LedgerAccount;
let mut t_315: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_316: Arc<String>;
let mut t_317: Tstd_Map_6a04d885;
if ((((t_312) >= (t_313)) as u8)) != 0 {
break 'l_L_314;
} else {
}
t_311 = x_309[__nm_ix(t_312)].clone();
t_315 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_316 = k_strata_kernel_ledger_account_key_30bdee25(t_311.f_0.clone());
t_317 = k_std_map_insert_c33152ce_u(t_315, t_310.f_0, t_316, t_311);
t_310 = Tstrata_types_LedgerState { f_0: t_317, f_1: t_310.f_1, f_2: t_310.f_2 };
t_312 = (t_312).wrapping_add(1u64);
}
r_318 = t_310;
return r_318;
}

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83();
}

fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger"));
}

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83() -> Arc<String> { __nm_konst(4619643640481265423u64, "k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83", k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83__nm_init) }

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_fa0a2375, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
let mut r_5: u8;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut t_1: u8;
let mut t_2: Tstd_Option_7a827052;
let mut x_3: Tstrata_types_Record;
let mut t_4: u8;
t_1 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), a3.clone());
t_2 = k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9();
x_3 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(a3, a4.clone(), a5, t_2);
t_4 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, a4, x_3);
r_5 = ((t_1) | (t_4));
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9__nm_init() -> Tstd_Option_7a827052 {
return Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9() -> Tstd_Option_7a827052 { __nm_konst(8072330449867501376u64, "k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9", k_strata_kernel_ledger_policy_account_perm_667cf088_u_k1613f4b9__nm_init) }

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut x_0: Tstd_Set_a4e5261e;
let mut t_12: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>;
let mut t_13: Tstd_Map_c09b7cca;
let mut t_14: Arc<Vec<Tstrata_types_PolicyDef>>;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_12 = { let __c0 = x_0; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_13 = a0.f_5.f_6;
t_14 = k_std_map_values_8f64977d(t_13);
return k_std_array_any_44989b9c_u(t_12, t_14);
}

fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76() -> Tstrata_types_Action { __nm_konst(8463219485019204697u64, "k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76", k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76__nm_init) }

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_1(mut cp_9: Tstd_Set_a4e5261e, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut r_4: u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_Action;
let mut t_7: u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_10: u8;
let mut t_11: u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C4(__f0) => {
r_4 = 1u8;
}
_ => {
r_4 = 0u8;
}
}
}
t_5 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_ledger_policy_bounded_285f5a72_u_k466f2a76();
t_7 = k_std_set_has_996aac9e_u(t_5, a0.f_3, t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_4580e789_u(t_8, cp_9, a0.f_1);
t_11 = ((t_7) & (t_10));
return ((r_4) & (t_11));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>, mut a6: Tstrata_types_LedgerEntry) -> u8 {
let mut t_0: Tstd_Option_fa0a2375;
let mut t_1: u8;
let mut t_2: Tstd_Option_fa0a2375;
let mut t_3: Tstd_Option_7a827052;
let mut x_4: Tstrata_types_Record;
let mut t_5: u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3.clone())) };
t_1 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), t_0);
t_2 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3)) };
t_3 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a6)) };
x_4 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_2, a4.clone(), a5, t_3);
t_5 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, a4, x_4);
return ((t_1) | (t_5));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerAccount, mut a4: Tstrata_types_LedgerEntry) -> u8 {
let mut x_0: Arc<String>;
let mut t_1: u8;
let mut t_2: Tstd_Option_7a827052;
let mut x_3: Tstrata_types_Record;
let mut t_4: u8;
x_0 = a3.f_3.f_0;
t_1 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), a3.f_1.clone());
t_2 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a4)) };
x_3 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(a3.f_1, a3.f_2.clone(), x_0, t_2);
t_4 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, a3.f_2, x_3);
return ((t_1) | (t_4));
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_u(mut a0: Tstrata_types_Principal, mut a1: Tstd_Option_fa0a2375) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut r_5: u8;
v_0 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_1: Tstrata_types_LedgerOwner;
let mut r_4: u8;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_2: Tstrata_types_PrincipalId;
v_2 = __f0;
r_4 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0, v_2);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_4 = 0u8;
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
r_6 = r_5;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerUnit, mut a4: Tstrata_types_Record) -> u8 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Tstrata_types_Action;
let mut t_2: Tstd_Option_1e37c2cf;
let mut t_3: Tstrata_types_Resource;
let mut t_4: Tstrata_kernel_rules_Subject;
let mut t_5: Tstd_Option_af2ab5ca;
let mut t_6: Tstd_Tuple2_2c640bef;
let mut t_7: Tstrata_types_Action;
let mut t_8: Tstrata_types_Resource;
let mut t_9: Tstrata_kernel_rules_Subject;
let mut t_10: Tstd_Option_af2ab5ca;
let mut t_11: Tstd_Tuple2_2c640bef;
x_0 = a0.f_5.clone();
t_1 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48();
t_2 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C1(a3)) };
t_3 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_2)) };
t_4 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4.clone());
t_5 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac();
t_6 = k_strata_kernel_rules_authorize_6067ffab_u(a0.clone(), x_0.clone(), a1.clone(), a2.clone(), t_1, t_3, t_4, t_5);
t_7 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48();
t_8 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464();
t_9 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4);
t_10 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac();
t_11 = k_strata_kernel_rules_authorize_6067ffab_u(a0, x_0, a1, a2, t_7, t_8, t_9, t_10);
return ((t_6.f_0) | (t_11.f_0));
}

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48() -> Tstrata_types_Action { __nm_konst(3584388074928599717u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48", k_strata_kernel_ledger_policy_permitted_b49f4633_u_k0dcfcc48__nm_init) }

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464__nm_init() -> Tstrata_types_Resource {
let mut t_0: Tstd_Option_1e37c2cf;
t_0 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C0) };
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_0)) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464() -> Tstrata_types_Resource { __nm_konst(501351454029019671u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464", k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464__nm_init) }

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac() -> Tstd_Option_af2ab5ca { __nm_konst(8107343232937582068u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac", k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac__nm_init) }

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(mut a0: Tstd_Option_fa0a2375, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<String>, mut a3: Tstd_Option_7a827052) -> Tstrata_types_Record {
let mut t_0: Tstrata_types_RecordId;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_ObjectTypeId;
let mut t_3: Tstd_Option_1e1b3699;
let mut t_4: Tstrata_types_Timestamp;
let mut t_5: Tstrata_types_Timestamp;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_10: Tstd_Map_53439446;
let mut t_11: Tstrata_types_FieldId;
let mut r_16: Tstd_Option_ac72a09a;
let mut t_17: Tstrata_types_Value;
let mut t_18: Tstd_Map_53439446;
let mut t_19: Tstrata_types_FieldId;
let mut r_24: Tstd_Option_ac72a09a;
let mut t_25: Tstrata_types_Value;
let mut t_26: Tstd_Map_53439446;
let mut t_27: Tstrata_types_FieldId;
let mut t_28: Tstrata_types_Value;
let mut t_29: Tstd_Map_53439446;
let mut t_30: Tstrata_types_FieldId;
let mut t_31: Tstrata_types_Value;
let mut x_32: Tstd_Map_53439446;
let mut r_53: Tstd_Map_53439446;
t_0 = Tstrata_types_RecordId { f_0: 0u64 };
t_1 = k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(0u8);
t_2 = Tstrata_types_ObjectTypeId { f_0: t_1 };
t_3 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9();
t_4 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_map_empty_4af37d18();
t_11 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_16 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_12: Tstrata_types_LedgerOwner;
let mut r_15: Tstd_Option_ac72a09a;
v_12 = __f0.clone();
{ let __nm_s = v_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_13: Tstrata_types_PrincipalId;
v_13 = __f0;
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_13.f_0)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_15 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
t_17 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_16);
t_18 = k_std_map_insert_a112722b_u(t_9, t_10, t_11, t_17);
t_19 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_24 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_20: Tstrata_types_LedgerOwner;
let mut r_23: Tstd_Option_ac72a09a;
v_20 = __f0;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
r_23 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_22: Tstrata_types_LedgerPoolName;
v_22 = __f0;
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_22.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
t_25 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_24);
t_26 = k_std_map_insert_a112722b_u(t_8, t_18, t_19, t_25);
t_27 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810();
t_28 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0)) };
t_29 = k_std_map_insert_a112722b_u(t_7, t_26, t_27, t_28);
t_30 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b();
t_31 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a2)) };
x_32 = k_std_map_insert_a112722b_u(t_6, t_29, t_30, t_31);
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_53 = x_32;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_33: Tstrata_types_LedgerEntry;
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_38: Tstrata_types_FieldId;
let mut t_39: i64;
let mut t_40: Tstrata_types_Value;
let mut t_41: Tstd_Map_53439446;
let mut t_42: Tstrata_types_FieldId;
let mut t_43: Tstrata_types_Value;
let mut t_44: Tstd_Map_53439446;
let mut t_45: Tstrata_types_FieldId;
let mut r_47: Tstd_Option_ac72a09a;
let mut t_48: Tstrata_types_Value;
let mut t_49: Tstd_Map_53439446;
let mut t_50: Tstrata_types_FieldId;
let mut t_51: i64;
let mut t_52: Tstrata_types_Value;
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444();
t_39 = v_33.f_2.f_0;
t_40 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_39)) };
t_41 = k_std_map_insert_a112722b_u(t_37, x_32, t_38, t_40);
t_42 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8();
t_43 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_33.f_4)) };
t_44 = k_std_map_insert_a112722b_u(t_36, t_41, t_42, t_43);
t_45 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc();
{ let __nm_s = v_33.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_47 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_46: Tstrata_types_PrincipalId;
v_46 = __f0;
r_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_46.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_48 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_47);
t_49 = k_std_map_insert_a112722b_u(t_35, t_44, t_45, t_48);
t_50 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5();
t_51 = v_33.f_6.f_0;
t_52 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_51)) };
r_53 = k_std_map_insert_a112722b_u(t_34, t_49, t_50, t_52);
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_Record { f_0: t_0, f_1: t_2, f_2: 0u64, f_3: t_3, f_4: t_4, f_5: t_5, f_6: r_53 };
}

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("scope")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b() -> Tstrata_types_FieldId { __nm_konst(12798453200139901962u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("unit")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810() -> Tstrata_types_FieldId { __nm_konst(12130721829773168505u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9() -> Tstd_Option_1e1b3699 { __nm_konst(15045080242735646842u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k43f12fc9__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("at")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5() -> Tstrata_types_FieldId { __nm_konst(6615021974672603169u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128() -> Tstd_Option_ac72a09a { __nm_konst(8813748465357197604u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("amount")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444() -> Tstrata_types_FieldId { __nm_konst(14016871469050494323u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("caused_by")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc() -> Tstrata_types_FieldId { __nm_konst(406930503957924284u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("pool")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077() -> Tstrata_types_FieldId { __nm_konst(4689442015243905249u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("reason")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8() -> Tstrata_types_FieldId { __nm_konst(1324429101043633431u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8__nm_init) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: Arc::new(String::from("owner")) };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92() -> Tstrata_types_FieldId { __nm_konst(6727885358570665906u64, "k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92", k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92__nm_init) }

pub fn k_strata_kernel_ledger_policy_text_or_null_20ec376e(mut a0: Tstd_Option_ac72a09a) -> Tstrata_types_Value {
let mut r_1: Tstrata_types_Value;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1 = k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_0: Arc<String>;
v_0 = __f0;
r_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46() -> Tstrata_types_Value { __nm_konst(17114191642144189289u64, "k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46", k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46__nm_init) }

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
let mut r_35: Arc<Vec<Tstrata_types_LedgerPoolName>>;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
let mut t_0: Arc<Vec<Tstrata_types_LedgerPoolName>>;
t_0 = k_strata_kernel_ledger_pool_tree_a1314f42_u_k9eb7a630();
r_35 = { let mut __t = t_0; let __v = a1; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_1: Tstrata_types_LedgerDeclarations;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut x_6: Arc<Vec<Big>>;
let mut t_7: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_8: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_9: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_11: u64;
let mut t_12: u64;
v_1 = __f0;
t_2 = Big::S(0i64);
t_3 = Big::S(1i64);
t_4 = k_std_map_size_25989d45(v_1.f_1.clone());
t_5 = __nm_badd(t_3, t_4);
x_6 = k_std_array_range_b5e8a0dd_u(t_2, t_5);
t_7 = k_strata_kernel_ledger_pool_tree_a1314f42_u_k9eb7a630();
t_8 = { let mut __t = t_7; let __v = a1; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
t_9 = t_8;
t_11 = 0u64;
t_12 = (x_6.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
let mut t_10: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut r_34: Arc<Vec<Tstrata_types_LedgerPoolName>>;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = x_6[__nm_ix(t_11)].clone();
t_14 = __nm_bofu((((t_9.len() as u64)) as u128));
t_15 = __nm_blt(t_10.clone(), t_14);
if (t_15) != 0 {
let mut t_16: Big;
let mut x_17: Tstrata_types_LedgerPoolName;
let mut t_18: Arc<Vec<Tstd_Tuple2_44ac1e82>>;
let mut t_19: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_21: u64;
let mut t_22: u64;
t_16 = __nm_bofu((((t_9.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_10.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.pool_tree", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_17 = t_9[__nm_ix(((__nm_btos(t_10)) as u64))].clone();
t_18 = k_std_map_entries_e2bdb017(v_1.f_1.clone());
t_19 = t_9;
t_21 = 0u64;
t_22 = (t_18.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
let mut t_20: Tstd_Tuple2_44ac1e82;
let mut t_24: Tstd_Option_be921c6a;
let mut r_26: u8;
let mut t_29: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>;
let mut t_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut r_33: Arc<Vec<Tstrata_types_LedgerPoolName>>;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_18[__nm_ix(t_21)].clone();
t_24 = t_20.f_1.f_2;
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
let mut v_25: Tstrata_types_LedgerPoolName;
v_25 = __f0;
r_26 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_25, x_17.clone());
}
_ => {
__nm_trap();
}
}
}
t_29 = { let __c0 = t_20.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_tree_a1314f42_u_l_27(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_30 = k_std_array_any_30dea2ad_u(t_29, t_19.clone());
t_31 = ((t_30) ^ (1u8));
t_32 = ((r_26) & (t_31));
if (t_32) != 0 {
r_33 = { let mut __t = t_19; let __v = t_20.f_0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
} else {
r_33 = t_19;
}
t_19 = r_33;
t_21 = (t_21).wrapping_add(1u64);
}
r_34 = t_19;
} else {
r_34 = t_9;
}
t_9 = r_34;
t_11 = (t_11).wrapping_add(1u64);
}
r_35 = t_9;
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_ledger_pool_tree_a1314f42_u_k9eb7a630__nm_init() -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
return Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_u_k9eb7a630() -> Arc<Vec<Tstrata_types_LedgerPoolName>> { __nm_konst(2595620738535024723u64, "k_strata_kernel_ledger_pool_tree_a1314f42_u_k9eb7a630", k_strata_kernel_ledger_pool_tree_a1314f42_u_k9eb7a630__nm_init) }

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_u_l_27(mut cp_28: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_28);
}

pub fn k_strata_kernel_ledger_post_2c275c46_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerPostingRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
t_0 = k_strata_kernel_ledger_post_2c275c46_u_k3859fc18();
return k_strata_kernel_ledger_post_after_999b81e7_u(a0, t_0, a1, a2);
}

fn k_strata_kernel_ledger_post_2c275c46_u_k3859fc18__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_post_2c275c46_u_k3859fc18() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(4784160696753158383u64, "k_strata_kernel_ledger_post_2c275c46_u_k3859fc18", k_strata_kernel_ledger_post_2c275c46_u_k3859fc18__nm_init) }

pub fn k_strata_kernel_ledger_posting_needs_ea575041_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut x_0: Arc<String>;
let mut x_1: Tstrata_types_LedgerAccountId;
let mut t_2: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_3: Tstrata_types_LedgerNeed;
let mut t_4: Tstrata_types_StateNeed;
let mut t_5: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_6: Tstrata_types_LedgerNeed;
let mut t_7: Tstrata_types_StateNeed;
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_9: Tstrata_types_LedgerScope;
let mut t_10: Tstrata_types_LedgerNeed;
let mut t_11: Tstrata_types_StateNeed;
x_0 = k_strata_kernel_ledger_scope_text_dc8db58d(a1.f_6);
x_1 = k_strata_kernel_ledger_account_id_baae09fe_u(a0, a1.f_0.clone(), a1.f_1.clone(), x_0.clone());
t_2 = k_strata_kernel_ledger_posting_needs_ea575041_u_kfe6a1977();
t_3 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_1.clone())) };
t_4 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_3)) };
t_5 = { let mut __t = t_2; let __v = t_4; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_6 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(x_1, a1.f_3)) };
t_7 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_6)) };
t_8 = { let mut __t = t_5; let __v = t_7; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_9 = k_strata_kernel_ledger_scope_value_6b18bec3(x_0);
t_10 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(a1.f_0, a1.f_1, t_9)) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_10)) };
return { let mut __t = t_8; let __v = t_11; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
}

fn k_strata_kernel_ledger_posting_needs_ea575041_u_kfe6a1977__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_posting_needs_ea575041_u_kfe6a1977() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(12723730885444516803u64, "k_strata_kernel_ledger_posting_needs_ea575041_u_kfe6a1977", k_strata_kernel_ledger_posting_needs_ea575041_u_kfe6a1977__nm_init) }

pub fn k_strata_kernel_ledger_rank_order_8a7075c3(mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { k_strata_kernel_ledger_rank_order_8a7075c3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>) };
}

fn k_strata_kernel_ledger_rank_order_8a7075c3_k964afb75__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_k964afb75() -> Tstd_Ordering { __nm_konst(4615725509868472779u64, "k_strata_kernel_ledger_rank_order_8a7075c3_k964afb75", k_strata_kernel_ledger_rank_order_8a7075c3_k964afb75__nm_init) }

fn k_strata_kernel_ledger_rank_order_8a7075c3_kc444d18c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_kc444d18c() -> Tstd_Ordering { __nm_konst(17428243804367523680u64, "k_strata_kernel_ledger_rank_order_8a7075c3_kc444d18c", k_strata_kernel_ledger_rank_order_8a7075c3_kc444d18c__nm_init) }

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_l_0(mut cp_9: Tstrata_types_LedgerOrder, mut a0: Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Tstd_Ordering { k_strata_kernel_ledger_rank_order_8a7075c3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_l_1(mut cp_2: Tstrata_types_LedgerOrder, mut cp_3: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> Tstd_Ordering {
let mut r_4: Tstd_Ordering;
let mut r_8: Tstd_Ordering;
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_4 = k_strata_types_LedgerAmount_cmp_526942f9_u(a0.f_4, cp_3.f_4);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_4 = k_strata_types_LedgerAmount_cmp_526942f9_u(cp_3.f_4, a0.f_4);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_8 = k_strata_kernel_ledger_rank_order_8a7075c3_k964afb75();
}
__nm_Tstd_Ordering::C1 => {
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>;
let mut t_6: Tstd_Ordering;
let mut r_7: Tstd_Ordering;
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_6 = k_std_Option_cmp_cacbf1ff_u(t_5, cp_3.f_1, a0.f_1);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_7 = k_strata_kernel_ledger_rank_order_8a7075c3_k964afb75();
}
__nm_Tstd_Ordering::C1 => {
r_7 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(cp_3.f_0, a0.f_0);
}
__nm_Tstd_Ordering::C2 => {
r_7 = k_strata_kernel_ledger_rank_order_8a7075c3_kc444d18c();
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
__nm_Tstd_Ordering::C2 => {
r_8 = k_strata_kernel_ledger_rank_order_8a7075c3_kc444d18c();
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_u(mut a0: Tstrata_types_LedgerOrder, mut a1: Tstrata_types_LedgerAccount, mut a2: Tstrata_types_LedgerAccount) -> Tstd_Ordering {
let mut r_0: Tstd_Ordering;
let mut r_4: Tstd_Ordering;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = k_strata_types_LedgerAmount_cmp_526942f9_u(a2.f_4, a1.f_4);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = k_strata_types_LedgerAmount_cmp_526942f9_u(a1.f_4, a2.f_4);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_4 = k_strata_kernel_ledger_rank_order_8a7075c3_u_k6442f8fb();
}
__nm_Tstd_Ordering::C1 => {
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>;
let mut t_2: Tstd_Ordering;
let mut r_3: Tstd_Ordering;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_2 = k_std_Option_cmp_cacbf1ff_u(t_1, a1.f_1, a2.f_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = k_strata_kernel_ledger_rank_order_8a7075c3_u_k6442f8fb();
}
__nm_Tstd_Ordering::C1 => {
r_3 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(a1.f_0, a2.f_0);
}
__nm_Tstd_Ordering::C2 => {
r_3 = k_strata_kernel_ledger_rank_order_8a7075c3_u_k509dce9c();
}
_ => {
__nm_trap();
}
}
}
r_4 = r_3;
}
__nm_Tstd_Ordering::C2 => {
r_4 = k_strata_kernel_ledger_rank_order_8a7075c3_u_k509dce9c();
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_kernel_ledger_rank_order_8a7075c3_u_k509dce9c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_u_k509dce9c() -> Tstd_Ordering { __nm_konst(614015739638808560u64, "k_strata_kernel_ledger_rank_order_8a7075c3_u_k509dce9c", k_strata_kernel_ledger_rank_order_8a7075c3_u_k509dce9c__nm_init) }

fn k_strata_kernel_ledger_rank_order_8a7075c3_u_k6442f8fb__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_u_k6442f8fb() -> Tstd_Ordering { __nm_konst(9261133016860936608u64, "k_strata_kernel_ledger_rank_order_8a7075c3_u_k6442f8fb", k_strata_kernel_ledger_rank_order_8a7075c3_u_k6442f8fb__nm_init) }

pub fn k_strata_kernel_ledger_rank_row_d99bd86d(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_775b794a {
let mut r_2: Tstd_Option_775b794a;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_2 = k_strata_kernel_ledger_rank_row_d99bd86d_k23c4001e();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerOwner;
let mut t_1: Tstrata_types_LedgerAccountRank;
v_0 = __f0;
t_1 = Tstrata_types_LedgerAccountRank { f_0: v_0, f_1: a0.f_3, f_2: a0.f_4, f_3: a0.f_5 };
r_2 = Tstd_Option_775b794a { v: Arc::new(__nm_Tstd_Option_775b794a::C1(t_1)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_ledger_rank_row_d99bd86d_k23c4001e__nm_init() -> Tstd_Option_775b794a {
return Tstd_Option_775b794a { v: Arc::new(__nm_Tstd_Option_775b794a::C0) };
}

pub fn k_strata_kernel_ledger_rank_row_d99bd86d_k23c4001e() -> Tstd_Option_775b794a { __nm_konst(8141102646946942102u64, "k_strata_kernel_ledger_rank_row_d99bd86d_k23c4001e", k_strata_kernel_ledger_rank_row_d99bd86d_k23c4001e__nm_init) }

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Arc<String>, mut a2: Tstrata_types_LedgerOrder, mut a3: u32, mut a4: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_0: u32;
let mut t_1: u32;
let mut t_2: Tstrata_types_Result_3de91a2c;
let mut r_30: Tstrata_types_Result_2444e8aa;
t_0 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_1 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_2 = k_strata_kernel_ledger_page_d6bef7f7_u(a4, t_0, t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
let mut v_3: u32;
let mut t_4: Big;
let mut t_5: Big;
let mut x_6: Big;
let mut t_7: u32;
let mut t_8: Big;
let mut t_9: u8;
let mut r_28: Tstrata_types_Result_2444e8aa;
v_3 = __f0;
t_4 = __nm_bofu(((a3) as u128));
t_5 = __nm_bofu(((v_3) as u128));
x_6 = __nm_badd(t_4, t_5);
t_7 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_8 = __nm_bofu(((t_7) as u128));
t_9 = __nm_blt(t_8, x_6.clone());
if (t_9) != 0 {
let mut t_10: Tstrata_types_ErrorKind;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: u32;
let mut t_18: Big;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
t_10 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k12fd07e7();
t_11 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k90b46fef();
t_12 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k76a624c5();
t_13 = __nm_bdec(x_6);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k81512129();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_18 = __nm_bofu(((t_17) as u128));
t_19 = __nm_bdec(t_18);
t_20 = __nm_cat(t_16, &*{t_19});
t_21 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_10, t_11, t_20);
r_28 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(t_21)) };
} else {
let mut t_22: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_23: Tstrata_types_LedgerScope;
let mut t_24: u32;
let mut t_25: Tstrata_types_LedgerNeed;
let mut t_26: Tstrata_types_StateNeed;
let mut t_27: Arc<Vec<Tstrata_types_StateNeed>>;
t_22 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u_ke4a4927a();
t_23 = k_strata_kernel_ledger_scope_value_6b18bec3(a1);
t_24 = (v_3).wrapping_add(1u32);
t_25 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(a0, t_23, a2, a3, t_24)) };
t_26 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_25)) };
t_27 = { let mut __t = t_22; let __v = t_26; __nm_push("strata.kernel.ledger.ranked_needs", &mut __t, __v); __t };
r_28 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_27)) };
}
r_30 = r_28;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
let mut v_29: Tstrata_types_DomainError;
v_29 = __f0;
r_30 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k12fd07e7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k12fd07e7() -> Tstrata_types_ErrorKind { __nm_konst(18334669960429568151u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k12fd07e7", k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k12fd07e7__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k76a624c5__nm_init() -> Arc<String> {
return Arc::new(String::from("scan-bound-exceeded: the listing would examine "));
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k76a624c5() -> Arc<String> { __nm_konst(12435117917122534198u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k76a624c5", k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k76a624c5__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k81512129__nm_init() -> Arc<String> {
return Arc::new(String::from(" accounts, more than "));
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k81512129() -> Arc<String> { __nm_konst(6843396737844117047u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k81512129", k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k81512129__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k90b46fef__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:scan-bound-exceeded"));
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k90b46fef() -> Arc<String> { __nm_konst(15042985201974747218u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k90b46fef", k_strata_kernel_ledger_ranked_needs_6097b1c5_u_k90b46fef__nm_init) }

fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_ke4a4927a__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u_ke4a4927a() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(9368623388368283778u64, "k_strata_kernel_ledger_ranked_needs_6097b1c5_u_ke4a4927a", k_strata_kernel_ledger_ranked_needs_6097b1c5_u_ke4a4927a__nm_init) }

pub fn k_strata_kernel_ledger_read_balance_ba483680_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: u8, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut t_0: Tstrata_types_Result_11ae3666;
let mut r_39: Tstrata_types_Result_18778fd6;
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a5.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_1: Tstrata_types_TenantState;
let mut t_2: Tstd_Option_fa0a2375;
let mut t_3: Tstrata_types_Result_691c0f6f;
let mut r_37: Tstrata_types_Result_18778fd6;
v_1 = __f0;
t_2 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_3 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), a5.f_1.clone(), t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
let mut v_4: Tstrata_kernel_ledger_Reach;
let mut t_5: u8;
let mut t_6: u8;
let mut r_35: Tstrata_types_Result_18778fd6;
v_4 = __f0;
t_5 = k_strata_kernel_ledger_unit_declared_32f837ff_u(v_1.f_5.clone(), a2.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
let mut t_7: Tstrata_types_DomainError;
t_7 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a2);
r_35 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_7)) };
} else {
let mut t_8: Tstrata_kernel_ledger_Reach;
let mut t_9: u8;
let mut t_10: Tstd_Option_fa0a2375;
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut r_34: Tstrata_types_Result_18778fd6;
t_8 = k_strata_kernel_ledger_read_balance_ba483680_u_kcd338b01();
t_9 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_4, t_8);
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_11 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(v_1.clone(), a5.f_1, a5.f_3, t_10, a2.clone(), a3.clone());
t_12 = ((t_11) ^ (1u8));
t_13 = ((t_9) & (t_12));
if (t_13) != 0 {
let mut t_14: Tstrata_types_DomainError;
t_14 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_34 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_14)) };
} else {
let mut x_15: Tstrata_types_LedgerAccountId;
let mut t_16: Tstrata_types_LedgerNeed;
let mut t_17: Tstrata_types_Result_bf6b37d9;
let mut r_33: Tstrata_types_Result_18778fd6;
x_15 = k_strata_kernel_ledger_account_id_baae09fe_u(v_1.f_0.clone(), a1, a2.clone(), a3.clone());
t_16 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_15.clone())) };
t_17 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_19: Tstd_Option_ddb9eb7d;
let mut r_31: Tstrata_types_Result_18778fd6;
t_19 = k_strata_kernel_ledger_header_1054e0dd_u(v_1, x_15.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
let mut r_28: Tstrata_types_Result_18778fd6;
if (a4) != 0 {
let mut t_20: Tstrata_types_LedgerAmount;
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut t_23: u8;
let mut r_25: Tstd_Option_19a690c6;
let mut t_26: Tstrata_types_LedgerBalance;
t_20 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
t_21 = k_strata_kernel_ledger_read_balance_ba483680_u_kf59a14c8();
t_22 = __nm_seq(&*{a3.clone()}, &*{t_21});
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
let mut t_24: Tstrata_types_LedgerScope;
t_24 = k_strata_kernel_ledger_scope_value_6b18bec3(a3);
r_25 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_24)) };
} else {
r_25 = k_strata_kernel_ledger_read_balance_ba483680_u_k396d5846();
}
t_26 = Tstrata_types_LedgerBalance { f_0: x_15, f_1: a2, f_2: t_20, f_3: 0u64, f_4: r_25 };
r_28 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_26)) };
} else {
let mut t_27: Tstrata_types_DomainError;
t_27 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_28 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_27)) };
}
r_31 = r_28;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_29: Tstrata_types_LedgerAccount;
let mut t_30: Tstrata_types_LedgerBalance;
v_29 = __f0;
t_30 = k_strata_kernel_ledger_balance_of_39f03729(v_29);
r_31 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_30)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_31;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_32: Tstrata_types_DomainError;
v_32 = __f0;
r_33 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_32)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
}
r_35 = r_34;
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
let mut v_36: Tstrata_types_DomainError;
v_36 = __f0;
r_37 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_38: Tstrata_types_DomainError;
v_38 = __f0;
r_39 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

fn k_strata_kernel_ledger_read_balance_ba483680_u_k396d5846__nm_init() -> Tstd_Option_19a690c6 {
return Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_u_k396d5846() -> Tstd_Option_19a690c6 { __nm_konst(7243834724011425609u64, "k_strata_kernel_ledger_read_balance_ba483680_u_k396d5846", k_strata_kernel_ledger_read_balance_ba483680_u_k396d5846__nm_init) }

fn k_strata_kernel_ledger_read_balance_ba483680_u_kcd338b01__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_u_kcd338b01() -> Tstrata_kernel_ledger_Reach { __nm_konst(9803262499683247815u64, "k_strata_kernel_ledger_read_balance_ba483680_u_kcd338b01", k_strata_kernel_ledger_read_balance_ba483680_u_kcd338b01__nm_init) }

fn k_strata_kernel_ledger_read_balance_ba483680_u_kf59a14c8__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_u_kf59a14c8() -> Arc<String> { __nm_konst(7042150763853378380u64, "k_strata_kernel_ledger_read_balance_ba483680_u_kf59a14c8", k_strata_kernel_ledger_read_balance_ba483680_u_kf59a14c8__nm_init) }

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd {
let mut t_0: Tstrata_types_Result_11ae3666;
let mut r_42: Tstrata_types_Result_e5b655bd;
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_1: Tstrata_types_TenantState;
let mut t_2: Tstd_Option_fa0a2375;
let mut t_3: Tstrata_types_Result_691c0f6f;
let mut r_40: Tstrata_types_Result_e5b655bd;
v_1 = __f0;
t_2 = k_strata_kernel_ledger_read_definitions_5894fe42_u_kbc583fcf();
t_3 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), a1.f_1.clone(), t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
let mut t_5: Arc<String>;
let mut t_6: u8;
let mut r_38: Tstrata_types_Result_e5b655bd;
t_5 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_6 = k_strata_kernel_ledger_holds_d112e576_u(v_1.clone(), a1.f_1, t_5);
if (t_6) != 0 {
let mut t_7: Tstrata_types_LedgerNeed;
let mut t_8: Tstrata_types_Result_bf6b37d9;
let mut r_22: Tstrata_types_Result_e5b655bd;
t_7 = k_strata_kernel_ledger_read_definitions_5894fe42_u_k077bb21f();
t_8 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_7);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut x_10: Tstrata_types_LedgerDeclarations;
let mut x_11: Arc<Vec<Tstrata_types_LedgerUnit>>;
let mut x_12: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_13: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>;
let mut r_17: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_18: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut x_19: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_20: Tstrata_types_LedgerDefinitions;
x_10 = k_strata_kernel_ledger_declarations_91c22ab5(v_1.f_5);
x_11 = k_std_map_keys_6ebba5e6(x_10.f_0);
x_12 = k_std_map_keys_24c7161e(x_10.f_1);
t_13 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
{ let __nm_s = v_1.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_17 = k_strata_kernel_ledger_read_definitions_5894fe42_u_k1e2ea27c();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
let mut v_14: Tstrata_types_LedgerState;
let mut r_16: Arc<Vec<Tstrata_types_LedgerLimit>>;
v_14 = __f0;
{ let __nm_s = v_14.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_16 = k_strata_kernel_ledger_read_definitions_5894fe42_u_k1e2ea27c();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_LedgerLimit>>;
v_15 = __f0;
r_16 = v_15;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
t_18 = k_std_array_concat_006338b0_u(x_10.f_2, r_17);
x_19 = k_std_array_sort_3cd471a2_u(t_13, t_18);
t_20 = Tstrata_types_LedgerDefinitions { f_0: x_11, f_1: x_12, f_2: x_19 };
r_22 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C0(t_20)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_21: Tstrata_types_DomainError;
v_21 = __f0;
r_22 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_22;
} else {
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<Vec<Tstrata_types_Check>>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Tstrata_types_Check;
let mut t_35: Arc<Vec<Tstrata_types_Check>>;
let mut t_36: Tstd_Option_d7d56b19;
let mut t_37: Tstrata_types_DomainError;
t_23 = k_strata_kernel_ledger_read_definitions_5894fe42_u_kf4c31449();
t_24 = k_strata_kernel_ledger_read_definitions_5894fe42_u_k2d8b7a2d();
t_25 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = k_strata_kernel_ledger_read_definitions_5894fe42_u_k06724127();
t_28 = k_strata_kernel_ledger_read_definitions_5894fe42_u_k6f5eaaf8();
t_29 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_ledger_read_definitions_5894fe42_u_kb8d2f820();
t_32 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_30, t_33);
t_35 = { let mut __t = t_27; let __v = t_34; __nm_push("strata.kernel.ledger.read_definitions", &mut __t, __v); __t };
t_36 = k_strata_kernel_ledger_read_definitions_5894fe42_u_k5767553e();
t_37 = Tstrata_types_DomainError { f_0: t_23, f_1: t_26, f_2: t_35, f_3: t_36 };
r_38 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(t_37)) };
}
r_40 = r_38;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
let mut v_39: Tstrata_types_DomainError;
v_39 = __f0;
r_40 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_39)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_41: Tstrata_types_DomainError;
v_41 = __f0;
r_42 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k06724127__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k06724127() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(15668625442894940211u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_k06724127", k_strata_kernel_ledger_read_definitions_5894fe42_u_k06724127__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k077bb21f__nm_init() -> Tstrata_types_LedgerNeed {
return Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k077bb21f() -> Tstrata_types_LedgerNeed { __nm_konst(11405169238924388985u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_k077bb21f", k_strata_kernel_ledger_read_definitions_5894fe42_u_k077bb21f__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k1e2ea27c__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k1e2ea27c() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(7329322610801947595u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_k1e2ea27c", k_strata_kernel_ledger_read_definitions_5894fe42_u_k1e2ea27c__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k2d8b7a2d__nm_init() -> Arc<String> {
return Arc::new(String::from("a read of the definitions needs "));
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k2d8b7a2d() -> Arc<String> { __nm_konst(15338649508871069906u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_k2d8b7a2d", k_strata_kernel_ledger_read_definitions_5894fe42_u_k2d8b7a2d__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k5767553e__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k5767553e() -> Tstd_Option_d7d56b19 { __nm_konst(989245101381288199u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_k5767553e", k_strata_kernel_ledger_read_definitions_5894fe42_u_k5767553e__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k6f5eaaf8__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_k6f5eaaf8() -> Arc<String> { __nm_konst(1012091069528938151u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_k6f5eaaf8", k_strata_kernel_ledger_read_definitions_5894fe42_u_k6f5eaaf8__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_kb8d2f820__nm_init() -> Arc<String> {
return Arc::new(String::from("does not hold "));
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_kb8d2f820() -> Arc<String> { __nm_konst(13603288140771123946u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_kb8d2f820", k_strata_kernel_ledger_read_definitions_5894fe42_u_kb8d2f820__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_kbc583fcf__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_kbc583fcf() -> Tstd_Option_fa0a2375 { __nm_konst(5424468167830817522u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_kbc583fcf", k_strata_kernel_ledger_read_definitions_5894fe42_u_kbc583fcf__nm_init) }

fn k_strata_kernel_ledger_read_definitions_5894fe42_u_kf4c31449__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u_kf4c31449() -> Tstrata_types_ErrorKind { __nm_konst(15166628318996344265u64, "k_strata_kernel_ledger_read_definitions_5894fe42_u_kf4c31449", k_strata_kernel_ledger_read_definitions_5894fe42_u_kf4c31449__nm_init) }

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd, mut a6: u8, mut a7: Tstrata_types_Context) -> Tstrata_types_Result_306a0492 {
let mut t_0: Tstrata_types_Result_11ae3666;
let mut r_92: Tstrata_types_Result_306a0492;
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a7.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_1: Tstrata_types_TenantState;
let mut t_2: Tstd_Option_fa0a2375;
let mut t_3: Tstrata_types_Result_691c0f6f;
let mut r_90: Tstrata_types_Result_306a0492;
v_1 = __f0;
t_2 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_3 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), a7.f_1.clone(), t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
let mut v_4: Tstrata_kernel_ledger_Reach;
let mut t_5: u8;
let mut t_6: u8;
let mut r_88: Tstrata_types_Result_306a0492;
v_4 = __f0;
t_5 = k_strata_kernel_ledger_unit_declared_32f837ff_u(v_1.f_5.clone(), a2.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
let mut t_7: Tstrata_types_DomainError;
t_7 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a2);
r_88 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_7)) };
} else {
let mut t_8: u32;
let mut t_9: u32;
let mut t_10: Tstrata_types_Result_3de91a2c;
let mut r_87: Tstrata_types_Result_306a0492;
t_8 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_9 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_10 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_8, t_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
let mut v_11: u32;
let mut x_12: Tstrata_types_LedgerAccountId;
let mut x_13: u32;
let mut t_14: Tstrata_types_LedgerNeed;
let mut t_15: Tstrata_types_Result_bf6b37d9;
let mut r_85: Tstrata_types_Result_306a0492;
v_11 = __f0;
x_12 = k_strata_kernel_ledger_account_id_baae09fe_u(v_1.f_0.clone(), a1.clone(), a2.clone(), a3.clone());
x_13 = (v_11).wrapping_add(1u32);
t_14 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_12.clone())) };
t_15 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_14);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_17: Tstd_Option_ddb9eb7d;
let mut r_83: Tstrata_types_Result_306a0492;
t_17 = k_strata_kernel_ledger_header_1054e0dd_u(v_1.clone(), x_12.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
let mut r_19: Tstrata_types_Result_306a0492;
if (a6) != 0 {
r_19 = k_strata_kernel_ledger_read_entries_5ca58da7_u_kc9f49b71();
} else {
let mut t_18: Tstrata_types_DomainError;
t_18 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_19 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_18)) };
}
r_83 = r_19;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut t_21: Tstrata_types_LedgerNeed;
let mut t_22: Tstrata_types_Result_bf6b37d9;
let mut r_82: Tstrata_types_Result_306a0492;
t_21 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_12.clone(), a4.clone(), x_13)) };
t_22 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_21);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_28: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
let mut t_29: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut x_30: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut x_38: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: u8;
let mut r_45: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut x_46: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: u8;
let mut r_55: Tstd_Option_dc91a3d8;
let mut x_56: Tstd_Option_dc91a3d8;
let mut t_57: Tstrata_kernel_ledger_Reach;
let mut t_58: u8;
let mut r_67: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut x_68: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_69: Tstrata_kernel_ledger_Reach;
let mut t_70: u8;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: u8;
let mut r_75: u8;
let mut t_76: u8;
let mut t_77: u8;
let mut r_80: Tstrata_types_Result_306a0492;
t_28 = { let __c0 = a4.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_u_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_29 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_1.clone(), x_12);
x_30 = k_std_array_filter_b5f35768_u(t_28, t_29);
t_31 = Big::S(0i64);
t_32 = __nm_bofu((((x_30.len() as u64)) as u128));
t_33 = __nm_bofu(((v_11) as u128));
t_34 = Big::S(1i64);
t_35 = __nm_badd(t_33, t_34);
t_36 = k_std_int_min_dc475d91_u(t_32, t_35);
t_37 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(t_37.clone(), t_31.clone())) | (__nm_blt(__nm_bsub(t_37.clone(), t_31.clone()), t_36.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_38 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_30, ((__nm_btos(t_31)) as u64), ((__nm_btos(t_36)) as u64));
t_39 = __nm_bofu(((v_11) as u128));
t_40 = __nm_bofu((((x_38.len() as u64)) as u128));
t_41 = __nm_blt(t_39, t_40);
if (t_41) != 0 {
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Big;
t_42 = Big::S(0i64);
t_43 = __nm_bofu(((v_11) as u128));
t_44 = __nm_bofu((((x_38.len() as u64)) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_42.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_42.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_45 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_38.clone(), ((__nm_btos(t_42)) as u64), ((__nm_btos(t_43)) as u64));
} else {
r_45 = x_38.clone();
}
x_46 = r_45;
t_47 = __nm_bofu(((v_11) as u128));
t_48 = __nm_bofu((((x_38.len() as u64)) as u128));
t_49 = __nm_blt(t_47, t_48);
if (t_49) != 0 {
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_types_LedgerEntry;
t_50 = __nm_bofu(((v_11) as u128));
t_51 = Big::S(-1i64);
t_52 = __nm_badd(t_50, t_51);
t_53 = __nm_bofu((((x_38.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_54 = {x_38}[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
r_55 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_54.f_1)) };
} else {
r_55 = k_strata_kernel_ledger_read_entries_5ca58da7_u_k1f399681();
}
x_56 = r_55;
t_57 = k_strata_kernel_ledger_read_entries_5ca58da7_u_kc13c1473();
t_58 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_4.clone(), t_57);
if (t_58) != 0 {
let mut t_66: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>;
t_66 = { let __c0 = v_1; let __c1 = a7.f_1; let __c2 = a7.f_3; let __c3 = a1; let __c4 = a2; let __c5 = a3; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_u_l_59(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
r_67 = k_std_array_filter_b5f35768_u(t_66, x_46);
} else {
r_67 = x_46;
}
x_68 = r_67;
t_69 = k_strata_kernel_ledger_read_entries_5ca58da7_u_kc13c1473();
t_70 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_4, t_69);
t_71 = __nm_bofu((((x_68.len() as u64)) as u128));
t_72 = Big::S(0i64);
t_73 = k_std_eq_int_724c01e3_u(t_71, t_72);
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_75 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
r_75 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_76 = ((t_73) & (r_75));
t_77 = ((t_70) & (t_76));
if (t_77) != 0 {
let mut t_78: Tstrata_types_DomainError;
t_78 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_80 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_78)) };
} else {
let mut t_79: Tstd_Tuple2_12ff1483;
t_79 = Tstd_Tuple2_12ff1483 { f_0: x_68, f_1: x_56 };
r_80 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_79)) };
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_81: Tstrata_types_DomainError;
v_81 = __f0;
r_82 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_84: Tstrata_types_DomainError;
v_84 = __f0;
r_85 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
let mut v_86: Tstrata_types_DomainError;
v_86 = __f0;
r_87 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_86)) };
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
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
let mut v_89: Tstrata_types_DomainError;
v_89 = __f0;
r_90 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_91: Tstrata_types_DomainError;
v_91 = __f0;
r_92 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

fn k_strata_kernel_ledger_read_entries_5ca58da7_u_k1f399681__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_k1f399681() -> Tstd_Option_dc91a3d8 { __nm_konst(18344111393700745524u64, "k_strata_kernel_ledger_read_entries_5ca58da7_u_k1f399681", k_strata_kernel_ledger_read_entries_5ca58da7_u_k1f399681__nm_init) }

fn k_strata_kernel_ledger_read_entries_5ca58da7_u_kc13c1473__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_kc13c1473() -> Tstrata_kernel_ledger_Reach { __nm_konst(12312053231279026374u64, "k_strata_kernel_ledger_read_entries_5ca58da7_u_kc13c1473", k_strata_kernel_ledger_read_entries_5ca58da7_u_kc13c1473__nm_init) }

fn k_strata_kernel_ledger_read_entries_5ca58da7_u_kc9f49b71__nm_init() -> Tstrata_types_Result_306a0492 {
let mut t_0: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_1: Tstd_Option_dc91a3d8;
let mut t_2: Tstd_Tuple2_12ff1483;
t_0 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_1 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_2 = Tstd_Tuple2_12ff1483 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_2)) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_kc9f49b71() -> Tstrata_types_Result_306a0492 { __nm_konst(6927714513017776542u64, "k_strata_kernel_ledger_read_entries_5ca58da7_u_kc9f49b71", k_strata_kernel_ledger_read_entries_5ca58da7_u_kc9f49b71__nm_init) }

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_l_24(mut cp_25: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut r_27: u8;
{ let __nm_s = cp_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_27 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_26: u64;
v_26 = __f0;
r_27 = (((v_26) < (a0.f_1)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_l_59(mut cp_60: Tstrata_types_TenantState, mut cp_61: Tstrata_types_Principal, mut cp_62: Tstrata_types_Timestamp, mut cp_63: Tstrata_types_LedgerOwner, mut cp_64: Tstrata_types_LedgerUnit, mut cp_65: Arc<String>, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(cp_60, cp_61, cp_62, cp_63, cp_64, cp_65, a0);
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<String>, mut a3: Tstrata_types_LedgerOrder, mut a4: u32, mut a5: Tstd_Option_e029f5cd, mut a6: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_0: Tstrata_types_Result_11ae3666;
let mut r_74: Tstrata_types_Result_d6a6af9b;
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a6.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_1: Tstrata_types_TenantState;
let mut t_2: Tstd_Option_fa0a2375;
let mut t_3: Tstrata_types_Result_691c0f6f;
let mut r_72: Tstrata_types_Result_d6a6af9b;
v_1 = __f0;
t_2 = k_strata_kernel_ledger_read_ranked_ee486932_u_ka3daf261();
t_3 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), a6.f_1.clone(), t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
let mut v_4: Tstrata_kernel_ledger_Reach;
let mut t_5: u8;
let mut t_6: u8;
let mut r_70: Tstrata_types_Result_d6a6af9b;
v_4 = __f0;
t_5 = k_strata_kernel_ledger_unit_declared_32f837ff_u(v_1.f_5.clone(), a1.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
let mut t_7: Tstrata_types_DomainError;
t_7 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a1);
r_70 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_7)) };
} else {
let mut t_8: Tstrata_types_Result_2444e8aa;
let mut r_69: Tstrata_types_Result_d6a6af9b;
t_8 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u(a1.clone(), a2.clone(), a3.clone(), a4, a5.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2444e8aa::C0(__f0) => {
let mut t_10: u32;
let mut t_11: u32;
let mut t_12: Tstrata_types_Result_3de91a2c;
let mut r_67: Tstrata_types_Result_d6a6af9b;
t_10 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_11 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_12 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_10, t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
let mut v_13: u32;
let mut t_14: Tstrata_kernel_ledger_Reach;
let mut t_15: u8;
let mut r_65: Tstrata_types_Result_d6a6af9b;
v_13 = __f0;
t_14 = k_strata_kernel_ledger_read_ranked_ee486932_u_k26ea2388();
t_15 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_4, t_14);
if (t_15) != 0 {
r_65 = k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(a0, v_1, a1, a2, a3, a4, v_13, a6);
} else {
let mut t_16: Tstrata_types_LedgerScope;
let mut t_17: u32;
let mut t_18: Tstrata_types_LedgerNeed;
let mut t_19: Tstrata_types_Result_bf6b37d9;
let mut r_64: Tstrata_types_Result_d6a6af9b;
t_16 = k_strata_kernel_ledger_scope_value_6b18bec3(a2.clone());
t_17 = (v_13).wrapping_add(1u32);
t_18 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(a1.clone(), t_16, a3.clone(), a4, t_17)) };
t_19 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_18);
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_27: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>;
let mut t_28: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut x_29: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>;
let mut x_31: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut x_32: Big;
let mut t_33: Big;
let mut x_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Big;
let mut x_41: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut x_42: Big;
let mut t_43: Big;
let mut t_44: u8;
let mut r_46: Tstd_Option_e029f5cd;
let mut x_47: Tstd_Option_e029f5cd;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: Big;
let mut x_52: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_53: Arc<Vec<Tstrata_types_LedgerAccountRank>>;
let mut t_54: Arc<Vec<Tstrata_types_LedgerAccountRank>>;
let mut t_56: u64;
let mut t_57: u64;
let mut t_62: Tstd_Tuple2_7b8fa3eb;
t_27 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_ee486932_u_l_21(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_28 = k_strata_kernel_ledger_accounts_of_61d914fc(v_1);
x_29 = k_std_array_filter_aa6cae92_u(t_27, t_28);
t_30 = k_strata_kernel_ledger_rank_order_8a7075c3(a3);
x_31 = k_std_array_sort_9d006eff_u(t_30, x_29);
x_32 = __nm_bofu((((x_31.len() as u64)) as u128));
t_33 = __nm_bofu(((a4) as u128));
x_34 = k_std_int_min_dc475d91_u(t_33, x_32.clone());
t_35 = __nm_bsub(x_32, x_34.clone());
t_36 = __nm_bofu(((v_13) as u128));
t_37 = Big::S(1i64);
t_38 = __nm_badd(t_36, t_37);
t_39 = k_std_int_min_dc475d91_u(t_35, t_38);
t_40 = __nm_bofu((((x_31.len() as u64)) as u128));
if (((__nm_blt(x_34.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), x_34.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), x_34.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_41 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_31, ((__nm_btos(x_34)) as u64), ((__nm_btos(t_39)) as u64));
x_42 = __nm_bofu((((x_41.len() as u64)) as u128));
t_43 = __nm_bofu(((v_13) as u128));
t_44 = __nm_blt(t_43, x_42.clone());
if (t_44) != 0 {
let mut t_45: u32;
t_45 = (a4).wrapping_add(v_13);
r_46 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_45)) };
} else {
r_46 = k_strata_kernel_ledger_read_ranked_ee486932_u_k2403532d();
}
x_47 = r_46;
t_48 = Big::S(0i64);
t_49 = __nm_bofu(((v_13) as u128));
t_50 = k_std_int_min_dc475d91_u(x_42, t_49);
t_51 = __nm_bofu((((x_41.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_48.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_48.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_52 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_41, ((__nm_btos(t_48)) as u64), ((__nm_btos(t_50)) as u64));
t_53 = k_strata_kernel_ledger_read_ranked_ee486932_u_ke2f451db();
t_54 = t_53;
t_56 = 0u64;
t_57 = (x_52.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.ledger.read_ranked");
let mut t_55: Tstrata_types_LedgerAccount;
let mut t_59: Tstd_Option_775b794a;
let mut r_61: Arc<Vec<Tstrata_types_LedgerAccountRank>>;
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = x_52[__nm_ix(t_56)].clone();
t_59 = k_strata_kernel_ledger_rank_row_d99bd86d(t_55);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_775b794a::C0 => {
r_61 = t_54;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
let mut v_60: Tstrata_types_LedgerAccountRank;
v_60 = __f0;
r_61 = { let mut __t = t_54; let __v = v_60; __nm_push("strata.kernel.ledger.read_ranked", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_54 = r_61;
t_56 = (t_56).wrapping_add(1u64);
}
t_62 = Tstd_Tuple2_7b8fa3eb { f_0: t_54, f_1: x_47 };
r_64 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_62)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_63: Tstrata_types_DomainError;
v_63 = __f0;
r_64 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
let mut v_66: Tstrata_types_DomainError;
v_66 = __f0;
r_67 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_2444e8aa::C1(__f0) => {
let mut v_68: Tstrata_types_DomainError;
v_68 = __f0;
r_69 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_68)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
let mut v_71: Tstrata_types_DomainError;
v_71 = __f0;
r_72 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_72;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_73: Tstrata_types_DomainError;
v_73 = __f0;
r_74 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
return r_74;
}

fn k_strata_kernel_ledger_read_ranked_ee486932_u_k2403532d__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u_k2403532d() -> Tstd_Option_e029f5cd { __nm_konst(5840895860676198342u64, "k_strata_kernel_ledger_read_ranked_ee486932_u_k2403532d", k_strata_kernel_ledger_read_ranked_ee486932_u_k2403532d__nm_init) }

fn k_strata_kernel_ledger_read_ranked_ee486932_u_k26ea2388__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u_k26ea2388() -> Tstrata_kernel_ledger_Reach { __nm_konst(4355055532859999498u64, "k_strata_kernel_ledger_read_ranked_ee486932_u_k26ea2388", k_strata_kernel_ledger_read_ranked_ee486932_u_k26ea2388__nm_init) }

fn k_strata_kernel_ledger_read_ranked_ee486932_u_ka3daf261__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u_ka3daf261() -> Tstd_Option_fa0a2375 { __nm_konst(16680156544358750124u64, "k_strata_kernel_ledger_read_ranked_ee486932_u_ka3daf261", k_strata_kernel_ledger_read_ranked_ee486932_u_ka3daf261__nm_init) }

fn k_strata_kernel_ledger_read_ranked_ee486932_u_ke2f451db__nm_init() -> Arc<Vec<Tstrata_types_LedgerAccountRank>> {
return Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u_ke2f451db() -> Arc<Vec<Tstrata_types_LedgerAccountRank>> { __nm_konst(1067750346443607278u64, "k_strata_kernel_ledger_read_ranked_ee486932_u_ke2f451db", k_strata_kernel_ledger_read_ranked_ee486932_u_ke2f451db__nm_init) }

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u_l_21(mut cp_22: Tstrata_types_LedgerUnit, mut cp_25: Arc<String>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_23: u8;
let mut t_24: Arc<String>;
let mut t_26: u8;
t_23 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_2, cp_22);
t_24 = a0.f_3.f_0;
t_26 = __nm_seq(&*{t_24}, &*{cp_25});
return ((t_23) & (t_26));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u(mut a0: u64, mut a1: u64, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_Principal, mut a4: u32, mut a5: u32, mut a6: Tstrata_types_LedgerOrder, mut a7: Arc<String>, mut a8: Tstrata_types_LedgerUnit, mut a9: Tstrata_types_TenantState, mut a10: Tstrata_types_State, mut a11: u64) -> Tstrata_types_Result_d6a6af9b {
'l_tail: loop {
__nm_tick("strata.kernel.ledger.read_ranked_filtered/loop0");
let mut t_0: Tstrata_types_LedgerScope;
let mut t_1: u32;
let mut t_2: Tstrata_types_LedgerNeed;
let mut t_3: Tstrata_types_Result_bf6b37d9;
let mut r_78: Tstrata_types_Result_d6a6af9b;
t_0 = k_strata_kernel_ledger_scope_value_6b18bec3(a7.clone());
t_1 = ((a11) as u32);
t_2 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(a8.clone(), t_0, a6.clone(), 0u32, t_1)) };
t_3 = k_strata_kernel_ledger_require_9c7d9cc1_u(a10.clone(), t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_11: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>;
let mut t_12: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut x_13: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>;
let mut x_15: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_16: Big;
let mut t_17: u64;
let mut x_18: u8;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut x_24: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>;
let mut x_31: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_32: Big;
let mut x_33: u64;
let mut t_34: u8;
let mut t_35: u8;
let mut r_76: Tstrata_types_Result_d6a6af9b;
t_11 = { let __c0 = a8.clone(); let __c1 = a7.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_12 = k_strata_kernel_ledger_accounts_of_61d914fc(a9.clone());
x_13 = k_std_array_filter_aa6cae92_u(t_11, t_12);
t_14 = k_strata_kernel_ledger_rank_order_8a7075c3(a6.clone());
x_15 = k_std_array_sort_9d006eff_u(t_14, x_13);
t_16 = __nm_bofu((((x_15.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_16.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered/loop0", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_17 = ((__nm_btos(t_16)) as u64);
x_18 = (((t_17) < (a11)) as u8);
t_19 = Big::S(0i64);
t_20 = __nm_bofu((((x_15.len() as u64)) as u128));
t_21 = __nm_bofu(((a11) as u128));
t_22 = k_std_int_min_dc475d91_u(t_20, t_21);
t_23 = __nm_bofu((((x_15.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_23.clone(), t_19.clone()), t_22.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_24 = __nm_arr_slice("strata.kernel.ledger.read_ranked_filtered/loop0", x_15, ((__nm_btos(t_19)) as u64), ((__nm_btos(t_22)) as u64));
t_30 = { let __c0 = a9.clone(); let __c1 = a3.clone(); let __c2 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_l_25(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
x_31 = k_std_array_filter_aa6cae92_u(t_30, x_24);
t_32 = __nm_bofu((((x_31.len() as u64)) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_32.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered/loop0", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_33 = ((__nm_btos(t_32)) as u64);
t_34 = (((x_33) >= (a0)) as u8);
t_35 = ((t_34) | (x_18));
if (t_35) != 0 {
let mut t_36: u64;
let mut t_37: u64;
let mut t_38: u64;
let mut t_39: u8;
let mut r_41: Tstd_Option_e029f5cd;
let mut x_42: Tstd_Option_e029f5cd;
let mut t_43: Big;
let mut t_44: Big;
let mut x_45: Big;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Big;
let mut x_51: Arc<Vec<Tstrata_types_LedgerAccount>>;
let mut t_52: Arc<Vec<Tstrata_types_LedgerAccountRank>>;
let mut t_53: Arc<Vec<Tstrata_types_LedgerAccountRank>>;
let mut t_55: u64;
let mut t_56: u64;
let mut t_61: Tstd_Tuple2_7b8fa3eb;
t_36 = ((a5) as u64);
t_37 = ((a4) as u64);
t_38 = (t_36).wrapping_add(t_37);
t_39 = (((x_33) > (t_38)) as u8);
if (t_39) != 0 {
let mut t_40: u32;
t_40 = (a5).wrapping_add(a4);
r_41 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_40)) };
} else {
r_41 = k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k798c0f1e();
}
x_42 = r_41;
t_43 = __nm_bofu(((a5) as u128));
t_44 = __nm_bofu((((x_31.len() as u64)) as u128));
x_45 = k_std_int_min_dc475d91_u(t_43, t_44);
t_46 = __nm_bofu((((x_31.len() as u64)) as u128));
t_47 = __nm_bsub(t_46, x_45.clone());
t_48 = __nm_bofu(((a4) as u128));
t_49 = k_std_int_min_dc475d91_u(t_47, t_48);
t_50 = __nm_bofu((((x_31.len() as u64)) as u128));
if (((__nm_blt(x_45.clone(), Big::S(0i64))) | (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), x_45.clone())) | (__nm_blt(__nm_bsub(t_50.clone(), x_45.clone()), t_49.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_51 = __nm_arr_slice("strata.kernel.ledger.read_ranked_filtered/loop0", x_31, ((__nm_btos(x_45)) as u64), ((__nm_btos(t_49)) as u64));
t_52 = k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k4ca44036();
t_53 = t_52;
t_55 = 0u64;
t_56 = (x_51.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.ledger.read_ranked_filtered/loop0");
let mut t_54: Tstrata_types_LedgerAccount;
let mut t_58: Tstd_Option_775b794a;
let mut r_60: Arc<Vec<Tstrata_types_LedgerAccountRank>>;
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = x_51[__nm_ix(t_55)].clone();
t_58 = k_strata_kernel_ledger_rank_row_d99bd86d(t_54);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_775b794a::C0 => {
r_60 = t_53;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
let mut v_59: Tstrata_types_LedgerAccountRank;
v_59 = __f0;
r_60 = { let mut __t = t_53; let __v = v_59; __nm_push("strata.kernel.ledger.read_ranked_filtered/loop0", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_53 = r_60;
t_55 = (t_55).wrapping_add(1u64);
}
t_61 = Tstd_Tuple2_7b8fa3eb { f_0: t_53, f_1: x_42 };
r_76 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_61)) };
} else {
let mut t_62: u8;
let mut r_75: Tstrata_types_Result_d6a6af9b;
t_62 = (((a11) >= (a1)) as u8);
if (t_62) != 0 {
let mut t_63: Tstrata_types_ErrorKind;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Big;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Tstrata_types_DomainError;
t_63 = k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k0476eed2();
t_64 = k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k6c4d60dc();
t_65 = k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_kf26b46be();
t_66 = __nm_bofu(((a1) as u128));
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(t_65, &*{t_67});
t_69 = k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k28d3dd99();
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_63, t_64, t_70);
r_75 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_71)) };
} else {
let mut x_72: u64;
let mut t_73: u8;
let mut r_74: u64;
let mut tcp_a0: u64;
let mut tcp_a1: u64;
let mut tcp_a2: Tstrata_types_Timestamp;
let mut tcp_a3: Tstrata_types_Principal;
let mut tcp_a4: u32;
let mut tcp_a5: u32;
let mut tcp_a6: Tstrata_types_LedgerOrder;
let mut tcp_a7: Arc<String>;
let mut tcp_a8: Tstrata_types_LedgerUnit;
let mut tcp_a9: Tstrata_types_TenantState;
let mut tcp_a10: Tstrata_types_State;
let mut tcp_a11: u64;
x_72 = (a11).wrapping_mul(2u64);
t_73 = (((x_72) < (a1)) as u8);
if (t_73) != 0 {
r_74 = x_72;
} else {
r_74 = a1;
}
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
tcp_a11 = r_74;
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
continue 'l_tail;
}
r_76 = r_75;
}
r_78 = r_76;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_77: Tstrata_types_DomainError;
v_77 = __f0;
r_78 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
return r_78;
}
}

fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k0476eed2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k0476eed2() -> Tstrata_types_ErrorKind { __nm_konst(16334461272585924504u64, "k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k0476eed2", k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k0476eed2__nm_init) }

fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k28d3dd99__nm_init() -> Arc<String> {
return Arc::new(String::from(" accounts and has not found a page the reader may read"));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k28d3dd99() -> Arc<String> { __nm_konst(14041636500122730237u64, "k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k28d3dd99", k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k28d3dd99__nm_init) }

fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k4ca44036__nm_init() -> Arc<Vec<Tstrata_types_LedgerAccountRank>> {
return Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k4ca44036() -> Arc<Vec<Tstrata_types_LedgerAccountRank>> { __nm_konst(1720139556330291359u64, "k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k4ca44036", k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k4ca44036__nm_init) }

fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k6c4d60dc__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:scan-bound-exceeded"));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k6c4d60dc() -> Arc<String> { __nm_konst(1270747664437855599u64, "k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k6c4d60dc", k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k6c4d60dc__nm_init) }

fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k798c0f1e__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k798c0f1e() -> Tstd_Option_e029f5cd { __nm_konst(7499725940726507224u64, "k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k798c0f1e", k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_k798c0f1e__nm_init) }

fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_kf26b46be__nm_init() -> Arc<String> {
return Arc::new(String::from("scan-bound-exceeded: the listing examined "));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_kf26b46be() -> Arc<String> { __nm_konst(12208330715771813483u64, "k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_kf26b46be", k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_kf26b46be__nm_init) }

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_l_25(mut cp_26: Tstrata_types_TenantState, mut cp_27: Tstrata_types_Principal, mut cp_28: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_29: Arc<String>;
t_29 = a0.f_3.f_0;
return k_strata_kernel_ledger_policy_account_perm_667cf088_u(cp_26, cp_27, cp_28, a0.f_1, a0.f_2, t_29);
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u_l_5(mut cp_6: Tstrata_types_LedgerUnit, mut cp_9: Arc<String>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_7: u8;
let mut t_8: Arc<String>;
let mut t_10: u8;
t_7 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_2, cp_6);
t_8 = a0.f_3.f_0;
t_10 = __nm_seq(&*{t_8}, &*{cp_9});
return ((t_7) & (t_10));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstrata_types_LedgerOrder, mut a5: u32, mut a6: u32, mut a7: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_0: u32;
let mut x_1: u64;
let mut t_2: u64;
let mut t_3: u64;
let mut t_4: u64;
let mut x_5: u64;
let mut t_6: u8;
let mut r_7: u64;
let mut x_8: u64;
t_0 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
x_1 = ((t_0) as u64);
t_2 = ((a5) as u64);
t_3 = ((a6) as u64);
t_4 = (t_2).wrapping_add(t_3);
x_5 = (t_4).wrapping_add(1u64);
t_6 = (((x_5) < (x_1)) as u8);
if (t_6) != 0 {
r_7 = x_5;
} else {
r_7 = x_1;
}
x_8 = r_7;
return k_strata_kernel_ledger_read_ranked_filtere_6db4afd4_u(x_5, x_1, a7.f_3, a7.f_1, a6, a5, a4, a3, a2, a1, a0, x_8);
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut x_0: Tstrata_types_Result_11ae3666;
let mut r_79: Tstrata_types_Result_18778fd6;
x_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a4.clone());
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_1: Tstrata_types_TenantState;
let mut t_2: u8;
let mut t_3: u8;
let mut r_77: Tstrata_types_Result_18778fd6;
v_1 = __f0;
t_2 = k_strata_kernel_ledger_pool_declared_83f7135b_u(v_1.f_5.clone(), a1.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
t_4 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_k1df829d5();
t_5 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_kea36a2a6();
t_6 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_k81abe2a6();
t_7 = __nm_cat(t_6, &*{a1.f_0});
t_8 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_4, t_5, t_7);
r_77 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_8)) };
} else {
let mut t_9: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_10: Tstrata_types_Result_8d16c8ab;
let mut t_11: Tstrata_types_Result_8d16c8ab;
let mut t_13: u64;
let mut t_14: u64;
let mut x_56: Tstrata_types_Result_8d16c8ab;
let mut r_76: Tstrata_types_Result_18778fd6;
t_9 = k_strata_kernel_ledger_pool_tree_a1314f42_u(v_1.f_5, a1.clone());
t_10 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_kcb3c5411();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.ledger.read_tree_balance");
let mut t_12: Tstrata_types_LedgerPoolName;
let mut r_55: Tstrata_types_Result_8d16c8ab;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
let mut v_16: Tstd_Tuple3_0c7f3404;
let mut x_17: i64;
let mut x_18: Tstd_Option_75a97625;
let mut x_19: u8;
let mut t_20: Tstrata_types_LedgerOwner;
let mut t_21: Tstrata_types_Result_18778fd6;
let mut r_53: Tstrata_types_Result_8d16c8ab;
v_16 = __f0.clone();
x_17 = v_16.f_0;
x_18 = v_16.f_1;
x_19 = v_16.f_2;
t_20 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(t_12.clone())) };
t_21 = k_strata_kernel_ledger_read_balance_ba483680_u(a0.clone(), t_20, a2.clone(), a3.clone(), 0u8, a4.clone());
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_18778fd6::C0(__f0) => {
let mut v_22: Tstrata_types_LedgerBalance;
let mut x_23: i64;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: u8;
let mut t_34: u8;
let mut r_46: Tstrata_types_Result_8d16c8ab;
v_22 = __f0;
x_23 = v_22.f_2.f_0.clone();
t_24 = __nm_bofs(((x_17) as i128));
t_25 = __nm_bofs(((x_23) as i128));
t_26 = __nm_badd(t_24, t_25);
t_27 = Big::S(-9223372036854775808i64);
t_28 = __nm_blt(t_26, t_27);
t_29 = Big::S(9223372036854775807i64);
t_30 = __nm_bofs(((x_17) as i128));
t_31 = __nm_bofs(((x_23) as i128));
t_32 = __nm_badd(t_30, t_31);
t_33 = __nm_blt(t_29, t_32);
t_34 = ((t_28) | (t_33));
if (t_34) != 0 {
let mut t_35: Tstrata_types_ErrorKind;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_DomainError;
t_35 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd55fc22c();
t_36 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6f2d9188();
t_37 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd6835352();
t_38 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_35, t_36, t_37);
r_46 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(t_38)) };
} else {
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: i64;
let mut t_43: u8;
let mut r_44: Tstd_Option_75a97625;
let mut t_45: Tstd_Tuple3_0c7f3404;
t_39 = __nm_bofs(((x_17) as i128));
t_40 = __nm_bofs(((x_23) as i128));
t_41 = __nm_badd(t_39, t_40);
if (((__nm_blt(t_41.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_41.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_tree_balance", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_42 = ((__nm_btos(t_41)) as i64);
t_43 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_12, a1.clone());
if (t_43) != 0 {
r_44 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C1(v_22)) };
} else {
r_44 = x_18;
}
t_45 = Tstd_Tuple3_0c7f3404 { f_0: t_42, f_1: r_44, f_2: 1u8 };
r_46 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_45)) };
}
r_53 = r_46;
}
__nm_Tstrata_types_Result_18778fd6::C1(__f0) => {
let mut v_47: Tstrata_types_DomainError;
let mut t_50: Arc<dyn Fn(Tstrata_types_Check) -> u8>;
let mut t_51: u8;
let mut r_52: Tstrata_types_Result_8d16c8ab;
v_47 = __f0;
t_50 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_read_tree_balance_5274675e_u_l_48(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_51 = k_std_array_any_09d4ded0_u(t_50, v_47.f_2.clone());
if (t_51) != 0 {
r_52 = t_11;
} else {
r_52 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(v_47)) };
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
r_55 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_55;
t_13 = (t_13).wrapping_add(1u64);
}
x_56 = t_11;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
let mut v_57: Tstd_Tuple3_0c7f3404;
let mut x_58: i64;
let mut x_59: Tstd_Option_75a97625;
let mut x_60: u8;
let mut t_61: u8;
let mut r_74: Tstrata_types_Result_18778fd6;
v_57 = __f0;
x_58 = v_57.f_0;
x_59 = v_57.f_1;
x_60 = v_57.f_2;
t_61 = ((x_60) ^ (1u8));
if (t_61) != 0 {
let mut t_62: Tstrata_types_DomainError;
t_62 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_74 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_62)) };
} else {
let mut t_63: Tstrata_types_LedgerOwner;
let mut t_64: Tstrata_types_LedgerAccountId;
let mut t_65: Tstrata_types_LedgerAmount;
let mut r_67: u64;
let mut t_68: Arc<String>;
let mut t_69: u8;
let mut t_70: u8;
let mut r_72: Tstd_Option_19a690c6;
let mut t_73: Tstrata_types_LedgerBalance;
t_63 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a1)) };
t_64 = k_strata_kernel_ledger_account_id_baae09fe_u(v_1.f_0, t_63, a2.clone(), a3.clone());
t_65 = Tstrata_types_LedgerAmount { f_0: x_58 };
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_75a97625::C0 => {
r_67 = 0u64;
}
__nm_Tstd_Option_75a97625::C1(__f0) => {
let mut v_66: Tstrata_types_LedgerBalance;
v_66 = __f0;
r_67 = v_66.f_3;
}
_ => {
__nm_trap();
}
}
}
t_68 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_kf0f15e49();
t_69 = __nm_seq(&*{a3.clone()}, &*{t_68});
t_70 = ((t_69) ^ (1u8));
if (t_70) != 0 {
let mut t_71: Tstrata_types_LedgerScope;
t_71 = k_strata_kernel_ledger_scope_value_6b18bec3(a3);
r_72 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_71)) };
} else {
r_72 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6c0bb9af();
}
t_73 = Tstrata_types_LedgerBalance { f_0: t_64, f_1: a2, f_2: t_65, f_3: r_67, f_4: r_72 };
r_74 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_73)) };
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
let mut v_75: Tstrata_types_DomainError;
v_75 = __f0;
r_76 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_78: Tstrata_types_DomainError;
v_78 = __f0;
r_79 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_78)) };
}
_ => {
__nm_trap();
}
}
}
return r_79;
}

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k1df829d5__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k1df829d5() -> Tstrata_types_ErrorKind { __nm_konst(7322630404615017302u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_k1df829d5", k_strata_kernel_ledger_read_tree_balance_5274675e_u_k1df829d5__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6c0bb9af__nm_init() -> Tstd_Option_19a690c6 {
return Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6c0bb9af() -> Tstd_Option_19a690c6 { __nm_konst(2921405006062916259u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6c0bb9af", k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6c0bb9af__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6f2d9188__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:invalid-amount"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6f2d9188() -> Arc<String> { __nm_konst(7147917326396607601u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6f2d9188", k_strata_kernel_ledger_read_tree_balance_5274675e_u_k6f2d9188__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k81abe2a6__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant declares no ledger pool "));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_k81abe2a6() -> Arc<String> { __nm_konst(7089913625058413714u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_k81abe2a6", k_strata_kernel_ledger_read_tree_balance_5274675e_u_k81abe2a6__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kcb3c5411__nm_init() -> Tstrata_types_Result_8d16c8ab {
let mut t_0: Tstd_Option_75a97625;
let mut t_1: Tstd_Tuple3_0c7f3404;
t_0 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C0) };
t_1 = Tstd_Tuple3_0c7f3404 { f_0: (0u64 as i64), f_1: t_0, f_2: 0u8 };
return Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_1)) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kcb3c5411() -> Tstrata_types_Result_8d16c8ab { __nm_konst(8850742522413785720u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_kcb3c5411", k_strata_kernel_ledger_read_tree_balance_5274675e_u_kcb3c5411__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd55fc22c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd55fc22c() -> Tstrata_types_ErrorKind { __nm_konst(9577689958232949275u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd55fc22c", k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd55fc22c__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd6835352__nm_init() -> Arc<String> {
return Arc::new(String::from("the balance of the tree is out of range"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd6835352() -> Arc<String> { __nm_konst(11040159495344462621u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd6835352", k_strata_kernel_ledger_read_tree_balance_5274675e_u_kd6835352__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kea36a2a6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-owner"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kea36a2a6() -> Arc<String> { __nm_konst(14165583454383196940u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_kea36a2a6", k_strata_kernel_ledger_read_tree_balance_5274675e_u_kea36a2a6__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kf0f15e49__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kf0f15e49() -> Arc<String> { __nm_konst(12673811985321521870u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_kf0f15e49", k_strata_kernel_ledger_read_tree_balance_5274675e_u_kf0f15e49__nm_init) }

fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kffc85fdd__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-account"));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_kffc85fdd() -> Arc<String> { __nm_konst(12649153983349511376u64, "k_strata_kernel_ledger_read_tree_balance_5274675e_u_kffc85fdd", k_strata_kernel_ledger_read_tree_balance_5274675e_u_kffc85fdd__nm_init) }

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_l_48(mut a0: Tstrata_types_Check) -> u8 {
let mut t_49: Arc<String>;
t_49 = k_strata_kernel_ledger_read_tree_balance_5274675e_u_kffc85fdd();
return __nm_seq(&*{a0.f_0}, &*{t_49});
}

pub fn k_strata_kernel_ledger_replayed_balance_b0bc4d90(mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Result_937e7a6c {
let mut t_0: Tstd_Tuple2_7527028a;
let mut t_1: Tstd_Tuple2_7527028a;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_ledger_replayed_balance_b0bc4d90_k9e1b3ad8();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.replayed_balance");
let mut t_2: Tstrata_types_LedgerEntry;
let mut r_33: Tstd_Tuple2_7527028a;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_937e7a6c::C0(__f0) => {
let mut v_6: i64;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u64;
let mut x_10: u8;
let mut x_11: i64;
let mut t_12: Big;
let mut t_13: Big;
let mut x_14: Big;
let mut t_15: u8;
let mut r_29: Tstrata_types_Result_937e7a6c;
let mut t_30: Big;
let mut t_31: Big;
v_6 = __f0.clone();
t_7 = Big::S(1i64);
t_8 = __nm_badd(t_1.f_1.clone(), t_7);
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_9 = ((__nm_btos(t_8)) as u64);
x_10 = (((t_2.f_1) == (t_9)) as u8);
x_11 = t_2.f_2.f_0;
t_12 = __nm_bofs(((v_6) as i128));
t_13 = __nm_bofs(((x_11) as i128));
x_14 = __nm_badd(t_12, t_13);
t_15 = ((x_10) ^ (1u8));
if (t_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u64;
t_16 = Big::S(1i64);
t_17 = __nm_badd(t_1.f_1.clone(), t_16);
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_18 = ((__nm_btos(t_17)) as u64);
r_29 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C1(t_18)) };
} else {
let mut t_19: Big;
let mut t_20: u8;
let mut t_21: Big;
let mut t_22: u8;
let mut t_23: u8;
let mut r_28: Tstrata_types_Result_937e7a6c;
t_19 = Big::S(9223372036854775807i64);
t_20 = __nm_blt(t_19, x_14.clone());
t_21 = k_strata_kernel_ledger_replayed_balance_b0bc4d90_k4d49a27c();
t_22 = __nm_blt(x_14.clone(), t_21);
t_23 = ((t_20) | (t_22));
if (t_23) != 0 {
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u64;
t_24 = Big::S(1i64);
t_25 = __nm_badd(t_1.f_1.clone(), t_24);
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_25.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_26 = ((__nm_btos(t_25)) as u64);
r_28 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C1(t_26)) };
} else {
let mut t_27: i64;
if (((__nm_blt(x_14.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_14.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_27 = ((__nm_btos(x_14)) as i64);
r_28 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C0(t_27)) };
}
r_29 = r_28;
}
t_30 = Big::S(1i64);
t_31 = __nm_badd(t_1.f_1, t_30);
r_33 = Tstd_Tuple2_7527028a { f_0: r_29, f_1: t_31 };
}
__nm_Tstrata_types_Result_937e7a6c::C1(__f0) => {
r_33 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_33;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1.f_0;
}

fn k_strata_kernel_ledger_replayed_balance_b0bc4d90_k4d49a27c__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_ledger_replayed_balance_b0bc4d90_k4d49a27c() -> Big { __nm_konst(15230477182993220480u64, "k_strata_kernel_ledger_replayed_balance_b0bc4d90_k4d49a27c", k_strata_kernel_ledger_replayed_balance_b0bc4d90_k4d49a27c__nm_init) }

fn k_strata_kernel_ledger_replayed_balance_b0bc4d90_k9e1b3ad8__nm_init() -> Tstd_Tuple2_7527028a {
let mut t_0: Tstrata_types_Result_937e7a6c;
let mut t_1: Big;
t_0 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C0((0u64 as i64))) };
t_1 = Big::S(0i64);
return Tstd_Tuple2_7527028a { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_ledger_replayed_balance_b0bc4d90_k9e1b3ad8() -> Tstd_Tuple2_7527028a { __nm_konst(9900052190693631689u64, "k_strata_kernel_ledger_replayed_balance_b0bc4d90_k9e1b3ad8", k_strata_kernel_ledger_replayed_balance_b0bc4d90_k9e1b3ad8__nm_init) }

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

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_11ae3666 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_19: Tstrata_types_Result_11ae3666;
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, a1.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_DomainError;
t_2 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd541e8b();
t_3 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd6197dc();
t_4 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_k3746d0ef();
t_5 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_2, t_3, t_4);
r_19 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_5)) };
} else {
let mut r_18: Tstrata_types_Result_11ae3666;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_DomainError;
t_6 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_kdebd87ce();
t_7 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_k136e3006();
t_8 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_k901a1662();
t_9 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_6, t_7, t_8);
r_18 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_10: Tstrata_types_TenantState;
let mut t_11: u8;
let mut t_12: u8;
let mut r_17: Tstrata_types_Result_11ae3666;
v_10 = __f0;
t_11 = k_strata_types_TenantId_eq_dc38ce95_u(v_10.f_0.clone(), a1.f_0);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
let mut t_13: Tstrata_types_ErrorKind;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_DomainError;
t_13 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd541e8b();
t_14 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd6197dc();
t_15 = k_strata_kernel_ledger_tenant_of_e123cb7c_u_k3746d0ef();
t_16 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_13, t_14, t_15);
r_17 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_16)) };
} else {
r_17 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(v_10)) };
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
return r_19;
}

fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_k136e3006__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_k136e3006() -> Arc<String> { __nm_konst(11034587190183787029u64, "k_strata_kernel_ledger_tenant_of_e123cb7c_u_k136e3006", k_strata_kernel_ledger_tenant_of_e123cb7c_u_k136e3006__nm_init) }

fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_k3746d0ef__nm_init() -> Arc<String> {
return Arc::new(String::from("snapshot holds another tenant"));
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_k3746d0ef() -> Arc<String> { __nm_konst(1792778512864572848u64, "k_strata_kernel_ledger_tenant_of_e123cb7c_u_k3746d0ef", k_strata_kernel_ledger_tenant_of_e123cb7c_u_k3746d0ef__nm_init) }

fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_k901a1662__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_k901a1662() -> Arc<String> { __nm_konst(17138210194929838297u64, "k_strata_kernel_ledger_tenant_of_e123cb7c_u_k901a1662", k_strata_kernel_ledger_tenant_of_e123cb7c_u_k901a1662__nm_init) }

fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd541e8b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd541e8b() -> Tstrata_types_ErrorKind { __nm_konst(6859472871071793491u64, "k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd541e8b", k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd541e8b__nm_init) }

fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd6197dc__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:snapshot_matches_context"));
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd6197dc() -> Arc<String> { __nm_konst(5260160734418217240u64, "k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd6197dc", k_strata_kernel_ledger_tenant_of_e123cb7c_u_kbd6197dc__nm_init) }

fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_kdebd87ce__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u_kdebd87ce() -> Tstrata_types_ErrorKind { __nm_konst(15905646282439074551u64, "k_strata_kernel_ledger_tenant_of_e123cb7c_u_kdebd87ce", k_strata_kernel_ledger_tenant_of_e123cb7c_u_kdebd87ce__nm_init) }

pub fn k_strata_kernel_ledger_tidy_state_f7aadfe2(mut a0: Tstd_Option_7f437f1b) -> Tstd_Option_7f437f1b {
let mut r_20: Tstd_Option_7f437f1b;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_20 = k_strata_kernel_ledger_tidy_state_f7aadfe2_k7b9cdd13();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerState;
let mut r_6: Tstd_Option_e6c55bcd;
let mut x_7: Tstd_Option_e6c55bcd;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut r_16: u8;
let mut t_17: u8;
let mut r_19: Tstd_Option_7f437f1b;
v_0 = __f0;
{ let __nm_s = v_0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_6 = k_strata_kernel_ledger_tidy_state_f7aadfe2_k3b4216e8();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
let mut v_1: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_5: Tstd_Option_e6c55bcd;
v_1 = __f0;
t_2 = __nm_bofu((((v_1.len() as u64)) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
r_5 = k_strata_kernel_ledger_tidy_state_f7aadfe2_k3b4216e8();
} else {
r_5 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(v_1)) };
}
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = k_std_map_size_663f8673(v_0.f_0.clone());
t_9 = Big::S(0i64);
t_10 = __nm_beq(t_8, t_9);
t_11 = k_std_map_size_6aef7dee(v_0.f_1.clone());
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
t_14 = ((t_10) & (t_13));
{ let __nm_s = x_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_16 = 1u8;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_17 = ((t_14) & (r_16));
if (t_17) != 0 {
r_19 = k_strata_kernel_ledger_tidy_state_f7aadfe2_k7b9cdd13();
} else {
let mut t_18: Tstrata_types_LedgerState;
t_18 = Tstrata_types_LedgerState { f_0: v_0.f_0, f_1: v_0.f_1, f_2: x_7 };
r_19 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(t_18)) };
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

fn k_strata_kernel_ledger_tidy_state_f7aadfe2_k3b4216e8__nm_init() -> Tstd_Option_e6c55bcd {
return Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}

pub fn k_strata_kernel_ledger_tidy_state_f7aadfe2_k3b4216e8() -> Tstd_Option_e6c55bcd { __nm_konst(7054025222156515859u64, "k_strata_kernel_ledger_tidy_state_f7aadfe2_k3b4216e8", k_strata_kernel_ledger_tidy_state_f7aadfe2_k3b4216e8__nm_init) }

fn k_strata_kernel_ledger_tidy_state_f7aadfe2_k7b9cdd13__nm_init() -> Tstd_Option_7f437f1b {
return Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
}

pub fn k_strata_kernel_ledger_tidy_state_f7aadfe2_k7b9cdd13() -> Tstd_Option_7f437f1b { __nm_konst(4617083324362962142u64, "k_strata_kernel_ledger_tidy_state_f7aadfe2_k7b9cdd13", k_strata_kernel_ledger_tidy_state_f7aadfe2_k7b9cdd13__nm_init) }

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

pub fn k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerTransaction) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Big;
let mut t_1: Big;
let mut x_2: Arc<Vec<Big>>;
let mut t_3: Tstd_Set_434a496e;
let mut t_4: Tstd_Set_434a496e;
let mut t_6: u64;
let mut t_7: u64;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
x_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_std_set_empty_e303dcfe();
t_4 = t_3;
t_6 = 0u64;
t_7 = (x_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.ledger_transaction.needs");
let mut t_5: Big;
let mut t_9: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_LedgerPostingRequest;
let mut t_12: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_13: Tstd_Set_434a496e;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a1.clone(), t_5);
t_12 = k_strata_kernel_ledger_posting_needs_ea575041_u(a0.clone(), t_11);
t_13 = k_std_set_of_array_e6506419_u(t_10, t_12);
t_4 = k_std_set_union_14dbc0a2_u(t_9, t_4, t_13);
t_6 = (t_6).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_4);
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

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_LedgerPoolName>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>;
let mut t_9: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_10: u64;
let mut t_11: u64;
t_0 = k_strata_kernel_ledger_pool_tree_a1314f42_u(a0.f_5, a1);
t_8 = { let __c0 = a0.f_0; let __c1 = a2; let __c2 = a3; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { k_strata_kernel_ledger_tree_needs_288dc18c_u_l_1(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>) };
t_9 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_10 = 0u64;
t_11 = (t_0.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.ledger.tree_needs");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
{ let __v = (&*(t_8.clone()))(t_0[__nm_ix(t_10)].clone()); __nm_push("strata.kernel.ledger.tree_needs", &mut t_9, __v); }
t_10 = (t_10).wrapping_add(1u64);
}
return t_9;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_u_l_1(mut cp_2: Tstrata_types_TenantId, mut cp_4: Tstrata_types_LedgerUnit, mut cp_5: Arc<String>, mut a0: Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed {
let mut t_3: Tstrata_types_LedgerOwner;
let mut t_6: Tstrata_types_LedgerAccountId;
let mut t_7: Tstrata_types_LedgerNeed;
t_3 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a0)) };
t_6 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_2, t_3, cp_4, cp_5);
t_7 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_6)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_7)) };
}

pub fn k_strata_kernel_ledger_unknown_unit_43b9c2e9(mut a0: Tstrata_types_LedgerUnit) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_ledger_unknown_unit_43b9c2e9_k296618ba();
t_1 = k_strata_kernel_ledger_unknown_unit_43b9c2e9_k67c22dd8();
t_2 = k_strata_kernel_ledger_unknown_unit_43b9c2e9_kfcf99f64();
t_3 = __nm_cat(t_2, &*{a0.f_0});
return k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_3);
}

fn k_strata_kernel_ledger_unknown_unit_43b9c2e9_k296618ba__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_unknown_unit_43b9c2e9_k296618ba() -> Tstrata_types_ErrorKind { __nm_konst(15684140604719779625u64, "k_strata_kernel_ledger_unknown_unit_43b9c2e9_k296618ba", k_strata_kernel_ledger_unknown_unit_43b9c2e9_k296618ba__nm_init) }

fn k_strata_kernel_ledger_unknown_unit_43b9c2e9_k67c22dd8__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-unit"));
}

pub fn k_strata_kernel_ledger_unknown_unit_43b9c2e9_k67c22dd8() -> Arc<String> { __nm_konst(8243063053024089351u64, "k_strata_kernel_ledger_unknown_unit_43b9c2e9_k67c22dd8", k_strata_kernel_ledger_unknown_unit_43b9c2e9_k67c22dd8__nm_init) }

fn k_strata_kernel_ledger_unknown_unit_43b9c2e9_kfcf99f64__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant declares no ledger unit "));
}

pub fn k_strata_kernel_ledger_unknown_unit_43b9c2e9_kfcf99f64() -> Arc<String> { __nm_konst(11748129009460065421u64, "k_strata_kernel_ledger_unknown_unit_43b9c2e9_kfcf99f64", k_strata_kernel_ledger_unknown_unit_43b9c2e9_kfcf99f64__nm_init) }

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_Result_11ae3666;
let mut r_12: Tstrata_types_Result_bf6b37d9;
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0, a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_1: Tstrata_types_TenantState;
let mut t_2: Tstd_Option_fa0a2375;
let mut t_3: Tstrata_types_Result_691c0f6f;
let mut r_10: Tstrata_types_Result_bf6b37d9;
v_1 = __f0;
t_2 = k_strata_kernel_ledger_verify_access_1f2060d4_u_k523e6923();
t_3 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), a1.f_1.clone(), t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
let mut v_4: Tstrata_kernel_ledger_Reach;
let mut r_8: Tstrata_types_Result_bf6b37d9;
v_4 = __f0;
{ let __nm_s = v_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
let mut t_5: Arc<String>;
let mut t_6: u8;
let mut r_7: Tstrata_types_Result_bf6b37d9;
t_5 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_6 = k_strata_kernel_ledger_holds_d112e576_u(v_1, a1.f_1, t_5);
if (t_6) != 0 {
r_7 = k_strata_kernel_ledger_verify_access_1f2060d4_u_k90be6210();
} else {
r_7 = k_strata_kernel_ledger_verify_access_1f2060d4_u_kf7e0a925();
}
r_8 = r_7;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
r_8 = k_strata_kernel_ledger_verify_access_1f2060d4_u_kf7e0a925();
}
_ => {
__nm_trap();
}
}
}
r_10 = r_8;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
let mut v_9: Tstrata_types_DomainError;
v_9 = __f0;
r_10 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_11: Tstrata_types_DomainError;
v_11 = __f0;
r_12 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

fn k_strata_kernel_ledger_verify_access_1f2060d4_u_k523e6923__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_u_k523e6923() -> Tstd_Option_fa0a2375 { __nm_konst(13235136743417903459u64, "k_strata_kernel_ledger_verify_access_1f2060d4_u_k523e6923", k_strata_kernel_ledger_verify_access_1f2060d4_u_k523e6923__nm_init) }

fn k_strata_kernel_ledger_verify_access_1f2060d4_u_k90be6210__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_u_k90be6210() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(16618132829058673433u64, "k_strata_kernel_ledger_verify_access_1f2060d4_u_k90be6210", k_strata_kernel_ledger_verify_access_1f2060d4_u_k90be6210__nm_init) }

fn k_strata_kernel_ledger_verify_access_1f2060d4_u_kf7e0a925__nm_init() -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstd_Option_d7d56b19;
let mut t_5: Tstrata_types_DomainError;
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: Arc::new(String::from("permission:capability:ledger-read")), f_1: 0u8, f_2: Arc::new(String::from("does not hold ledger-read without a ledger policy")) };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_5 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("verifying a balance needs ledger-read, unbounded by a ledger policy")), f_2: t_3, f_3: t_4 };
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_5)) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_u_kf7e0a925() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(13439912215569833315u64, "k_strata_kernel_ledger_verify_access_1f2060d4_u_kf7e0a925", k_strata_kernel_ledger_verify_access_1f2060d4_u_kf7e0a925__nm_init) }

pub fn k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(mut a0: u8) -> u32 {
return 10000u32;
}

pub fn k_strata_kernel_limits_MAX_READ_IDS_77935527(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_object_meta_is_object_meta_e4e3a82f(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut r_92: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
r_92 = 1u8;
}
_ => {
r_92 = 0u8;
}
}
}
return r_92;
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

pub fn k_strata_kernel_operations_reads_individua_64ec0137(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> u8 { k_strata_kernel_operations_reads_individua_64ec0137_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>) };
return k_std_array_any_fb13375b_u(t_1, a0.f_5);
}

pub fn k_strata_kernel_operations_reads_individua_64ec0137_l_0(mut a0: Tstrata_types_TenantOperationCondition) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0.f_1);
}

pub fn k_strata_kernel_operations_reads_individua_68140283(mut a0: Tstrata_types_Expr) -> u8 {
let mut r_115: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_3: Arc<Vec<Tstrata_types_Expr>>;
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_3 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_2, t_3);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut t_7: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_8: Arc<Vec<Tstrata_types_Expr>>;
t_7 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_8 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_7, t_8);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_14: Arc<Vec<Tstrata_types_Expr>>;
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_14 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_13, t_14);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_18: Arc<Vec<Tstrata_types_Expr>>;
t_17 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_16(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_18 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_17, t_18);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut t_22: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_23: Arc<Vec<Tstrata_types_Expr>>;
t_22 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_21(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_23 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_22, t_23);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut t_26: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_27: Arc<Vec<Tstrata_types_Expr>>;
t_26 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_27 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_26, t_27);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut t_30: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_31: Arc<Vec<Tstrata_types_Expr>>;
t_30 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_29(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_31 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_30, t_31);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut t_36: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_37: Arc<Vec<Tstrata_types_Expr>>;
t_36 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_35(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_37 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_36, t_37);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut t_41: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_42: Arc<Vec<Tstrata_types_Expr>>;
t_41 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_40(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_42 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_41, t_42);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut t_45: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_46: Arc<Vec<Tstrata_types_Expr>>;
t_45 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_44(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_46 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_45, t_46);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut t_49: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_50: Arc<Vec<Tstrata_types_Expr>>;
t_49 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_48(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_50 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_49, t_50);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut t_53: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_54: Arc<Vec<Tstrata_types_Expr>>;
t_53 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_52(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_54 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_53, t_54);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut t_58: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_59: Arc<Vec<Tstrata_types_Expr>>;
t_58 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_57(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_59 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_58, t_59);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut t_63: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_64: Arc<Vec<Tstrata_types_Expr>>;
t_63 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_62(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_64 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_63, t_64);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut t_67: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_68: Arc<Vec<Tstrata_types_Expr>>;
t_67 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_66(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_68 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_67, t_68);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut t_71: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_72: Arc<Vec<Tstrata_types_Expr>>;
t_71 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_70(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_72 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_71, t_72);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut t_75: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_76: Arc<Vec<Tstrata_types_Expr>>;
t_75 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_74(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_76 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_75, t_76);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut t_82: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_83: Arc<Vec<Tstrata_types_Expr>>;
t_82 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_81(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_83 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_82, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut t_88: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_89: Arc<Vec<Tstrata_types_Expr>>;
t_88 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_87(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_89 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_88, t_89);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut t_94: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_95: Arc<Vec<Tstrata_types_Expr>>;
t_94 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_93(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_95 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_94, t_95);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut t_99: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_100: Arc<Vec<Tstrata_types_Expr>>;
t_99 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_98(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_100 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_99, t_100);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut t_104: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_105: Arc<Vec<Tstrata_types_Expr>>;
t_104 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_103(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_105 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_104, t_105);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut t_109: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_110: Arc<Vec<Tstrata_types_Expr>>;
t_109 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_108(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_110 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_109, t_110);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut t_113: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
let mut t_114: Arc<Vec<Tstrata_types_Expr>>;
t_113 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_112(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_114 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_113, t_114);
}
_ => {
r_115 = 1u8;
}
}
}
return r_115;
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_1(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_103(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_108(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_112(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_12(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_16(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_21(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_25(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_29(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_35(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_40(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_44(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_48(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_52(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_57(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_6(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_62(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_66(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_70(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_74(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_81(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_87(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_93(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_98(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantOperationId, mut a2: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Option_6085bea9;
let mut t_1: Tstd_Set_434a496e;
let mut t_2: Tstd_Set_434a496e;
t_0 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0.clone())) };
t_1 = k_std_set_empty_e303dcfe();
t_2 = k_strata_kernel_operations_plan_e45a5da5_u(a0.f_5, t_0, a1, a2, t_1);
return k_std_set_elements_51b64cf8(t_2);
}

pub fn k_strata_kernel_operations_result_of_f030807f_u(mut a0: Tstrata_types_Output, mut a1: Tstrata_types_StateRevision, mut a2: u8) -> Tstd_Option_e1203502 {
let mut r_35: Tstd_Option_e1203502;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
let mut v_19: Tstrata_types_TenantOperationId;
let mut v_20: Arc<Vec<Tstrata_types_RecordId>>;
let mut v_21: Arc<Vec<Tstrata_types_RecordId>>;
let mut v_22: Arc<Vec<Tstrata_types_RecordId>>;
let mut v_23: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_24: Tstrata_types_TenantOperationResult;
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
v_22 = __f3;
v_23 = __f4;
t_24 = Tstrata_types_TenantOperationResult { f_0: v_19, f_1: a2, f_2: v_20, f_3: v_21, f_4: v_22, f_5: v_23, f_6: a1 };
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_24)) };
}
_ => {
r_35 = k_strata_kernel_operations_result_of_f030807f_u_k0335145e();
}
}
}
return r_35;
}

fn k_strata_kernel_operations_result_of_f030807f_u_k0335145e__nm_init() -> Tstd_Option_e1203502 {
return Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_u_k0335145e() -> Tstd_Option_e1203502 { __nm_konst(12764447709000957279u64, "k_strata_kernel_operations_result_of_f030807f_u_k0335145e", k_strata_kernel_operations_result_of_f030807f_u_k0335145e__nm_init) }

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

pub fn k_strata_kernel_query_plan_COMMON_VALUES_a89507dc(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(mut a0: u8) -> u32 {
return k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
}

pub fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8(mut a0: Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_query_plan_IndexPair| -> Tstd_Ordering { k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>) };
}

fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k0b28298c__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k0b28298c() -> Tstd_Ordering { __nm_konst(12318872627859999457u64, "k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k0b28298c", k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k0b28298c__nm_init) }

fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k7c30021b__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k7c30021b() -> Tstd_Ordering { __nm_konst(1555859679994610246u64, "k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k7c30021b", k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k7c30021b__nm_init) }

fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_kdca0bd5d__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_kdca0bd5d() -> Tstd_Ordering { __nm_konst(2631909072316714295u64, "k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_kdca0bd5d", k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_kdca0bd5d__nm_init) }

pub fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_l_0(mut cp_1: Tstrata_kernel_query_plan_IndexPair, mut a0: Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering {
let mut t_2: Tstd_Ordering;
let mut r_7: Tstd_Ordering;
t_2 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(cp_1.f_0, a0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_7 = k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_kdca0bd5d();
}
__nm_Tstd_Ordering::C1 => {
let mut t_3: Tstd_Ordering;
let mut r_6: Tstd_Ordering;
t_3 = k_strata_types_FieldId_cmp_4d61d8d6_u(cp_1.f_1, a0.f_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_6 = k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_kdca0bd5d();
}
__nm_Tstd_Ordering::C1 => {
let mut t_4: Tstd_Ordering;
let mut r_5: Tstd_Ordering;
t_4 = k_std_cmp_str_ffdd67d4_u(cp_1.f_2, a0.f_2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_5 = k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_kdca0bd5d();
}
__nm_Tstd_Ordering::C1 => {
r_5 = k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k7c30021b();
}
__nm_Tstd_Ordering::C2 => {
r_5 = k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k0b28298c();
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
__nm_Tstd_Ordering::C2 => {
r_6 = k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k0b28298c();
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
__nm_Tstd_Ordering::C2 => {
r_7 = k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_k0b28298c();
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_query_plan_IndexPlan_eq_ee8d5553_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_kernel_query_plan_IndexPlan) -> u8 {
let mut t_0: u8;
let mut r_3: u8;
t_0 = k_strata_types_FieldId_eq_929a38f5_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
let mut t_1: u8;
let mut r_2: u8;
t_1 = k_strata_kernel_query_plan_Probe_eq_34d73f31_u(a0.f_1, a1.f_1);
if (t_1) != 0 {
r_2 = k_strata_kernel_query_plan_PlanOrder_eq_31d669d9_u(a0.f_2, a1.f_2);
} else {
r_2 = 0u8;
}
r_3 = r_2;
} else {
r_3 = 0u8;
}
return r_3;
}

pub fn k_strata_kernel_query_plan_Operand_eq_96c2e664(mut a0: Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_query_plan_Operand| -> u8 { k_strata_kernel_query_plan_Operand_eq_96c2e664_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>) };
}

pub fn k_strata_kernel_query_plan_Operand_eq_96c2e664_l_0(mut cp_1: Tstrata_kernel_query_plan_Operand, mut a0: Tstrata_kernel_query_plan_Operand) -> u8 {
let mut r_4: Big;
let mut x_5: Big;
let mut r_8: Big;
let mut x_9: Big;
let mut t_10: u8;
let mut r_20: u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_4 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
r_8 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
r_8 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_8 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = __nm_beq(x_5, x_9);
if (t_10) != 0 {
let mut r_19: u8;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
let mut v_11: Tstrata_types_Value;
let mut r_14: u8;
v_11 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
let mut v_12: Tstrata_types_Value;
v_12 = __f0;
r_14 = k_strata_types_Value_eq_f48447d0_u(v_11, v_12);
}
_ => {
r_14 = 0u8;
}
}
}
r_19 = r_14;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
let mut v_15: Arc<String>;
let mut r_18: u8;
v_15 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
let mut v_17: Arc<String>;
v_17 = __f0;
r_18 = k_std_eq_str_3d2bf7a2_u(v_15, v_17);
}
_ => {
r_18 = 0u8;
}
}
}
r_19 = r_18;
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_19 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
return r_20;
}

pub fn k_strata_kernel_query_plan_Operand_eq_96c2e664_u(mut a0: Tstrata_kernel_query_plan_Operand, mut a1: Tstrata_kernel_query_plan_Operand) -> u8 {
let mut r_2: Big;
let mut x_3: Big;
let mut r_6: Big;
let mut x_7: Big;
let mut t_8: u8;
let mut r_18: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_2 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
r_6 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
r_6 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_6 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = __nm_beq(x_3, x_7);
if (t_8) != 0 {
let mut r_17: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
let mut v_9: Tstrata_types_Value;
let mut r_12: u8;
v_9 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
let mut v_10: Tstrata_types_Value;
v_10 = __f0;
r_12 = k_strata_types_Value_eq_f48447d0_u(v_9, v_10);
}
_ => {
r_12 = 0u8;
}
}
}
r_17 = r_12;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
let mut v_13: Arc<String>;
let mut r_16: u8;
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
let mut v_15: Arc<String>;
v_15 = __f0;
r_16 = k_std_eq_str_3d2bf7a2_u(v_13, v_15);
}
_ => {
r_16 = 0u8;
}
}
}
r_17 = r_16;
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_17 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
return r_18;
}

pub fn k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(mut a0: Tstrata_kernel_query_plan_PlanOrder) -> u8 {
let mut r_3: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_3 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0;
r_3 = v_0;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_2: u8;
v_2 = __f1;
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_query_plan_PlanOrder_eq_31d669d9_u(mut a0: Tstrata_kernel_query_plan_PlanOrder, mut a1: Tstrata_kernel_query_plan_PlanOrder) -> u8 {
let mut r_3: Big;
let mut x_4: Big;
let mut r_8: Big;
let mut x_9: Big;
let mut t_10: u8;
let mut r_25: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_3 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
r_3 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
r_3 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_8 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
r_8 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
r_8 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = __nm_beq(x_4, x_9);
if (t_10) != 0 {
let mut r_24: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_24 = 1u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
let mut v_11: u8;
let mut r_15: u8;
v_11 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
let mut v_12: u8;
v_12 = __f0;
r_15 = k_std_eq_bool_1051e979_u(v_11, v_12);
}
_ => {
r_15 = 0u8;
}
}
}
r_24 = r_15;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_16: Arc<String>;
let mut v_17: u8;
let mut r_23: u8;
v_16 = __f0;
v_17 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_19: Arc<String>;
let mut v_20: u8;
let mut t_21: u8;
let mut r_22: u8;
v_19 = __f0;
v_20 = __f1;
t_21 = k_std_eq_str_3d2bf7a2_u(v_16, v_19);
if (t_21) != 0 {
r_22 = k_std_eq_bool_1051e979_u(v_17, v_20);
} else {
r_22 = 0u8;
}
r_23 = r_22;
}
_ => {
r_23 = 0u8;
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
} else {
r_25 = 0u8;
}
return r_25;
}

pub fn k_strata_kernel_query_plan_Probe_eq_34d73f31_u(mut a0: Tstrata_kernel_query_plan_Probe, mut a1: Tstrata_kernel_query_plan_Probe) -> u8 {
let mut r_4: Big;
let mut x_5: Big;
let mut r_10: Big;
let mut x_11: Big;
let mut t_12: u8;
let mut r_43: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
r_4 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
r_4 = Big::S(2i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
r_4 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
r_10 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
r_10 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
r_10 = Big::S(2i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
r_10 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = __nm_beq(x_5, x_11);
if (t_12) != 0 {
let mut r_42: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
let mut v_13: Tstrata_kernel_query_plan_Operand;
let mut r_18: u8;
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
let mut v_14: Tstrata_kernel_query_plan_Operand;
v_14 = __f0;
r_18 = k_strata_kernel_query_plan_Operand_eq_96c2e664_u(v_13, v_14);
}
_ => {
r_18 = 0u8;
}
}
}
r_42 = r_18;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Value>>;
let mut r_25: u8;
v_19 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
let mut v_21: Arc<Vec<Tstrata_types_Value>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>;
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
r_25 = k_std_eq_array_03706d5a_u(t_22, v_19, v_21);
}
_ => {
r_25 = 0u8;
}
}
}
r_42 = r_25;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
let mut v_26: Arc<String>;
let mut r_31: u8;
v_26 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_31 = k_std_eq_str_3d2bf7a2_u(v_26, v_29);
}
_ => {
r_31 = 0u8;
}
}
}
r_42 = r_31;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
let mut v_32: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut r_41: u8;
v_32 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
let mut v_36: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_37: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>;
let mut t_38: Arc<dyn Fn(Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>>;
let mut t_39: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>;
let mut t_40: Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>;
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Tstrata_types_CmpOp| -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8> { k_strata_types_CmpOp_eq_8be8127e(_a0) }) as Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>) };
t_38 = k_std_Tuple2_eq_4a1ef9e1(t_37);
t_39 = { (Arc::new(move |_a0: Tstrata_kernel_query_plan_Operand| -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> { k_strata_kernel_query_plan_Operand_eq_96c2e664(_a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) };
t_40 = (&*(t_38))(t_39);
r_41 = k_std_eq_array_d8b82723_u(t_40, v_32, v_36);
}
_ => {
r_41 = 0u8;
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
r_43 = 0u8;
}
return r_43;
}

pub fn k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(mut a0: Tstrata_kernel_query_plan_QueryPlan, mut a1: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
let mut r_2: Big;
let mut x_3: Big;
let mut r_6: Big;
let mut x_7: Big;
let mut t_8: u8;
let mut r_18: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_2 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_6 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
r_6 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_6 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = __nm_beq(x_3, x_7);
if (t_8) != 0 {
let mut r_17: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_17 = 1u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_9: Tstrata_kernel_query_plan_IndexPlan;
let mut r_12: u8;
v_9 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_10: Tstrata_kernel_query_plan_IndexPlan;
v_10 = __f0;
r_12 = k_strata_kernel_query_plan_IndexPlan_eq_ee8d5553_u(v_9, v_10);
}
_ => {
r_12 = 0u8;
}
}
}
r_17 = r_12;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
let mut v_13: Arc<String>;
let mut r_16: u8;
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
let mut v_15: Arc<String>;
v_15 = __f0;
r_16 = k_std_eq_str_3d2bf7a2_u(v_13, v_15);
}
_ => {
r_16 = 0u8;
}
}
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
return r_18;
}

pub fn k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Option_bb81b09c) -> Tstrata_kernel_query_plan_QueryPlan {
let mut r_2: Tstrata_kernel_query_plan_QueryPlan;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bb81b09c::C0 => {
r_2 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0, a1);
}
__nm_Tstd_Option_bb81b09c::C1(__f0) => {
let mut v_0: Tstrata_kernel_query_plan_TypeStats;
let mut x_1: Tstrata_kernel_query_plan_TypeStats;
v_0 = __f0;
x_1 = k_strata_kernel_query_plan_for_query_ada696e4_u(a0.clone(), a1.clone(), v_0);
r_2 = k_strata_kernel_query_plan_plan_with_stats_642ca0de_u(a0, a1, x_1.f_1, x_1.f_0);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u(mut a0: Tstrata_kernel_query_plan_QueryPlan, mut a1: Tstd_Map_1853843c, mut a2: u64) -> u64 {
let mut r_99: u64;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan;
v_0 = __f0;
r_99 = k_strata_kernel_query_plan_estimate_1c8481f0_u_o0(a1, v_0, a2);
}
_ => {
r_99 = a2;
}
}
}
return r_99;
}

fn k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd() -> Big { __nm_konst(10526345183711728886u64, "k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd", k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd__nm_init) }

fn k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed__nm_init() -> Tstd_Option_d8d9c43b {
return Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C0) };
}

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed() -> Tstd_Option_d8d9c43b { __nm_konst(7578022699683819416u64, "k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed", k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed__nm_init) }

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_o0(mut a1: Tstd_Map_1853843c, mut v_0: Tstrata_kernel_query_plan_IndexPlan, mut a2: u64) -> u64 {
let mut t_1: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_c7491922;
let mut r_97: u64;
let mut r_99: u64;
t_1 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_beae0477_u(t_1, a1, v_0.f_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c7491922::C0 => {
r_97 = a2;
}
__nm_Tstd_Option_c7491922::C1(__f0) => {
let mut v_3: Tstrata_kernel_query_plan_FieldStats;
v_3 = __f0;
r_97 = k_strata_kernel_query_plan_estimate_1c8481f0_u_o1(v_3, v_0);
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
return r_99;
}

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_o1(mut v_3: Tstrata_kernel_query_plan_FieldStats, mut v_0: Tstrata_kernel_query_plan_IndexPlan) -> u64 {
let mut x_4: u64;
let mut x_5: u64;
let mut t_6: u8;
let mut r_7: u64;
let mut x_8: u64;
let mut t_9: u64;
let mut t_11: u64;
let mut t_12: u64;
let mut x_14: u64;
let mut t_15: u8;
let mut r_16: u64;
let mut x_17: u64;
let mut x_18: u64;
let mut t_19: Big;
let mut x_20: u64;
let mut t_21: u8;
let mut r_22: u64;
let mut x_23: u64;
let mut t_24: u8;
let mut r_25: u64;
let mut x_26: u64;
let mut x_27: u64;
let mut x_28: u64;
let mut t_29: u8;
let mut r_30: u64;
let mut x_31: u64;
let mut x_32: u64;
let mut t_33: u8;
let mut r_34: u64;
let mut x_35: u64;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut x_39: u64;
let mut r_96: u64;
let mut r_97: u64;
x_4 = v_3.f_0.clone();
x_5 = v_3.f_2.clone();
t_6 = (((x_4) < (x_5)) as u8);
if (t_6) != 0 {
r_7 = 0u64;
} else {
r_7 = (x_4).wrapping_sub(x_5);
}
x_8 = r_7;
t_9 = 0u64;
t_11 = 0u64;
t_12 = (v_3.f_3.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.query_plan.estimate");
let mut t_10: Tstd_Tuple2_41d852a0;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_3.f_3[__nm_ix(t_11)].clone();
t_9 = (t_9).wrapping_add(t_10.f_1);
t_11 = (t_11).wrapping_add(1u64);
}
x_14 = t_9;
t_15 = (((x_8) < (x_14)) as u8);
if (t_15) != 0 {
r_16 = 0u64;
} else {
r_16 = (x_8).wrapping_sub(x_14);
}
x_17 = r_16;
x_18 = v_3.f_1.clone();
t_19 = __nm_bofu((((v_3.f_3.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_19.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_20 = ((__nm_btos(t_19)) as u64);
t_21 = (((x_18) < (x_20)) as u8);
if (t_21) != 0 {
r_22 = 0u64;
} else {
r_22 = (x_18).wrapping_sub(x_20);
}
x_23 = r_22;
t_24 = (((x_23) < (1u64)) as u8);
if (t_24) != 0 {
r_25 = 1u64;
} else {
r_25 = x_23;
}
x_26 = r_25;
x_27 = v_3.f_0.clone();
x_28 = v_3.f_2.clone();
t_29 = (((x_27) < (x_28)) as u8);
if (t_29) != 0 {
r_30 = 0u64;
} else {
r_30 = (x_27).wrapping_sub(x_28);
}
x_31 = r_30;
x_32 = v_3.f_1.clone();
t_33 = (((x_32) < (1u64)) as u8);
if (t_33) != 0 {
r_34 = 1u64;
} else {
r_34 = x_32;
}
x_35 = r_34;
t_36 = __nm_bofu(((x_31) as u128));
t_37 = __nm_bofu(((x_35) as u128));
if (__nm_beq(t_37.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_38 = __nm_bediv(t_36, t_37);
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_38.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_39 = ((__nm_btos(t_38)) as u64);
{ let __nm_s = v_0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
let mut v_40: Tstrata_kernel_query_plan_Operand;
v_40 = __f0;
r_96 = k_strata_kernel_query_plan_estimate_1c8481f0_u_o2(v_40, v_3, x_17, x_26, x_39);
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
let mut v_61: Arc<Vec<Tstrata_types_Value>>;
v_61 = __f0;
r_96 = k_strata_kernel_query_plan_estimate_1c8481f0_u_o3(v_61, v_3, x_17, x_26);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
r_96 = k_strata_kernel_query_plan_estimate_1c8481f0_u_o4(x_39);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: Big;
t_93 = __nm_bofu(((v_3.f_0) as u128));
t_94 = Big::S(3i64);
if (__nm_beq(t_94.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_95 = __nm_bediv(t_93, t_94);
if (((__nm_blt(t_95.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_95.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_96 = ((__nm_btos(t_95)) as u64);
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
return r_97;
}

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_o2(mut v_40: Tstrata_kernel_query_plan_Operand, mut v_3: Tstrata_kernel_query_plan_FieldStats, mut x_17: u64, mut x_26: u64, mut x_39: u64) -> u64 {
let mut r_60: u64;
let mut r_96: u64;
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
let mut v_41: Tstrata_types_Value;
let mut t_42: Tstd_Option_d8d9c43b;
let mut t_43: Tstd_Option_d8d9c43b;
let mut t_45: u64;
let mut t_46: u64;
let mut r_58: u64;
v_41 = __f0;
t_42 = k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed();
t_43 = t_42;
t_45 = 0u64;
t_46 = (v_3.f_3.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.query_plan.estimate");
let mut t_44: Tstd_Tuple2_41d852a0;
let mut r_51: Tstd_Option_d8d9c43b;
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = v_3.f_3[__nm_ix(t_45)].clone();
{ let __nm_s = t_43.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
let mut x_48: u8;
let mut r_49: Tstd_Option_d8d9c43b;
x_48 = k_strata_types_Value_eq_f48447d0_u(t_44.f_0.clone(), v_41.clone());
if (x_48) != 0 {
r_49 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C1(t_44)) };
} else {
r_49 = k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed();
}
r_51 = r_49;
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
r_51 = t_43;
}
_ => {
__nm_trap();
}
}
}
t_43 = r_51;
t_45 = (t_45).wrapping_add(1u64);
}
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d8d9c43b::C0 => {
let mut x_52: u64;
let mut x_53: u64;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Big;
x_52 = x_17;
x_53 = x_26;
t_54 = __nm_bofu(((x_52) as u128));
t_55 = __nm_bofu(((x_53) as u128));
if (__nm_beq(t_55.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_56 = __nm_bediv(t_54, t_55);
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_58 = ((__nm_btos(t_56)) as u64);
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
let mut v_57: Tstd_Tuple2_41d852a0;
v_57 = __f0;
r_58 = v_57.f_1;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
_ => {
r_60 = x_39;
}
}
}
r_96 = r_60;
return r_96;
}

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_o3(mut v_61: Arc<Vec<Tstrata_types_Value>>, mut v_3: Tstrata_kernel_query_plan_FieldStats, mut x_17: u64, mut x_26: u64) -> u64 {
let mut t_62: u64;
let mut t_64: u64;
let mut t_65: u64;
let mut r_96: u64;
t_62 = 0u64;
t_64 = 0u64;
t_65 = (v_61.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.query_plan.estimate");
let mut t_63: Tstrata_types_Value;
let mut t_67: Tstd_Option_d8d9c43b;
let mut t_68: Tstd_Option_d8d9c43b;
let mut t_70: u64;
let mut t_71: u64;
let mut r_83: u64;
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = v_61[__nm_ix(t_64)].clone();
t_67 = k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed();
t_68 = t_67;
t_70 = 0u64;
t_71 = (v_3.f_3.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.query_plan.estimate");
let mut t_69: Tstd_Tuple2_41d852a0;
let mut r_76: Tstd_Option_d8d9c43b;
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = v_3.f_3[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
let mut x_73: u8;
let mut r_74: Tstd_Option_d8d9c43b;
x_73 = k_strata_types_Value_eq_f48447d0_u(t_69.f_0.clone(), t_63.clone());
if (x_73) != 0 {
r_74 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C1(t_69)) };
} else {
r_74 = k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed();
}
r_76 = r_74;
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
r_76 = t_68;
}
_ => {
__nm_trap();
}
}
}
t_68 = r_76;
t_70 = (t_70).wrapping_add(1u64);
}
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d8d9c43b::C0 => {
let mut x_77: u64;
let mut x_78: u64;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
x_77 = x_17;
x_78 = x_26;
t_79 = __nm_bofu(((x_77) as u128));
t_80 = __nm_bofu(((x_78) as u128));
if (__nm_beq(t_80.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_81 = __nm_bediv(t_79, t_80);
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_81.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_83 = ((__nm_btos(t_81)) as u64);
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
let mut v_82: Tstd_Tuple2_41d852a0;
v_82 = __f0;
r_83 = v_82.f_1;
}
_ => {
__nm_trap();
}
}
}
t_62 = (t_62).wrapping_add(r_83);
t_64 = (t_64).wrapping_add(1u64);
}
r_96 = t_62;
return r_96;
}

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_o4(mut x_39: u64) -> u64 {
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: Big;
let mut r_96: u64;
t_85 = __nm_bofu(((x_39) as u128));
t_86 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_87 = Big::S(4i64);
if (__nm_beq(t_87.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_88 = __nm_bediv(t_86, t_87);
t_89 = __nm_bmul(t_85, t_88);
t_90 = k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd();
t_91 = k_std_int_min_dc475d91_u(t_89, t_90);
if (((__nm_blt(t_91.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_91.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_96 = ((__nm_btos(t_91)) as u64);
return r_96;
}

pub fn k_strata_kernel_query_plan_exactly_bd4f468e(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb {
let mut t_0: Tstrata_types_IndexBound;
let mut t_1: Tstrata_types_IndexBound;
t_0 = Tstrata_types_IndexBound { f_0: a0.clone(), f_1: 1u8 };
t_1 = Tstrata_types_IndexBound { f_0: a0, f_1: 1u8 };
return Tstd_Tuple2_eb5678cb { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_Principal, mut a3: Tstd_Option_bb81b09c) -> Tstrata_types_Result_31667ca4 {
let mut t_0: Tstrata_types_Principal;
let mut t_1: u8;
let mut t_2: u8;
let mut r_60: Tstrata_types_Result_31667ca4;
t_0 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k33626319();
t_1 = k_strata_types_Principal_eq_daf11ec5_u(a2, t_0);
t_2 = ((t_1) ^ (1u8));
if (t_2) != 0 {
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_DomainError;
t_3 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k3f92cecd();
t_4 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kb15c2a48();
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_4);
r_60 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C1(t_5)) };
} else {
let mut r_59: Tstrata_types_Result_31667ca4;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
t_6 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kd2f5d346();
t_7 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_ke9dfb172();
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_7);
r_59 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_9: Tstrata_types_TenantState;
let mut x_10: Tstrata_types_TenantSchema;
let mut t_11: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_deb6976a;
let mut r_58: Tstrata_types_Result_31667ca4;
v_9 = __f0.clone();
x_10 = v_9.f_5;
t_11 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_44a7418e_u(t_11, x_10.f_8.clone(), a1.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_13: Tstrata_types_ErrorKind;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_DomainError;
t_13 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k17b41cb3();
t_14 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k627a4393();
t_15 = __nm_cat(t_14, &*{a1.f_0});
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_13, t_15);
r_58 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C1(t_16)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_17: Tstrata_types_QueryDef;
let mut r_19: Tstrata_kernel_query_plan_TypeStats;
let mut x_20: Tstrata_kernel_query_plan_TypeStats;
let mut x_21: Tstrata_kernel_query_plan_QueryPlan;
let mut t_22: Tstrata_kernel_query_plan_TypeStats;
let mut t_23: Tstd_Option_bb81b09c;
let mut x_24: Tstrata_kernel_query_plan_QueryPlan;
let mut t_25: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut t_31: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_kernel_query_plan_ExplainedPlan>;
let mut t_32: Arc<Vec<Tstrata_kernel_query_plan_ExplainedPlan>>;
let mut t_33: u64;
let mut t_34: u64;
let mut x_36: Arc<Vec<Tstrata_kernel_query_plan_ExplainedPlan>>;
let mut t_37: Arc<String>;
let mut t_38: u64;
let mut t_39: Tstrata_kernel_query_plan_ExplainedPlan;
let mut t_40: Arc<String>;
let mut r_43: Tstd_Option_ac72a09a;
let mut t_44: u8;
let mut r_46: Tstd_Option_ac72a09a;
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstd_Tuple2_2d8b0419>;
let mut t_52: Arc<Vec<Tstd_Tuple2_2d8b0419>>;
let mut t_53: u64;
let mut t_54: u64;
let mut t_56: Tstd_Map_5e115935;
let mut t_57: Tstrata_kernel_query_plan_Explain;
v_17 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bb81b09c::C0 => {
r_19 = k_strata_kernel_query_plan_query_stats_9b6602b8_u(a0, v_17.clone());
}
__nm_Tstd_Option_bb81b09c::C1(__f0) => {
let mut v_18: Tstrata_kernel_query_plan_TypeStats;
v_18 = __f0;
r_19 = k_strata_kernel_query_plan_for_query_ada696e4_u(x_10.clone(), v_17.clone(), v_18);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
x_21 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_10.clone(), v_17.clone());
t_22 = Tstrata_kernel_query_plan_TypeStats { f_0: x_20.f_0.clone(), f_1: x_20.f_1.clone() };
t_23 = Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C1(t_22)) };
x_24 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_10.clone(), v_17.clone(), t_23);
t_25 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u(x_10.clone(), v_17.clone());
t_31 = { let __c0 = x_20.f_1.clone(); let __c1 = x_20.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> Tstrata_kernel_query_plan_ExplainedPlan { k_strata_kernel_query_plan_explain_query_6f15d3a1_u_l_26(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_kernel_query_plan_ExplainedPlan>) };
t_32 = Arc::new(Vec::<Tstrata_kernel_query_plan_ExplainedPlan>::new());
t_33 = 0u64;
t_34 = (t_25.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.query_plan.explain_query");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
{ let __v = (&*(t_31.clone()))(t_25[__nm_ix(t_33)].clone()); __nm_push("strata.kernel.query_plan.explain_query", &mut t_32, __v); }
t_33 = (t_33).wrapping_add(1u64);
}
x_36 = t_32;
t_37 = k_strata_kernel_query_plan_describe_e06a09b4(x_24.clone());
t_38 = k_strata_kernel_query_plan_estimate_1c8481f0_u(x_24, x_20.f_1.clone(), x_20.f_0);
t_39 = Tstrata_kernel_query_plan_ExplainedPlan { f_0: t_37, f_1: t_38 };
t_40 = k_strata_kernel_query_plan_describe_e06a09b4(x_21.clone());
{ let __nm_s = x_21.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_42)) };
}
_ => {
r_43 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kf807d88c();
}
}
}
t_44 = k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(x_21);
if (t_44) != 0 {
let mut t_45: Arc<String>;
t_45 = k_strata_kernel_query_plan_plan_hint_8300d443_u(x_10, v_17);
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_45)) };
} else {
r_46 = k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kf807d88c();
}
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_std_map_entries_192c32de(x_20.f_1);
t_51 = { (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> Tstd_Tuple2_2d8b0419 { k_strata_kernel_query_plan_explain_query_6f15d3a1_u_l_49(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstd_Tuple2_2d8b0419>) };
t_52 = Arc::new(Vec::<Tstd_Tuple2_2d8b0419>::new());
t_53 = 0u64;
t_54 = (t_48.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.query_plan.explain_query");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
{ let __v = (&*(t_51.clone()))(t_48[__nm_ix(t_53)].clone()); __nm_push("strata.kernel.query_plan.explain_query", &mut t_52, __v); }
t_53 = (t_53).wrapping_add(1u64);
}
t_56 = k_std_map_of_entries_a4abe3f3_u(t_47, t_52);
t_57 = Tstrata_kernel_query_plan_Explain { f_0: a1.f_0, f_1: t_39, f_2: t_40, f_3: x_36, f_4: r_43, f_5: r_46, f_6: t_56 };
r_58 = Tstrata_types_Result_31667ca4 { v: Arc::new(__nm_Tstrata_types_Result_31667ca4::C0(t_57)) };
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
return r_60;
}

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k17b41cb3__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k17b41cb3() -> Tstrata_types_ErrorKind { __nm_konst(1334708539722201759u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k17b41cb3", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k17b41cb3__nm_init) }

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k33626319__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k33626319() -> Tstrata_types_Principal { __nm_konst(11451562633150594425u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k33626319", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k33626319__nm_init) }

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k3f92cecd__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k3f92cecd() -> Tstrata_types_ErrorKind { __nm_konst(1626748823207785274u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k3f92cecd", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k3f92cecd__nm_init) }

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k627a4393__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k627a4393() -> Arc<String> { __nm_konst(1563503070237972996u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k627a4393", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_k627a4393__nm_init) }

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kb15c2a48__nm_init() -> Arc<String> {
return Arc::new(String::from("explain-query is served to the system principal only"));
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kb15c2a48() -> Arc<String> { __nm_konst(11554755777567479775u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kb15c2a48", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kb15c2a48__nm_init) }

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kd2f5d346__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kd2f5d346() -> Tstrata_types_ErrorKind { __nm_konst(7719754463560241364u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kd2f5d346", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kd2f5d346__nm_init) }

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_ke9dfb172__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_ke9dfb172() -> Arc<String> { __nm_konst(8979732948116621818u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_ke9dfb172", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_ke9dfb172__nm_init) }

fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kf807d88c__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kf807d88c() -> Tstd_Option_ac72a09a { __nm_konst(6007818543049017513u64, "k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kf807d88c", k_strata_kernel_query_plan_explain_query_6f15d3a1_u_kf807d88c__nm_init) }

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_l_26(mut cp_28: Tstd_Map_1853843c, mut cp_29: u64, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> Tstrata_kernel_query_plan_ExplainedPlan {
let mut t_27: Arc<String>;
let mut t_30: u64;
t_27 = k_strata_kernel_query_plan_describe_e06a09b4(a0.clone());
t_30 = k_strata_kernel_query_plan_estimate_1c8481f0_u(a0, cp_28, cp_29);
return Tstrata_kernel_query_plan_ExplainedPlan { f_0: t_27, f_1: t_30 };
}

pub fn k_strata_kernel_query_plan_explain_query_6f15d3a1_u_l_49(mut a0: Tstd_Tuple2_c9bbe0e9) -> Tstd_Tuple2_2d8b0419 {
let mut t_50: Arc<String>;
t_50 = a0.f_0.f_0;
return Tstd_Tuple2_2d8b0419 { f_0: t_50, f_1: a0.f_1 };
}

pub fn k_strata_kernel_query_plan_field_stats_0de41159_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId) -> Tstrata_kernel_query_plan_FieldStats {
let mut t_0: Tstd_Map_035f244f;
let mut t_1: Tstd_Tuple3_656dcb33;
let mut t_2: Tstd_Tuple3_656dcb33;
let mut t_4: u64;
let mut t_5: u64;
let mut t_29: Big;
let mut t_30: u64;
let mut t_31: Arc<Vec<Tstd_Tuple2_761eea02>>;
t_0 = k_std_map_empty_0d60471a();
t_1 = Tstd_Tuple3_656dcb33 { f_0: t_0, f_1: 0u64, f_2: 0u64 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.query_plan.field_stats");
let mut t_3: Tstrata_types_Record;
let mut x_7: Tstd_Map_53439446;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_c822ccc5;
let mut x_10: Tstd_Option_1153bb03;
let mut r_28: Tstd_Tuple3_656dcb33;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
x_7 = t_3.f_6;
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_3d9cea3a_u(t_8, x_7, a1.clone());
x_10 = k_strata_kernel_query_plan_stat_values_b29b66d2(t_9);
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1153bb03::C0 => {
let mut t_11: u64;
t_11 = (t_2.f_1).wrapping_add(1u64);
r_28 = Tstd_Tuple3_656dcb33 { f_0: t_2.f_0, f_1: t_11, f_2: t_2.f_2 };
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
let mut v_12: Arc<Vec<Tstrata_types_Value>>;
let mut t_13: Tstd_Map_035f244f;
let mut t_15: u64;
let mut t_16: u64;
let mut x_25: Tstd_Map_035f244f;
let mut t_26: u64;
let mut t_27: u64;
v_12 = __f0;
t_13 = t_2.f_0;
t_15 = 0u64;
t_16 = (v_12.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.query_plan.field_stats");
let mut t_14: Tstrata_types_Value;
let mut t_18: Tstd_Option_ac72a09a;
let mut r_24: Tstd_Map_035f244f;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = v_12[__nm_ix(t_15)].clone();
t_18 = k_strata_kernel_query_plan_stat_key_19fbfc22(t_14);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_24 = t_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: u64;
let mut t_23: u64;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_or_49313b25_u(t_21, t_13.clone(), v_19.clone(), 0u64);
t_23 = (t_22).wrapping_add(1u64);
r_24 = k_std_map_insert_3344fe7b_u(t_20, t_13, v_19, t_23);
}
_ => {
__nm_trap();
}
}
}
t_13 = r_24;
t_15 = (t_15).wrapping_add(1u64);
}
x_25 = t_13;
t_26 = (t_2.f_1).wrapping_add(1u64);
t_27 = (t_2.f_2).wrapping_add(1u64);
r_28 = Tstd_Tuple3_656dcb33 { f_0: x_25, f_1: t_26, f_2: t_27 };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_28;
t_4 = (t_4).wrapping_add(1u64);
}
t_29 = k_std_map_size_588b5c4f(t_2.f_0.clone());
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.field_stats", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_30 = ((__nm_btos(t_29)) as u64);
t_31 = k_std_map_entries_89fe5832(t_2.f_0);
return k_strata_kernel_query_plan_field_stats_of_7a6356cc_u(t_2.f_1, t_2.f_2, t_30, t_31);
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: Arc<Vec<Tstd_Tuple2_761eea02>>) -> Tstrata_kernel_query_plan_FieldStats {
let mut t_5: Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering>>;
let mut x_6: Arc<Vec<Tstd_Tuple2_761eea02>>;
let mut x_7: Big;
let mut x_8: Big;
let mut t_9: u8;
let mut r_10: Big;
let mut x_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut x_14: Arc<Vec<Tstd_Tuple2_761eea02>>;
let mut t_15: Arc<Vec<Tstd_Tuple2_41d852a0>>;
let mut t_16: Arc<Vec<Tstd_Tuple2_41d852a0>>;
let mut t_18: u64;
let mut t_19: u64;
let mut x_30: Arc<Vec<Tstd_Tuple2_41d852a0>>;
let mut t_31: u8;
let mut r_32: u64;
let mut x_33: u64;
t_5 = { (Arc::new(move |_a0: Tstd_Tuple2_761eea02| -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering> { k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_l_0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering>>) };
x_6 = k_std_array_sort_33e283ad_u(t_5, a3);
x_7 = __nm_bofu((((x_6.len() as u64)) as u128));
x_8 = k_strata_kernel_query_plan_COMMON_VALUES_a89507dc(0u8);
t_9 = __nm_blt(x_7.clone(), x_8.clone());
if (t_9) != 0 {
r_10 = x_7;
} else {
r_10 = x_8;
}
x_11 = r_10;
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(x_11.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_12.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_12.clone()), x_11.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.field_stats_of", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_14 = __nm_arr_slice("strata.kernel.query_plan.field_stats_of", x_6, ((__nm_btos(t_12)) as u64), ((__nm_btos(x_11)) as u64));
t_15 = k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k2311ea0a();
t_16 = t_15;
t_18 = 0u64;
t_19 = (x_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.query_plan.field_stats_of");
let mut t_17: Tstd_Tuple2_761eea02;
let mut t_21: Tstrata_types_Result_9fb7268b;
let mut r_29: Arc<Vec<Tstd_Tuple2_41d852a0>>;
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = x_14[__nm_ix(t_18)].clone();
t_21 = k_strata_kernel_json_from_str_23ac16b2(t_17.f_0);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
let mut v_22: Tstrata_types_Json;
let mut t_23: Tstrata_types_Result_fb6d630f;
let mut r_27: Arc<Vec<Tstd_Tuple2_41d852a0>>;
v_22 = __f0;
t_23 = k_strata_kernel_json_de_types_Value_ac36a9ea(v_22);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_24: Tstrata_types_Value;
let mut t_25: Tstd_Tuple2_41d852a0;
v_24 = __f0;
t_25 = Tstd_Tuple2_41d852a0 { f_0: v_24, f_1: t_17.f_1 };
r_27 = { let mut __t = t_16; let __v = t_25; __nm_push("strata.kernel.query_plan.field_stats_of", &mut __t, __v); __t };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
r_27 = t_16;
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
r_29 = t_16;
}
_ => {
__nm_trap();
}
}
}
t_16 = r_29;
t_18 = (t_18).wrapping_add(1u64);
}
x_30 = t_16;
t_31 = (((a0) < (a1)) as u8);
if (t_31) != 0 {
r_32 = 0u64;
} else {
r_32 = (a0).wrapping_sub(a1);
}
x_33 = r_32;
return Tstrata_kernel_query_plan_FieldStats { f_0: a0, f_1: a2, f_2: x_33, f_3: x_30 };
}

fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k118873a8__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k118873a8() -> Tstd_Ordering { __nm_konst(10940840174938980873u64, "k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k118873a8", k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k118873a8__nm_init) }

fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k2311ea0a__nm_init() -> Arc<Vec<Tstd_Tuple2_41d852a0>> {
return Arc::new(Vec::<Tstd_Tuple2_41d852a0>::new());
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k2311ea0a() -> Arc<Vec<Tstd_Tuple2_41d852a0>> { __nm_konst(10708023512581875354u64, "k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k2311ea0a", k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k2311ea0a__nm_init) }

fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_ka4f95bf4__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_ka4f95bf4() -> Tstd_Ordering { __nm_konst(862906269970497242u64, "k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_ka4f95bf4", k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_ka4f95bf4__nm_init) }

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_l_0(mut a0: Tstd_Tuple2_761eea02) -> Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_761eea02| -> Tstd_Ordering { k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_761eea02) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_l_1(mut cp_2: Tstd_Tuple2_761eea02, mut a0: Tstd_Tuple2_761eea02) -> Tstd_Ordering {
let mut t_3: Tstd_Ordering;
let mut r_4: Tstd_Ordering;
t_3 = k_std_cmp_u64_e16f91d7_u(a0.f_1, cp_2.f_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_4 = k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_k118873a8();
}
__nm_Tstd_Ordering::C1 => {
r_4 = k_std_cmp_str_ffdd67d4_u(cp_2.f_0, a0.f_0);
}
__nm_Tstd_Ordering::C2 => {
r_4 = k_strata_kernel_query_plan_field_stats_of_7a6356cc_u_ka4f95bf4();
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_query_plan_for_query_ada696e4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_kernel_query_plan_TypeStats) -> Tstrata_kernel_query_plan_TypeStats {
let mut x_0: Tstrata_types_ObjectTypeId;
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_c840c1c2;
let mut r_17: Tstrata_kernel_query_plan_TypeStats;
x_0 = a1.f_1;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, a0.f_1, x_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_3: Tstd_Map_1853843c;
t_3 = k_std_map_empty_c746780d();
r_17 = Tstrata_kernel_query_plan_TypeStats { f_0: 0u64, f_1: t_3 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_4: Tstrata_types_ObjectTypeDef;
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>;
let mut t_14: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_15: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_16: Tstd_Map_1853843c;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = { let __c0 = v_4; (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> u8 { k_strata_kernel_query_plan_for_query_ada696e4_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>) };
t_14 = k_std_map_entries_192c32de(a2.f_1);
t_15 = k_std_array_filter_59a5e8fa_u(t_13, t_14);
t_16 = k_std_map_of_entries_b7e26fff_u(t_5, t_15);
r_17 = Tstrata_kernel_query_plan_TypeStats { f_0: a2.f_0, f_1: t_16 };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_query_plan_for_query_ada696e4_u_l_6(mut cp_7: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Tuple2_c9bbe0e9) -> u8 {
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_Result_567d44e7;
let mut r_12: u8;
t_8 = a0.f_0.f_0;
t_9 = k_strata_kernel_query_plan_indexable_e8945287_u(cp_7, t_8);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
r_12 = 1u8;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_query_plan_index_cmp_21965ad2_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_RecordId, mut a2: Tstrata_types_Value, mut a3: Tstrata_types_RecordId, mut a4: u8) -> Tstd_Ordering {
let mut x_0: Tstd_Ordering;
let mut r_2: Tstd_Ordering;
let mut x_3: Tstd_Ordering;
let mut r_4: Tstd_Ordering;
x_0 = k_strata_types_Value_cmp_bb1e0072_u(a0, a2);
if (a4) != 0 {
let mut r_1: Tstd_Ordering;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1b3b49cd();
}
__nm_Tstd_Ordering::C1 => {
r_1 = k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1505ee1d();
}
__nm_Tstd_Ordering::C2 => {
r_1 = k_strata_kernel_query_plan_index_cmp_21965ad2_u_kfae527bf();
}
_ => {
__nm_trap();
}
}
}
r_2 = r_1;
} else {
r_2 = x_0;
}
x_3 = r_2;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Ordering::C1 => {
r_4 = k_strata_types_RecordId_cmp_56318dd7_u(a1, a3);
}
_ => {
r_4 = x_3;
}
}
}
return r_4;
}

fn k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1505ee1d__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1505ee1d() -> Tstd_Ordering { __nm_konst(14362704703202179858u64, "k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1505ee1d", k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1505ee1d__nm_init) }

fn k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1b3b49cd__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1b3b49cd() -> Tstd_Ordering { __nm_konst(14770260116474906054u64, "k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1b3b49cd", k_strata_kernel_query_plan_index_cmp_21965ad2_u_k1b3b49cd__nm_init) }

fn k_strata_kernel_query_plan_index_cmp_21965ad2_u_kfae527bf__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_query_plan_index_cmp_21965ad2_u_kfae527bf() -> Tstd_Ordering { __nm_konst(12652249087923678826u64, "k_strata_kernel_query_plan_index_cmp_21965ad2_u_kfae527bf", k_strata_kernel_query_plan_index_cmp_21965ad2_u_kfae527bf__nm_init) }

pub fn k_strata_kernel_query_plan_index_need_2cca5f07_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstrata_types_IndexBound, mut a3: Tstrata_types_IndexBound, mut a4: Tstd_Option_7793767e) -> Tstrata_types_StateNeed {
let mut r_8: Tstrata_types_StateNeed;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_5: Arc<String>;
let mut v_6: u8;
let mut t_7: u32;
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C7(a0.f_1, a1.f_0, a2.f_0, v_5, v_6, a4, t_7)) };
}
_ => {
let mut t_0: u8;
let mut t_1: u32;
t_0 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(a1.f_2);
t_1 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(a0.f_1, a1.f_0, a2, a3, t_0, a4, t_1)) };
}
}
}
return r_8;
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId, mut a2: Tstrata_types_IndexBound, mut a3: Tstrata_types_IndexBound, mut a4: u8, mut a5: Tstd_Option_7793767e, mut a6: u32) -> Arc<Vec<Tstrata_types_Record>> {
let mut t_13: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut x_14: Arc<Vec<Tstrata_types_Record>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>;
let mut x_25: Arc<Vec<Tstrata_types_Record>>;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
t_13 = { let __c0 = a1.clone(); let __c1 = a2; let __c2 = a3; let __c3 = a5; let __c4 = a4; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_14 = k_std_array_filter_7cea53a3_u(t_13, a0);
t_24 = { let __c0 = a1; let __c1 = a4; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_15(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
x_25 = k_std_array_sort_35bf9234_u(t_24, x_14);
t_26 = Big::S(0i64);
t_27 = __nm_bofu(((a6) as u128));
t_28 = __nm_bofu((((x_25.len() as u64)) as u128));
t_29 = k_std_int_min_dc475d91_u(t_27, t_28);
t_30 = __nm_bofu((((x_25.len() as u64)) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_30.clone(), t_26.clone()), t_29.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.index_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
return __nm_arr_slice("strata.kernel.query_plan.index_page", x_25, ((__nm_btos(t_26)) as u64), ((__nm_btos(t_29)) as u64));
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(mut cp_1: Tstrata_types_FieldId, mut cp_4: Tstrata_types_IndexBound, mut cp_5: Tstrata_types_IndexBound, mut cp_7: Tstd_Option_7793767e, mut cp_9: u8, mut a0: Tstrata_types_Record) -> u8 {
let mut x_2: Tstrata_types_Value;
let mut t_3: u8;
let mut r_12: u8;
x_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), cp_1);
t_3 = k_strata_kernel_query_plan_scalar_669f4979(x_2.clone());
if (t_3) != 0 {
let mut t_6: u8;
let mut r_11: u8;
t_6 = k_strata_kernel_query_plan_within_a5d8d58c_u(x_2.clone(), cp_4, cp_5);
if (t_6) != 0 {
let mut r_10: u8;
{ let __nm_s = cp_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_10 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_8: Tstrata_types_IndexPosition;
v_8 = __f0;
r_10 = k_strata_kernel_query_plan_is_after_e127fd68_u(x_2, a0.f_0, v_8, cp_9);
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
} else {
r_11 = 0u8;
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_15(mut cp_22: Tstrata_types_FieldId, mut cp_23: u8, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_22; let __c2 = cp_23; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_16(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_16(mut cp_17: Tstrata_types_Record, mut cp_18: Tstrata_types_FieldId, mut cp_21: u8, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
let mut t_19: Tstrata_types_Value;
let mut t_20: Tstrata_types_Value;
t_19 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_17.clone(), cp_18.clone());
t_20 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), cp_18);
return k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_19, cp_17.f_0, t_20, a0.f_0, cp_21);
}

pub fn k_strata_kernel_query_plan_index_pairs_48406927(mut a0: Tstrata_types_TenantSchema) -> Tstd_Set_79a5675e {
let mut x_0: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>;
let mut t_2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_3: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_5: u64;
let mut t_6: u64;
let mut t_19: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_20: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
let mut t_22: u64;
let mut t_23: u64;
let mut t_50: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
x_0 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_query_plan_IndexPair| -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering> { k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8(_a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_query_plan_index_pairs_48406927_kfb66e685();
t_3 = t_2;
t_5 = 0u64;
t_6 = (x_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.query_plan.index_pairs");
let mut t_4: Tstrata_types_QueryDef;
let mut r_18: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = x_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_4.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
let mut x_8: Tstrata_kernel_query_plan_QueryPlan;
let mut r_16: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
x_8 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_4.clone());
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_9: Tstrata_kernel_query_plan_IndexPlan;
let mut r_14: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
v_9 = __f0;
{ let __nm_s = v_9.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_11: Arc<String>;
let mut t_13: Tstrata_kernel_query_plan_IndexPair;
v_11 = __f0;
t_13 = Tstrata_kernel_query_plan_IndexPair { f_0: t_4.f_1, f_1: v_9.f_0, f_2: v_11 };
r_14 = { let mut __t = t_3; let __v = t_13; __nm_push("strata.kernel.query_plan.index_pairs", &mut __t, __v); __t };
}
_ => {
r_14 = t_3;
}
}
}
r_16 = r_14;
}
_ => {
r_16 = t_3;
}
}
}
r_18 = r_16;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
r_18 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_18;
t_5 = (t_5).wrapping_add(1u64);
}
t_19 = k_strata_kernel_query_plan_index_pairs_48406927_kfb66e685();
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_0.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.query_plan.index_pairs");
let mut t_21: Tstrata_types_QueryDef;
let mut r_49: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_0[__nm_ix(t_22)].clone();
{ let __nm_s = t_21.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_49 = t_20;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
let mut v_25: Tstrata_types_TreeDef;
let mut x_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_44: u8;
let mut r_48: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>;
v_25 = __f0;
x_26 = k_std_str_char_len_96e96389(v_25.f_0.clone());
t_27 = Big::S(1i64);
t_28 = __nm_blt(x_26.clone(), t_27);
if (t_28) != 0 {
r_44 = 0u8;
} else {
let mut t_29: Big;
let mut t_30: u8;
let mut r_43: u8;
t_29 = Big::S(64i64);
t_30 = __nm_blt(t_29, x_26);
if (t_30) != 0 {
r_43 = 0u8;
} else {
let mut t_31: Big;
let mut t_32: u32;
let mut t_33: u8;
let mut r_42: u8;
t_31 = Big::S(0i64);
t_32 = k_std_str_char_at_1cb2f1fd_u(v_25.f_0.clone(), t_31);
t_33 = k_std_char_is_ascii_lower_bf9a6c9e(t_32);
if (t_33) != 0 {
let mut t_41: Arc<dyn Fn(u32) -> u8>;
t_41 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_query_plan_index_pairs_48406927_l_34(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_42 = k_std_str_all_chars_2cab6ee1_u(v_25.f_0.clone(), t_41);
} else {
r_42 = 0u8;
}
r_43 = r_42;
}
r_44 = r_43;
}
if (r_44) != 0 {
let mut t_45: Tstrata_types_FieldId;
let mut t_46: Arc<String>;
let mut t_47: Tstrata_kernel_query_plan_IndexPair;
t_45 = Tstrata_types_FieldId { f_0: v_25.f_0 };
t_46 = k_strata_kernel_query_plan_index_pairs_48406927_kb018e0ad();
t_47 = Tstrata_kernel_query_plan_IndexPair { f_0: t_21.f_1, f_1: t_45, f_2: t_46 };
r_48 = { let mut __t = t_20; let __v = t_47; __nm_push("strata.kernel.query_plan.index_pairs", &mut __t, __v); __t };
} else {
r_48 = t_20;
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_49;
t_22 = (t_22).wrapping_add(1u64);
}
t_50 = k_std_array_concat_8b327ee1_u(t_3, t_20);
return k_std_set_of_array_b6f5ea9a_u(t_1, t_50);
}

fn k_strata_kernel_query_plan_index_pairs_48406927_kb018e0ad__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_query_plan_index_pairs_48406927_kb018e0ad() -> Arc<String> { __nm_konst(15406384627793790840u64, "k_strata_kernel_query_plan_index_pairs_48406927_kb018e0ad", k_strata_kernel_query_plan_index_pairs_48406927_kb018e0ad__nm_init) }

fn k_strata_kernel_query_plan_index_pairs_48406927_kfb66e685__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_IndexPair>::new());
}

pub fn k_strata_kernel_query_plan_index_pairs_48406927_kfb66e685() -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> { __nm_konst(2248054989374255882u64, "k_strata_kernel_query_plan_index_pairs_48406927_kfb66e685", k_strata_kernel_query_plan_index_pairs_48406927_kfb66e685__nm_init) }

pub fn k_strata_kernel_query_plan_index_pairs_48406927_l_34(mut a0: u32) -> u8 {
let mut t_35: u8;
let mut r_40: u8;
t_35 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_35) != 0 {
r_40 = 1u8;
} else {
let mut t_36: u8;
let mut r_39: u8;
t_36 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_36) != 0 {
r_39 = 1u8;
} else {
let mut t_37: Big;
let mut t_38: Big;
t_37 = k_std_char_code_b1b749bb(a0);
t_38 = Big::S(95i64);
r_39 = __nm_beq(t_37, t_38);
}
r_40 = r_39;
}
return r_40;
}

pub fn k_strata_kernel_query_plan_is_after_e127fd68_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_RecordId, mut a2: Tstrata_types_IndexPosition, mut a3: u8) -> u8 {
let mut x_0: Tstd_Ordering;
let mut t_1: Tstd_Ordering;
x_0 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(a0, a1, a2.f_0, a2.f_1, a3);
t_1 = k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744();
return k_std_Ordering_eq_f93106f1_u(x_0, t_1);
}

fn k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744() -> Tstd_Ordering { __nm_konst(4378387292882180003u64, "k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744", k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744__nm_init) }

pub fn k_strata_kernel_query_plan_list_streams_b3851882(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Tstrata_kernel_query_plan_Resolved {
let mut t_13: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut x_14: u8;
let mut r_35: Tstrata_kernel_query_plan_Resolved;
t_13 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_list_streams_b3851882_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_14 = k_std_array_any_8ead2542_u(t_13, a0.clone());
if (x_14) != 0 {
r_35 = k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b();
} else {
let mut t_17: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut x_18: Arc<Vec<Tstrata_types_Value>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut x_20: Tstd_Set_254f2e53;
let mut x_21: Big;
let mut t_22: Big;
let mut t_23: u8;
let mut r_34: Tstrata_kernel_query_plan_Resolved;
t_17 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_list_streams_b3851882_l_15(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_18 = k_std_array_filter_f017a75d_u(t_17, a0);
t_19 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_20 = k_std_set_of_array_d383da05_u(t_19, x_18);
x_21 = k_std_set_size_94ca06e5(x_20.clone());
t_22 = Big::S(0i64);
t_23 = __nm_beq(x_21.clone(), t_22);
if (t_23) != 0 {
r_34 = k_strata_kernel_query_plan_list_streams_b3851882_kd4172722();
} else {
let mut t_24: Big;
let mut t_25: u8;
let mut r_33: Tstrata_kernel_query_plan_Resolved;
t_24 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_25 = __nm_blt(t_24, x_21);
if (t_25) != 0 {
r_33 = k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b();
} else {
let mut t_26: Arc<Vec<Tstrata_types_Value>>;
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb>;
let mut t_29: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_30: u64;
let mut t_31: u64;
t_26 = k_std_set_elements_3363022d(x_20);
t_28 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Tuple2_eb5678cb { k_strata_kernel_query_plan_list_streams_b3851882_l_27(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb>) };
t_29 = Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.query_plan.list_streams");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
{ let __v = (&*(t_28.clone()))(t_26[__nm_ix(t_30)].clone()); __nm_push("strata.kernel.query_plan.list_streams", &mut t_29, __v); }
t_30 = (t_30).wrapping_add(1u64);
}
r_33 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_29)) };
}
r_34 = r_33;
}
r_35 = r_34;
}
return r_35;
}

fn k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b__nm_init() -> Tstrata_kernel_query_plan_Resolved {
return Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b() -> Tstrata_kernel_query_plan_Resolved { __nm_konst(13175271992399269261u64, "k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b", k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b__nm_init) }

fn k_strata_kernel_query_plan_list_streams_b3851882_kd4172722__nm_init() -> Tstrata_kernel_query_plan_Resolved {
return Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882_kd4172722() -> Tstrata_kernel_query_plan_Resolved { __nm_konst(5100145308197960511u64, "k_strata_kernel_query_plan_list_streams_b3851882_kd4172722", k_strata_kernel_query_plan_list_streams_b3851882_kd4172722__nm_init) }

pub fn k_strata_kernel_query_plan_list_streams_b3851882_l_0(mut a0: Tstrata_types_Value) -> u8 {
let mut r_12: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_12 = 1u8;
}
_ => {
let mut t_2: u8;
t_2 = k_strata_kernel_query_plan_keyable_0352fa7a(a0);
r_12 = ((t_2) ^ (1u8));
}
}
}
return r_12;
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882_l_15(mut a0: Tstrata_types_Value) -> u8 {
let mut t_16: u8;
t_16 = k_strata_kernel_types_Value_is_null_1f043704(a0);
return ((t_16) ^ (1u8));
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882_l_27(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb {
return k_strata_kernel_query_plan_exactly_bd4f468e(a0);
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstrata_types_Result_3de91a2c;
let mut r_138: Arc<Vec<Tstrata_types_StateNeed>>;
t_0 = k_strata_kernel_query_plan_page_size_57a74bdd_u(a1.clone(), a3);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
r_138 = k_strata_kernel_query_plan_named_needs_74e94e94_u_o0(a0, a1, a5, a4, a2);
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
r_138 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
_ => {
__nm_trap();
}
}
}
return r_138;
}

fn k_strata_kernel_query_plan_named_needs_74e94e94_u_ka14a516a__nm_init() -> Tstd_Option_661ee55f {
return Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C0) };
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_ka14a516a() -> Tstd_Option_661ee55f { __nm_konst(3767386554241403012u64, "k_strata_kernel_query_plan_named_needs_74e94e94_u_ka14a516a", k_strata_kernel_query_plan_named_needs_74e94e94_u_ka14a516a__nm_init) }

fn k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(3953160546422339048u64, "k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec", k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec__nm_init) }

fn k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d() -> Tstd_Option_9c2dd50d { __nm_konst(415546384155105822u64, "k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d", k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d__nm_init) }

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_l_33(mut cp_34: Tstrata_types_QueryDef, mut cp_35: Tstrata_kernel_query_plan_IndexPlan, mut cp_36: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed {
let mut t_37: Tstd_Option_7793767e;
t_37 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_36, a0.f_0.clone());
return k_strata_kernel_query_plan_index_need_2cca5f07_u(cp_34, cp_35, a0.f_0, a0.f_1, t_37);
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_l_62(mut cp_63: Tstrata_types_QueryDef, mut cp_64: Tstrata_kernel_query_plan_IndexPlan, mut cp_65: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed {
let mut t_66: Tstd_Option_7793767e;
t_66 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_65, a0.f_0.clone());
return k_strata_kernel_query_plan_index_need_2cca5f07_u(cp_63, cp_64, a0.f_0, a0.f_1, t_66);
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_l_99(mut cp_100: Tstrata_types_QueryDef, mut cp_101: Tstrata_kernel_query_plan_IndexPlan, mut cp_102: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed {
let mut t_103: Tstd_Option_7793767e;
t_103 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_102, a0.f_0.clone());
return k_strata_kernel_query_plan_index_need_2cca5f07_u(cp_100, cp_101, a0.f_0, a0.f_1, t_103);
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_o0(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a5: Tstd_Option_bb81b09c, mut a4: Tstd_Option_05b8896e, mut a2: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Tstrata_kernel_query_plan_QueryPlan;
let mut r_136: Arc<Vec<Tstrata_types_StateNeed>>;
let mut r_138: Arc<Vec<Tstrata_types_StateNeed>>;
t_2 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(a0, a1.clone(), a5);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_136 = k_strata_kernel_query_plan_named_needs_74e94e94_u_o1(a4, a1);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_17: Tstrata_kernel_query_plan_IndexPlan;
v_17 = __f0;
r_136 = k_strata_kernel_query_plan_named_needs_74e94e94_u_o2(a4, v_17, a2, a1);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_136 = k_strata_kernel_query_plan_named_needs_74e94e94_u_o5(a4, a1);
}
_ => {
__nm_trap();
}
}
}
r_138 = r_136;
return r_138;
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_o1(mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_16: Arc<Vec<Tstrata_types_StateNeed>>;
let mut r_136: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_3: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_4: Tstd_Option_9c2dd50d;
let mut t_5: u32;
let mut t_6: Tstrata_types_StateNeed;
t_3 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_4 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d();
t_5 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_6 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_4, t_5)) };
r_16 = { let mut __t = t_3; let __v = t_6; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_7: Tstrata_types_PageCursor;
let mut r_15: Arc<Vec<Tstrata_types_StateNeed>>;
v_7 = __f0;
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
let mut v_8: Tstrata_types_RecordId;
let mut t_9: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_10: Tstd_Option_9c2dd50d;
let mut t_11: u32;
let mut t_12: Tstrata_types_StateNeed;
v_8 = __f0;
t_9 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_10 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_8)) };
t_11 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_12 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_10, t_11)) };
r_15 = { let mut __t = t_9; let __v = t_12; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
_ => {
r_15 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
}
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
r_136 = r_16;
return r_136;
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_o2(mut a4: Tstd_Option_05b8896e, mut v_17: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstd_Map_7ba94ddd, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_112: Arc<Vec<Tstrata_types_StateNeed>>;
let mut r_136: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
r_112 = k_strata_kernel_query_plan_named_needs_74e94e94_u_o3(v_17, a2, a4, a1);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_45: Tstrata_types_PageCursor;
v_45 = __f0.clone();
r_112 = k_strata_kernel_query_plan_named_needs_74e94e94_u_o4(v_45, v_17, a2, a4, a1);
}
_ => {
__nm_trap();
}
}
}
r_136 = r_112;
return r_136;
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_o3(mut v_17: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstd_Map_7ba94ddd, mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_18: Tstd_Option_661ee55f;
let mut t_19: Tstrata_kernel_query_plan_Resolved;
let mut r_44: Arc<Vec<Tstrata_types_StateNeed>>;
let mut r_112: Arc<Vec<Tstrata_types_StateNeed>>;
t_18 = k_strata_kernel_query_plan_named_needs_74e94e94_u_ka14a516a();
t_19 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_17.clone(), a2, t_18);
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
let mut r_29: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_20: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_21: Tstd_Option_9c2dd50d;
let mut t_22: u32;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u32;
let mut t_27: Tstrata_types_StateNeed;
t_20 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_21 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d();
t_22 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_23 = __nm_bofu(((t_22) as u128));
t_24 = Big::S(1i64);
t_25 = __nm_badd(t_23, t_24);
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_25.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_26 = ((__nm_btos(t_25)) as u32);
t_27 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_21, t_26)) };
r_29 = { let mut __t = t_20; let __v = t_27; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
r_29 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
_ => {
__nm_trap();
}
}
}
r_44 = r_29;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
let mut v_30: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_31: Tstd_Option_9f82d4c6;
let mut r_43: Arc<Vec<Tstrata_types_StateNeed>>;
v_30 = __f0;
t_31 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_17.f_2.clone(), a4);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
r_43 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
let mut v_32: Tstrata_kernel_query_plan_Start;
let mut t_38: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>;
let mut t_39: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_40: u64;
let mut t_41: u64;
v_32 = __f0;
t_38 = { let __c0 = a1; let __c1 = v_17; let __c2 = v_32; (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { k_strata_kernel_query_plan_named_needs_74e94e94_u_l_33(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>) };
t_39 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_40 = 0u64;
t_41 = (v_30.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.query_plan.named_needs");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
{ let __v = (&*(t_38.clone()))(v_30[__nm_ix(t_40)].clone()); __nm_push("strata.kernel.query_plan.named_needs", &mut t_39, __v); }
t_40 = (t_40).wrapping_add(1u64);
}
r_43 = t_39;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
_ => {
r_44 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
}
}
r_112 = r_44;
return r_112;
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_o4(mut v_45: Tstrata_types_PageCursor, mut v_17: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstd_Map_7ba94ddd, mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_111: Arc<Vec<Tstrata_types_StateNeed>>;
let mut r_112: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
let mut t_47: Tstd_Option_661ee55f;
let mut t_48: Tstrata_kernel_query_plan_Resolved;
let mut r_73: Arc<Vec<Tstrata_types_StateNeed>>;
t_47 = k_strata_kernel_query_plan_named_needs_74e94e94_u_ka14a516a();
t_48 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_17.clone(), a2, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
let mut r_58: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_49: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_50: Tstd_Option_9c2dd50d;
let mut t_51: u32;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: u32;
let mut t_56: Tstrata_types_StateNeed;
t_49 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_50 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d();
t_51 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_52 = __nm_bofu(((t_51) as u128));
t_53 = Big::S(1i64);
t_54 = __nm_badd(t_52, t_53);
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_54.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_55 = ((__nm_btos(t_54)) as u32);
t_56 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_50, t_55)) };
r_58 = { let mut __t = t_49; let __v = t_56; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
r_58 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
_ => {
__nm_trap();
}
}
}
r_73 = r_58;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
let mut v_59: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_60: Tstd_Option_9f82d4c6;
let mut r_72: Arc<Vec<Tstrata_types_StateNeed>>;
v_59 = __f0;
t_60 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_17.f_2.clone(), a4);
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
r_72 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
let mut v_61: Tstrata_kernel_query_plan_Start;
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>;
let mut t_68: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_69: u64;
let mut t_70: u64;
v_61 = __f0;
t_67 = { let __c0 = a1; let __c1 = v_17; let __c2 = v_61; (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { k_strata_kernel_query_plan_named_needs_74e94e94_u_l_62(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>) };
t_68 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_69 = 0u64;
t_70 = (v_59.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.query_plan.named_needs");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
{ let __v = (&*(t_67.clone()))(v_59[__nm_ix(t_69)].clone()); __nm_push("strata.kernel.query_plan.named_needs", &mut t_68, __v); }
t_69 = (t_69).wrapping_add(1u64);
}
r_72 = t_68;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
r_73 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
}
}
r_111 = r_73;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut t_75: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_76: Tstd_Option_9c2dd50d;
let mut t_77: u32;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: u32;
let mut t_82: Tstrata_types_StateNeed;
t_75 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_76 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d();
t_77 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_78 = __nm_bofu(((t_77) as u128));
t_79 = Big::S(1i64);
t_80 = __nm_badd(t_78, t_79);
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_80.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_81 = ((__nm_btos(t_80)) as u32);
t_82 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_76, t_81)) };
r_111 = { let mut __t = t_75; let __v = t_82; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
let mut t_84: Tstd_Option_661ee55f;
let mut t_85: Tstrata_kernel_query_plan_Resolved;
let mut r_110: Arc<Vec<Tstrata_types_StateNeed>>;
t_84 = k_strata_kernel_query_plan_named_needs_74e94e94_u_ka14a516a();
t_85 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_17.clone(), a2, t_84);
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
let mut r_95: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_86: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_87: Tstd_Option_9c2dd50d;
let mut t_88: u32;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: u32;
let mut t_93: Tstrata_types_StateNeed;
t_86 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_87 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d();
t_88 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_89 = __nm_bofu(((t_88) as u128));
t_90 = Big::S(1i64);
t_91 = __nm_badd(t_89, t_90);
if (((__nm_blt(t_91.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_91.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_92 = ((__nm_btos(t_91)) as u32);
t_93 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_87, t_92)) };
r_95 = { let mut __t = t_86; let __v = t_93; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
r_95 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
_ => {
__nm_trap();
}
}
}
r_110 = r_95;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
let mut v_96: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_97: Tstd_Option_9f82d4c6;
let mut r_109: Arc<Vec<Tstrata_types_StateNeed>>;
v_96 = __f0;
t_97 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_17.f_2.clone(), a4);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
r_109 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
let mut v_98: Tstrata_kernel_query_plan_Start;
let mut t_104: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>;
let mut t_105: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_106: u64;
let mut t_107: u64;
v_98 = __f0;
t_104 = { let __c0 = a1; let __c1 = v_17; let __c2 = v_98; (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { k_strata_kernel_query_plan_named_needs_74e94e94_u_l_99(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>) };
t_105 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_106 = 0u64;
t_107 = (v_96.len() as u64);
'l_L_108: loop {
__nm_tick("strata.kernel.query_plan.named_needs");
if ((((t_106) >= (t_107)) as u8)) != 0 {
break 'l_L_108;
} else {
}
{ let __v = (&*(t_104.clone()))(v_96[__nm_ix(t_106)].clone()); __nm_push("strata.kernel.query_plan.named_needs", &mut t_105, __v); }
t_106 = (t_106).wrapping_add(1u64);
}
r_109 = t_105;
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
_ => {
r_110 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
}
}
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
r_112 = r_111;
return r_112;
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_o5(mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_135: Arc<Vec<Tstrata_types_StateNeed>>;
let mut r_136: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_114: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_115: Tstd_Option_9c2dd50d;
let mut t_116: u32;
let mut t_117: Big;
let mut t_118: Big;
let mut t_119: Big;
let mut t_120: u32;
let mut t_121: Tstrata_types_StateNeed;
t_114 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_115 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d();
t_116 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_117 = __nm_bofu(((t_116) as u128));
t_118 = Big::S(1i64);
t_119 = __nm_badd(t_117, t_118);
if (((__nm_blt(t_119.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_119.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_120 = ((__nm_btos(t_119)) as u32);
t_121 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_115, t_120)) };
r_135 = { let mut __t = t_114; let __v = t_121; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_122: Tstrata_types_PageCursor;
let mut r_134: Arc<Vec<Tstrata_types_StateNeed>>;
v_122 = __f0;
{ let __nm_s = v_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut t_125: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_126: Tstd_Option_9c2dd50d;
let mut t_127: u32;
let mut t_128: Big;
let mut t_129: Big;
let mut t_130: Big;
let mut t_131: u32;
let mut t_132: Tstrata_types_StateNeed;
t_125 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
t_126 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kfacbbe8d();
t_127 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_128 = __nm_bofu(((t_127) as u128));
t_129 = Big::S(1i64);
t_130 = __nm_badd(t_128, t_129);
if (((__nm_blt(t_130.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_130.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_131 = ((__nm_btos(t_130)) as u32);
t_132 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.f_1, t_126, t_131)) };
r_134 = { let mut __t = t_125; let __v = t_132; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
_ => {
r_134 = k_strata_kernel_query_plan_named_needs_74e94e94_u_kd486baec();
}
}
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
return r_136;
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstd_Option_e029f5cd) -> Tstrata_types_Result_3de91a2c {
let mut r_3: u32;
let mut x_4: u32;
let mut x_5: u32;
let mut t_6: u8;
let mut r_22: Tstrata_types_Result_3de91a2c;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut r_1: u32;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_1 = k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(0u8);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_0: u32;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
r_3 = r_1;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_2: u32;
v_2 = __f0;
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
x_5 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_6 = (((x_4) == (0u32)) as u8);
if (t_6) != 0 {
r_22 = k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28();
} else {
let mut t_7: u8;
let mut r_21: Tstrata_types_Result_3de91a2c;
t_7 = (((x_4) > (x_5)) as u8);
if (t_7) != 0 {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Arc<String>;
let mut t_10: Big;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<Vec<Tstrata_types_Check>>;
let mut t_19: Tstd_Option_d7d56b19;
let mut t_20: Tstrata_types_DomainError;
t_8 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604();
t_9 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55();
t_10 = __nm_bofu(((x_4) as u128));
t_11 = __nm_bdec(t_10);
t_12 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda();
t_13 = __nm_bofu(((x_5) as u128));
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = __nm_cat(t_11, &*{t_15});
t_17 = __nm_cat(t_9, &*{t_16});
t_18 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b();
t_19 = k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791();
t_20 = Tstrata_types_DomainError { f_0: t_8, f_1: t_17, f_2: t_18, f_3: t_19 };
r_21 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_20)) };
} else {
r_21 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C0(x_4)) };
}
r_22 = r_21;
}
return r_22;
}

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda__nm_init() -> Arc<String> {
return Arc::new(String::from(" is more than the maximum of "));
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda() -> Arc<String> { __nm_konst(3770209674759957596u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda", k_strata_kernel_query_plan_page_size_57a74bdd_u_k1f276cda__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604() -> Tstrata_types_ErrorKind { __nm_konst(8853676687821361662u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604", k_strata_kernel_query_plan_page_size_57a74bdd_u_k2e07b604__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(13385729165650650107u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b", k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55__nm_init() -> Arc<String> {
return Arc::new(String::from("a page size of "));
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55() -> Arc<String> { __nm_konst(1185510506968759130u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55", k_strata_kernel_query_plan_page_size_57a74bdd_u_k9e676e55__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28__nm_init() -> Tstrata_types_Result_3de91a2c {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstd_Option_d7d56b19;
let mut t_3: Tstrata_types_DomainError;
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_3 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("a page size is at least 1")), f_2: t_1, f_3: t_2 };
return Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_3)) };
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28() -> Tstrata_types_Result_3de91a2c { __nm_konst(869814466953220077u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28", k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28__nm_init) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791() -> Tstd_Option_d7d56b19 { __nm_konst(6285891996735242427u64, "k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791", k_strata_kernel_query_plan_page_size_57a74bdd_u_kb5a91791__nm_init) }

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Option_bb81b09c) -> Arc<String> {
let mut t_0: Tstrata_kernel_query_plan_QueryPlan;
t_0 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(a0, a1, a2);
return k_strata_kernel_query_plan_describe_e06a09b4(t_0);
}

pub fn k_strata_kernel_query_plan_plan_with_stats_642ca0de_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_1853843c, mut a3: u64) -> Tstrata_kernel_query_plan_QueryPlan {
let mut x_0: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut t_1: Big;
let mut t_2: Big;
let mut x_3: Tstrata_kernel_query_plan_QueryPlan;
let mut x_4: u64;
let mut t_5: Tstd_Tuple2_3b224119;
let mut t_6: Tstd_Tuple2_3b224119;
let mut t_8: u64;
let mut t_9: u64;
x_0 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u(a0, a1);
t_1 = Big::S(0i64);
t_2 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (__nm_ble(t_2, t_1.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_with_stats", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_3 = x_0[__nm_ix(((__nm_btos(t_1)) as u64))].clone();
x_4 = k_strata_kernel_query_plan_estimate_1c8481f0_u(x_3.clone(), a2.clone(), a3);
t_5 = Tstd_Tuple2_3b224119 { f_0: x_3, f_1: x_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_0.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.query_plan.plan_with_stats");
let mut t_7: Tstrata_kernel_query_plan_QueryPlan;
let mut x_11: u64;
let mut t_12: u8;
let mut r_13: Tstd_Tuple2_3b224119;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_0[__nm_ix(t_8)].clone();
x_11 = k_strata_kernel_query_plan_estimate_1c8481f0_u(t_7.clone(), a2.clone(), a3);
t_12 = (((x_11) < (t_6.f_1.clone())) as u8);
if (t_12) != 0 {
r_13 = Tstd_Tuple2_3b224119 { f_0: t_7, f_1: x_11 };
} else {
r_13 = t_6;
}
t_6 = r_13;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6.f_0;
}

pub fn k_strata_kernel_query_plan_query_stats_9b6602b8_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_TypeStats {
let mut r_10: Tstrata_kernel_query_plan_TypeStats;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstd_Map_1853843c;
t_0 = k_std_map_empty_c746780d();
r_10 = Tstrata_kernel_query_plan_TypeStats { f_0: 0u64, f_1: t_0 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_1: Tstrata_types_TenantState;
let mut x_2: Tstrata_types_TenantSchema;
let mut x_3: Tstrata_types_ObjectTypeId;
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_5: Tstd_Option_91f6afcc;
let mut r_7: Arc<Vec<Tstrata_types_Record>>;
let mut x_8: Arc<Vec<Tstrata_types_Record>>;
let mut t_9: Tstrata_kernel_query_plan_TypeStats;
v_1 = __f0;
x_2 = v_1.f_5;
x_3 = a1.f_1.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = k_std_map_get_c0f25c9a_u(t_4, v_1.f_7, x_3);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_7 = k_strata_kernel_query_plan_query_stats_9b6602b8_u_k2e0d2ebc();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_6: Tstd_Map_b6bfd7da;
v_6 = __f0;
r_7 = k_std_map_values_f3310c06(v_6);
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = k_strata_kernel_query_plan_type_stats_f425c5bc(x_8);
r_10 = k_strata_kernel_query_plan_for_query_ada696e4_u(x_2, a1, t_9);
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

fn k_strata_kernel_query_plan_query_stats_9b6602b8_u_k2e0d2ebc__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_query_plan_query_stats_9b6602b8_u_k2e0d2ebc() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(6073123511683308066u64, "k_strata_kernel_query_plan_query_stats_9b6602b8_u_k2e0d2ebc", k_strata_kernel_query_plan_query_stats_9b6602b8_u_k2e0d2ebc__nm_init) }

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u(mut a0: Arc<Vec<Tstd_Tuple2_3e60253a>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_Resolved {
let mut t_0: Tstd_Tuple4_c72d3cc9;
let mut t_1: Tstd_Tuple4_c72d3cc9;
let mut t_3: u64;
let mut t_4: u64;
let mut x_122: Tstd_Tuple4_c72d3cc9;
let mut r_137: Tstrata_kernel_query_plan_Resolved;
t_0 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k18924e49();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.query_plan.range_streams");
let mut t_2: Tstd_Tuple2_3e60253a;
let mut r_121: Tstd_Tuple4_c72d3cc9;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db8da725::C0 => {
r_121 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o0(t_2, a1.clone(), a2.clone(), t_1);
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
r_121 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_121;
t_3 = (t_3).wrapping_add(1u64);
}
x_122 = t_1;
{ let __nm_s = x_122.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db8da725::C0 => {
r_137 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o4(x_122);
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
let mut v_136: Tstrata_kernel_query_plan_Resolved;
v_136 = __f0.clone();
r_137 = v_136;
}
_ => {
__nm_trap();
}
}
}
return r_137;
}

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k18924e49__nm_init() -> Tstd_Tuple4_c72d3cc9 {
let mut t_0: Tstd_Option_db8da725;
let mut t_1: Tstd_Option_eb5e3c8e;
let mut t_2: Tstd_Option_34ed3045;
let mut t_3: Tstd_Option_34ed3045;
t_0 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_1 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
t_2 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C0) };
t_3 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C0) };
return Tstd_Tuple4_c72d3cc9 { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k18924e49() -> Tstd_Tuple4_c72d3cc9 { __nm_konst(10454189014625369254u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k18924e49", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k18924e49__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k26d36421__nm_init() -> Tstrata_kernel_query_plan_Resolved {
return Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k26d36421() -> Tstrata_kernel_query_plan_Resolved { __nm_konst(13947338820279876219u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k26d36421", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k26d36421__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98__nm_init() -> Tstd_Option_db8da725 {
let mut t_0: Tstrata_kernel_query_plan_Resolved;
t_0 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C0) };
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98() -> Tstd_Option_db8da725 { __nm_konst(4550283096223118945u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4__nm_init() -> Tstd_Option_db8da725 {
let mut t_0: Tstrata_kernel_query_plan_Resolved;
t_0 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4() -> Tstd_Option_db8da725 { __nm_konst(3358988078810993962u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00__nm_init() -> Tstrata_types_Value {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: i64;
t_0 = Big::S(9223372036854775807i64);
t_1 = __nm_bneg(t_0);
t_2 = Big::S(1i64);
t_3 = __nm_bsub(t_1, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.range_streams", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_4 = ((__nm_btos(t_3)) as i64);
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_4)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00() -> Tstrata_types_Value { __nm_konst(6592508149542892051u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27() -> Tstd_Option_eb5e3c8e { __nm_konst(2372424163729014002u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4((9223372036854775807u64 as i64))) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b() -> Tstrata_types_Value { __nm_konst(6472169347976785275u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d__nm_init() -> Tstd_Option_db8da725 {
let mut t_0: Tstrata_kernel_query_plan_Resolved;
t_0 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d() -> Tstd_Option_db8da725 { __nm_konst(3258376587623582903u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((9223372036854775807u64 as i64))) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b() -> Tstrata_types_Value { __nm_konst(14697442028475665139u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80__nm_init() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> {
return Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> { __nm_konst(14101500265757366548u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b() -> Tstd_Option_eb5e3c8e { __nm_konst(17920347618888809353u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee__nm_init() -> Tstrata_types_Value {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: i64;
t_0 = Big::S(9223372036854775807i64);
t_1 = __nm_bneg(t_0);
t_2 = Big::S(1i64);
t_3 = __nm_bsub(t_1, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.range_streams", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_4 = ((__nm_btos(t_3)) as i64);
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_4)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee() -> Tstrata_types_Value { __nm_konst(5868512467707322728u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d__nm_init() -> Tstd_Option_db8da725 {
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d() -> Tstd_Option_db8da725 { __nm_konst(1296804999332124224u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d__nm_init) }

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o0(mut t_2: Tstd_Tuple2_3e60253a, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f, mut t_1: Tstd_Tuple4_c72d3cc9) -> Tstd_Tuple4_c72d3cc9 {
let mut x_6: Tstd_Option_c822ccc5;
let mut r_119: Tstd_Tuple4_c72d3cc9;
let mut r_121: Tstd_Tuple4_c72d3cc9;
x_6 = k_strata_kernel_query_plan_operand_value_8b39809b_u(t_2.f_1.clone(), a1, a2);
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_7: Tstd_Option_db8da725;
t_7 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98();
r_119 = Tstd_Tuple4_c72d3cc9 { f_0: t_7, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_8: Tstrata_types_Value;
v_8 = __f0;
r_119 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o1(v_8, t_1, t_2);
}
_ => {
__nm_trap();
}
}
}
r_121 = r_119;
return r_121;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o1(mut v_8: Tstrata_types_Value, mut t_1: Tstd_Tuple4_c72d3cc9, mut t_2: Tstd_Tuple2_3e60253a) -> Tstd_Tuple4_c72d3cc9 {
let mut r_118: Tstd_Tuple4_c72d3cc9;
let mut r_119: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = v_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
r_118 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o2(t_1, t_2, v_8);
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut t_63: Tstd_Option_db8da725;
t_63 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d();
r_118 = Tstd_Tuple4_c72d3cc9 { f_0: t_63, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_118 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o3(t_1, t_2, v_8);
}
_ => {
let mut t_9: Tstd_Option_db8da725;
t_9 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_118 = Tstd_Tuple4_c72d3cc9 { f_0: t_9, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
}
}
r_119 = r_118;
return r_119;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o2(mut t_1: Tstd_Tuple4_c72d3cc9, mut t_2: Tstd_Tuple2_3e60253a, mut v_8: Tstrata_types_Value) -> Tstd_Tuple4_c72d3cc9 {
let mut r_61: Tstd_Tuple4_c72d3cc9;
let mut r_118: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
let mut r_37: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_17: Tstd_Option_db8da725;
let mut t_18: Tstd_Option_eb5e3c8e;
let mut t_19: Tstrata_types_IndexBound;
let mut t_20: Tstrata_types_IndexBound;
let mut t_21: Tstd_Option_34ed3045;
t_17 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_18 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_19 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_20 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_19);
t_21 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_20)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_17, f_1: t_18, f_2: t_1.f_2, f_3: t_21 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_22: Tstd_Option_db8da725;
let mut t_23: Tstd_Option_eb5e3c8e;
let mut t_24: Tstrata_types_IndexBound;
let mut t_25: Tstrata_types_IndexBound;
let mut t_26: Tstd_Option_34ed3045;
t_22 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_23 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_24 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_25 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_24);
t_26 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_25)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_22, f_1: t_23, f_2: t_1.f_2, f_3: t_26 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_27: Tstd_Option_db8da725;
let mut t_28: Tstd_Option_eb5e3c8e;
let mut t_29: Tstrata_types_IndexBound;
let mut t_30: Tstrata_types_IndexBound;
let mut t_31: Tstd_Option_34ed3045;
t_27 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_28 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_29 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_30 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_29);
t_31 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_30)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_27, f_1: t_28, f_2: t_31, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_32: Tstd_Option_db8da725;
let mut t_33: Tstd_Option_eb5e3c8e;
let mut t_34: Tstrata_types_IndexBound;
let mut t_35: Tstrata_types_IndexBound;
let mut t_36: Tstd_Option_34ed3045;
t_32 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_33 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_34 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_35 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_34);
t_36 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_35)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_32, f_1: t_33, f_2: t_36, f_3: t_1.f_3 };
}
_ => {
let mut t_13: Tstd_Option_db8da725;
let mut t_14: Tstd_Option_eb5e3c8e;
t_13 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_14 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_13, f_1: t_14, f_2: t_1.f_2, f_3: t_1.f_3 };
}
}
}
r_61 = r_37;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_38: u8;
let mut t_39: u8;
let mut r_60: Tstd_Tuple4_c72d3cc9;
v_38 = __f0.clone();
t_39 = (((v_38) == (0u8)) as u8);
if (t_39) != 0 {
let mut r_58: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_42: Tstd_Option_db8da725;
let mut t_43: Tstrata_types_IndexBound;
let mut t_44: Tstrata_types_IndexBound;
let mut t_45: Tstd_Option_34ed3045;
t_42 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_43 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_44 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_43);
t_45 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_44)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_42, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_45 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_46: Tstd_Option_db8da725;
let mut t_47: Tstrata_types_IndexBound;
let mut t_48: Tstrata_types_IndexBound;
let mut t_49: Tstd_Option_34ed3045;
t_46 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_47 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_48 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_47);
t_49 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_48)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_46, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_49 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_50: Tstd_Option_db8da725;
let mut t_51: Tstrata_types_IndexBound;
let mut t_52: Tstrata_types_IndexBound;
let mut t_53: Tstd_Option_34ed3045;
t_50 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_51 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_52 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_51);
t_53 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_52)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_50, f_1: t_1.f_1, f_2: t_53, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_54: Tstd_Option_db8da725;
let mut t_55: Tstrata_types_IndexBound;
let mut t_56: Tstrata_types_IndexBound;
let mut t_57: Tstd_Option_34ed3045;
t_54 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_55 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_56 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_55);
t_57 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_56)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_54, f_1: t_1.f_1, f_2: t_57, f_3: t_1.f_3 };
}
_ => {
let mut t_40: Tstd_Option_db8da725;
t_40 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_40, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
}
}
r_60 = r_58;
} else {
let mut t_59: Tstd_Option_db8da725;
t_59 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_60 = Tstd_Tuple4_c72d3cc9 { f_0: t_59, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_118 = r_61;
return r_118;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o3(mut t_1: Tstd_Tuple4_c72d3cc9, mut t_2: Tstd_Tuple2_3e60253a, mut v_8: Tstrata_types_Value) -> Tstd_Tuple4_c72d3cc9 {
let mut r_113: Tstd_Tuple4_c72d3cc9;
let mut r_118: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
let mut r_89: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_69: Tstd_Option_db8da725;
let mut t_70: Tstd_Option_eb5e3c8e;
let mut t_71: Tstrata_types_IndexBound;
let mut t_72: Tstrata_types_IndexBound;
let mut t_73: Tstd_Option_34ed3045;
t_69 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_70 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_71 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_72 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_71);
t_73 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_72)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_69, f_1: t_70, f_2: t_1.f_2, f_3: t_73 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_74: Tstd_Option_db8da725;
let mut t_75: Tstd_Option_eb5e3c8e;
let mut t_76: Tstrata_types_IndexBound;
let mut t_77: Tstrata_types_IndexBound;
let mut t_78: Tstd_Option_34ed3045;
t_74 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_75 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_76 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_77 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_76);
t_78 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_77)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_74, f_1: t_75, f_2: t_1.f_2, f_3: t_78 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_79: Tstd_Option_db8da725;
let mut t_80: Tstd_Option_eb5e3c8e;
let mut t_81: Tstrata_types_IndexBound;
let mut t_82: Tstrata_types_IndexBound;
let mut t_83: Tstd_Option_34ed3045;
t_79 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_80 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_81 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_82 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_81);
t_83 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_82)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_79, f_1: t_80, f_2: t_83, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_84: Tstd_Option_db8da725;
let mut t_85: Tstd_Option_eb5e3c8e;
let mut t_86: Tstrata_types_IndexBound;
let mut t_87: Tstrata_types_IndexBound;
let mut t_88: Tstd_Option_34ed3045;
t_84 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_85 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_86 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_87 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_86);
t_88 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_87)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_84, f_1: t_85, f_2: t_88, f_3: t_1.f_3 };
}
_ => {
let mut t_65: Tstd_Option_db8da725;
let mut t_66: Tstd_Option_eb5e3c8e;
t_65 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_66 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_65, f_1: t_66, f_2: t_1.f_2, f_3: t_1.f_3 };
}
}
}
r_113 = r_89;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_90: u8;
let mut t_91: u8;
let mut r_112: Tstd_Tuple4_c72d3cc9;
v_90 = __f0.clone();
t_91 = (((v_90) == (1u8)) as u8);
if (t_91) != 0 {
let mut r_110: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_94: Tstd_Option_db8da725;
let mut t_95: Tstrata_types_IndexBound;
let mut t_96: Tstrata_types_IndexBound;
let mut t_97: Tstd_Option_34ed3045;
t_94 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_95 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_96 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_95);
t_97 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_96)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_94, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_97 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_98: Tstd_Option_db8da725;
let mut t_99: Tstrata_types_IndexBound;
let mut t_100: Tstrata_types_IndexBound;
let mut t_101: Tstd_Option_34ed3045;
t_98 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_99 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_100 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_99);
t_101 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_100)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_98, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_101 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_102: Tstd_Option_db8da725;
let mut t_103: Tstrata_types_IndexBound;
let mut t_104: Tstrata_types_IndexBound;
let mut t_105: Tstd_Option_34ed3045;
t_102 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_103 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_104 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_103);
t_105 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_104)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_102, f_1: t_1.f_1, f_2: t_105, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_106: Tstd_Option_db8da725;
let mut t_107: Tstrata_types_IndexBound;
let mut t_108: Tstrata_types_IndexBound;
let mut t_109: Tstd_Option_34ed3045;
t_106 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_107 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_108 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_107);
t_109 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_108)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_106, f_1: t_1.f_1, f_2: t_109, f_3: t_1.f_3 };
}
_ => {
let mut t_92: Tstd_Option_db8da725;
t_92 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_92, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
}
}
r_112 = r_110;
} else {
let mut t_111: Tstd_Option_db8da725;
t_111 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_112 = Tstd_Tuple4_c72d3cc9 { f_0: t_111, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
r_118 = r_113;
return r_118;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o4(mut x_122: Tstd_Tuple4_c72d3cc9) -> Tstrata_kernel_query_plan_Resolved {
let mut r_135: Tstrata_kernel_query_plan_Resolved;
let mut r_137: Tstrata_kernel_query_plan_Resolved;
{ let __nm_s = x_122.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_135 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k26d36421();
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_123: u8;
let mut r_126: Tstrata_types_IndexBound;
let mut x_127: Tstrata_types_IndexBound;
let mut r_130: Tstrata_types_IndexBound;
let mut x_131: Tstrata_types_IndexBound;
let mut t_132: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_133: Tstd_Tuple2_eb5678cb;
let mut t_134: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
v_123 = __f0;
{ let __nm_s = x_122.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
let mut r_124: Tstrata_types_Value;
if (v_123) != 0 {
r_124 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee();
} else {
r_124 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00();
}
r_126 = Tstrata_types_IndexBound { f_0: r_124, f_1: 1u8 };
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
let mut v_125: Tstrata_types_IndexBound;
v_125 = __f0;
r_126 = v_125;
}
_ => {
__nm_trap();
}
}
}
x_127 = r_126;
{ let __nm_s = x_122.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
let mut r_128: Tstrata_types_Value;
if (v_123) != 0 {
r_128 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b();
} else {
r_128 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b();
}
r_130 = Tstrata_types_IndexBound { f_0: r_128, f_1: 1u8 };
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
let mut v_129: Tstrata_types_IndexBound;
v_129 = __f0;
r_130 = v_129;
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80();
t_133 = Tstd_Tuple2_eb5678cb { f_0: x_127, f_1: x_131 };
t_134 = { let mut __t = t_132; let __v = t_133; __nm_push("strata.kernel.query_plan.range_streams", &mut __t, __v); __t };
r_135 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_134)) };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_135;
return r_137;
}

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_Resolved {
let mut r_50: Tstrata_kernel_query_plan_Resolved;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
let mut v_0: Tstrata_kernel_query_plan_Operand;
let mut x_1: Tstd_Option_c822ccc5;
let mut r_35: Tstrata_kernel_query_plan_Resolved;
v_0 = __f0;
x_1 = k_strata_kernel_query_plan_operand_value_8b39809b_u(v_0, a1, a2);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_35 = k_strata_kernel_query_plan_resolve_1acd0202_u_kd92c7098();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_2: Tstrata_types_Value;
let mut r_34: Tstrata_kernel_query_plan_Resolved;
v_2 = __f0;
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_34 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_34 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
}
_ => {
let mut t_4: u8;
let mut r_8: Tstrata_kernel_query_plan_Resolved;
t_4 = k_strata_kernel_query_plan_keyable_0352fa7a(v_2.clone());
if (t_4) != 0 {
let mut t_5: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_6: Tstd_Tuple2_eb5678cb;
let mut t_7: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
t_5 = k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510();
t_6 = k_strata_kernel_query_plan_exactly_bd4f468e(v_2);
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_8 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_7)) };
} else {
r_8 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
}
r_34 = r_8;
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
r_50 = r_35;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
let mut v_36: Arc<Vec<Tstrata_types_Value>>;
v_36 = __f0;
r_50 = k_strata_kernel_query_plan_list_streams_b3851882(v_36);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
let mut v_37: Arc<String>;
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_39: Tstd_Option_c822ccc5;
let mut r_48: Tstrata_kernel_query_plan_Resolved;
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_std_map_get_ede6dc89_u(t_38, a1, v_37);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_48 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_40: Tstrata_types_Value;
let mut r_47: Tstrata_kernel_query_plan_Resolved;
v_40 = __f0;
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_46: Arc<Vec<Tstrata_types_Value>>;
v_46 = __f0;
r_47 = k_strata_kernel_query_plan_list_streams_b3851882(v_46);
}
_ => {
r_47 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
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
r_50 = r_48;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
let mut v_49: Arc<Vec<Tstd_Tuple2_3e60253a>>;
v_49 = __f0;
r_50 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u(v_49, a1, a2);
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

fn k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6__nm_init() -> Tstrata_kernel_query_plan_Resolved {
return Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6() -> Tstrata_kernel_query_plan_Resolved { __nm_konst(9123102570564587912u64, "k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6", k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6__nm_init) }

fn k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013__nm_init() -> Tstrata_kernel_query_plan_Resolved {
return Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013() -> Tstrata_kernel_query_plan_Resolved { __nm_konst(9992936903532659076u64, "k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013", k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013__nm_init) }

fn k_strata_kernel_query_plan_resolve_1acd0202_u_kd92c7098__nm_init() -> Tstrata_kernel_query_plan_Resolved {
return Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C0) };
}

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u_kd92c7098() -> Tstrata_kernel_query_plan_Resolved { __nm_konst(5122115858131032659u64, "k_strata_kernel_query_plan_resolve_1acd0202_u_kd92c7098", k_strata_kernel_query_plan_resolve_1acd0202_u_kd92c7098__nm_init) }

fn k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510__nm_init() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> {
return Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
}

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> { __nm_konst(11052212379734038692u64, "k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510", k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510__nm_init) }

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> {
let mut x_0: Tstrata_kernel_query_plan_QueryPlan;
let mut t_1: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut x_2: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut r_65: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
x_0 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959();
x_2 = { let mut __t = t_1; let __v = x_0; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_16: u8;
let mut r_63: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
t_3 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_16 = 1u8;
} else {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_15: u8;
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_7 = Big::S(1i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Tstrata_types_OrderKey;
let mut t_12: Arc<String>;
let mut t_13: u8;
let mut t_14: u8;
t_9 = Big::S(0i64);
t_10 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.sound_plans", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = a1.f_4[__nm_ix(((__nm_btos(t_9)) as u64))].clone();
t_12 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k4609ad7d();
t_13 = __nm_seq(&*{t_11.f_0}, &*{t_12});
t_14 = ((t_11.f_1) ^ (1u8));
r_15 = ((t_13) & (t_14));
} else {
r_15 = 0u8;
}
r_16 = r_15;
}
if (r_16) != 0 {
let mut r_62: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_62 = x_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_17: Tstrata_types_Expr;
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_19: Tstd_Option_c840c1c2;
let mut r_61: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_72d7be2b_u(t_18, a0.f_1, a1.f_1.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_61 = x_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_20: Tstrata_types_ObjectTypeDef;
let mut t_21: Arc<Vec<Tstrata_types_Expr>>;
let mut t_22: Arc<Vec<Tstrata_types_Expr>>;
let mut t_23: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut t_25: u64;
let mut t_26: u64;
v_20 = __f0;
t_21 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95();
t_22 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_17, t_21);
t_23 = x_2;
t_25 = 0u64;
t_26 = (t_22.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.query_plan.sound_plans");
let mut t_24: Tstrata_types_Expr;
let mut t_28: Tstd_Option_51a4190c;
let mut r_60: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_22[__nm_ix(t_25)].clone();
t_28 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_24, a1.clone());
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_60 = t_23;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_29: Tstd_Tuple2_059acdc9;
let mut r_59: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_29 = __f0;
{ let __nm_s = v_29.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_30: Tstrata_kernel_query_plan_Operand;
let mut t_31: Tstrata_types_Result_567d44e7;
let mut r_43: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_30 = __f0;
t_31 = k_strata_kernel_query_plan_indexable_e8945287_u(v_20.clone(), v_29.f_0);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_32: Tstd_Tuple2_0a298ea2;
let mut t_33: Tstrata_kernel_query_plan_Probe;
let mut t_34: Tstrata_kernel_query_plan_PlanOrder;
let mut t_35: Tstrata_kernel_query_plan_IndexPlan;
let mut x_36: Tstrata_kernel_query_plan_QueryPlan;
let mut t_39: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>;
let mut t_40: u8;
let mut r_41: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_32 = __f0;
t_33 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_30)) };
t_34 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k741635f5();
t_35 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_32.f_0, f_1: t_33, f_2: t_34 };
x_36 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_35)) };
t_39 = { let __c0 = x_36.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_37(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>) };
t_40 = k_std_array_any_cd89bbec_u(t_39, t_23.clone());
if (t_40) != 0 {
r_41 = t_23;
} else {
r_41 = { let mut __t = t_23; let __v = x_36; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
r_43 = t_23;
}
_ => {
__nm_trap();
}
}
}
r_59 = r_43;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_44: Tstrata_kernel_query_plan_Probe;
let mut t_45: Tstrata_types_Result_567d44e7;
let mut r_56: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_44 = __f0;
t_45 = k_strata_kernel_query_plan_indexable_e8945287_u(v_20.clone(), v_29.f_0);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_46: Tstd_Tuple2_0a298ea2;
let mut t_47: Tstrata_kernel_query_plan_PlanOrder;
let mut t_48: Tstrata_kernel_query_plan_IndexPlan;
let mut x_49: Tstrata_kernel_query_plan_QueryPlan;
let mut t_52: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>;
let mut t_53: u8;
let mut r_54: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_46 = __f0;
t_47 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k741635f5();
t_48 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_46.f_0, f_1: v_44, f_2: t_47 };
x_49 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_48)) };
t_52 = { let __c0 = x_49.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_50(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>) };
t_53 = k_std_array_any_cd89bbec_u(t_52, t_23.clone());
if (t_53) != 0 {
r_54 = t_23;
} else {
r_54 = { let mut __t = t_23; let __v = x_49; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
r_56 = t_23;
}
_ => {
__nm_trap();
}
}
}
r_59 = r_56;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
r_59 = t_23;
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
t_23 = r_60;
t_25 = (t_25).wrapping_add(1u64);
}
r_61 = t_23;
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
r_63 = r_62;
} else {
r_63 = x_2;
}
r_65 = r_63;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
r_65 = x_2;
}
_ => {
__nm_trap();
}
}
}
return r_65;
}

fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(7910319149854844072u64, "k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95", k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95__nm_init) }

fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k4609ad7d__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k4609ad7d() -> Arc<String> { __nm_konst(7800491259804214721u64, "k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k4609ad7d", k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k4609ad7d__nm_init) }

fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k741635f5__nm_init() -> Tstrata_kernel_query_plan_PlanOrder {
return Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k741635f5() -> Tstrata_kernel_query_plan_PlanOrder { __nm_konst(1383310009135773805u64, "k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k741635f5", k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k741635f5__nm_init) }

fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_QueryPlan>::new());
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959() -> Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> { __nm_konst(10846149081296689297u64, "k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959", k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959__nm_init) }

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_37(mut cp_38: Tstrata_kernel_query_plan_QueryPlan, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
return k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(a0, cp_38);
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_50(mut cp_51: Tstrata_kernel_query_plan_QueryPlan, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
return k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(a0, cp_51);
}

pub fn k_strata_kernel_query_plan_start_of_a78a3ee4_u(mut a0: Tstrata_kernel_query_plan_PlanOrder, mut a1: Tstd_Option_05b8896e) -> Tstd_Option_9f82d4c6 {
let mut r_16: Tstd_Option_9f82d4c6;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
r_16 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6();
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_0: Tstrata_types_PageCursor;
let mut r_15: Tstd_Option_9f82d4c6;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
let mut v_1: Tstrata_types_RecordId;
let mut r_6: Tstd_Option_9f82d4c6;
v_1 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
let mut t_2: Tstrata_kernel_query_plan_Start;
t_2 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C1(v_1)) };
r_6 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_2)) };
}
_ => {
r_6 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf();
}
}
}
r_15 = r_6;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
r_15 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf();
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
let mut v_8: Tstrata_types_IndexPosition;
let mut r_14: Tstd_Option_9f82d4c6;
v_8 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_14 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf();
}
_ => {
let mut t_10: Tstrata_kernel_query_plan_Start;
t_10 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C2(v_8)) };
r_14 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_10)) };
}
}
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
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

fn k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf__nm_init() -> Tstd_Option_9f82d4c6 {
return Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C0) };
}

pub fn k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf() -> Tstd_Option_9f82d4c6 { __nm_konst(7079278565695191561u64, "k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf", k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf__nm_init) }

fn k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6__nm_init() -> Tstd_Option_9f82d4c6 {
let mut t_0: Tstrata_kernel_query_plan_Start;
t_0 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C0) };
return Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6() -> Tstd_Option_9f82d4c6 { __nm_konst(11843450306278493525u64, "k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6", k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6__nm_init) }

pub fn k_strata_kernel_query_plan_stat_key_19fbfc22(mut a0: Tstrata_types_Value) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_types_Json;
let mut x_1: Arc<String>;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_5: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_json_types_Value_9f8198f0(a0);
x_1 = k_strata_kernel_canon_canonical_json_57023ca2(t_0);
t_2 = __nm_bofu(((__nm_sblen(&*{x_1.clone()})) as u128));
t_3 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_4 = __nm_ble(t_2, t_3);
if (t_4) != 0 {
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_1)) };
} else {
r_5 = k_strata_kernel_query_plan_stat_key_19fbfc22_k3e38b581();
}
return r_5;
}

fn k_strata_kernel_query_plan_stat_key_19fbfc22_k3e38b581__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_query_plan_stat_key_19fbfc22_k3e38b581() -> Tstd_Option_ac72a09a { __nm_konst(6221824164498650927u64, "k_strata_kernel_query_plan_stat_key_19fbfc22_k3e38b581", k_strata_kernel_query_plan_stat_key_19fbfc22_k3e38b581__nm_init) }

pub fn k_strata_kernel_query_plan_stat_values_b29b66d2(mut a0: Tstd_Option_c822ccc5) -> Tstd_Option_1153bb03 {
let mut r_18: Tstd_Option_1153bb03;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_18 = k_strata_kernel_query_plan_stat_values_b29b66d2_k34c21a78();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut r_17: Tstd_Option_1153bb03;
v_0 = __f0;
{ let __nm_s = v_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_17 = k_strata_kernel_query_plan_stat_values_b29b66d2_k34c21a78();
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_16: Arc<Vec<Tstrata_types_Value>>;
v_16 = __f0.clone();
r_17 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(v_16)) };
}
_ => {
let mut t_2: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Arc<Vec<Tstrata_types_Value>>;
t_2 = k_strata_kernel_query_plan_stat_values_b29b66d2_k2e77a216();
t_3 = { let mut __t = t_2; let __v = v_0; __nm_push("strata.kernel.query_plan.stat_values", &mut __t, __v); __t };
r_17 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_3)) };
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

fn k_strata_kernel_query_plan_stat_values_b29b66d2_k2e77a216__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_query_plan_stat_values_b29b66d2_k2e77a216() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(10021575003861815118u64, "k_strata_kernel_query_plan_stat_values_b29b66d2_k2e77a216", k_strata_kernel_query_plan_stat_values_b29b66d2_k2e77a216__nm_init) }

fn k_strata_kernel_query_plan_stat_values_b29b66d2_k34c21a78__nm_init() -> Tstd_Option_1153bb03 {
return Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}

pub fn k_strata_kernel_query_plan_stat_values_b29b66d2_k34c21a78() -> Tstd_Option_1153bb03 { __nm_konst(6534523390295270765u64, "k_strata_kernel_query_plan_stat_values_b29b66d2_k34c21a78", k_strata_kernel_query_plan_stat_values_b29b66d2_k34c21a78__nm_init) }

pub fn k_strata_kernel_query_plan_stream_start_bd5cca96_u(mut a0: Tstrata_kernel_query_plan_Start, mut a1: Tstrata_types_IndexBound) -> Tstd_Option_7793767e {
let mut r_3: Tstd_Option_7793767e;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Start::C0 => {
r_3 = k_strata_kernel_query_plan_stream_start_bd5cca96_u_k7a7179eb();
}
__nm_Tstrata_kernel_query_plan_Start::C1(__f0) => {
let mut v_0: Tstrata_types_RecordId;
let mut t_1: Tstrata_types_IndexPosition;
v_0 = __f0;
t_1 = Tstrata_types_IndexPosition { f_0: a1.f_0, f_1: v_0 };
r_3 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_1)) };
}
__nm_Tstrata_kernel_query_plan_Start::C2(__f0) => {
let mut v_2: Tstrata_types_IndexPosition;
v_2 = __f0;
r_3 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_query_plan_stream_start_bd5cca96_u_k7a7179eb__nm_init() -> Tstd_Option_7793767e {
return Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}

pub fn k_strata_kernel_query_plan_stream_start_bd5cca96_u_k7a7179eb() -> Tstd_Option_7793767e { __nm_konst(5729916050101980961u64, "k_strata_kernel_query_plan_stream_start_bd5cca96_u_k7a7179eb", k_strata_kernel_query_plan_stream_start_bd5cca96_u_k7a7179eb__nm_init) }

pub fn k_strata_kernel_query_plan_tighter_lower_fd646137_u(mut a0: Tstd_Option_34ed3045, mut a1: Tstrata_types_IndexBound) -> Tstrata_types_IndexBound {
let mut r_4: Tstrata_types_IndexBound;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
r_4 = a1;
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
let mut v_0: Tstrata_types_IndexBound;
let mut x_1: Tstd_Ordering;
let mut r_3: Tstrata_types_IndexBound;
v_0 = __f0;
x_1 = k_strata_types_Value_cmp_bb1e0072_u(a1.f_0.clone(), v_0.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = v_0;
}
__nm_Tstd_Ordering::C1 => {
let mut t_2: u8;
t_2 = ((v_0.f_1) & (a1.f_1));
r_3 = Tstrata_types_IndexBound { f_0: v_0.f_0, f_1: t_2 };
}
__nm_Tstd_Ordering::C2 => {
r_3 = a1;
}
_ => {
__nm_trap();
}
}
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

pub fn k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(mut a0: Tstd_Option_34ed3045, mut a1: Tstrata_types_IndexBound) -> Tstrata_types_IndexBound {
let mut r_4: Tstrata_types_IndexBound;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
r_4 = a1;
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
let mut v_0: Tstrata_types_IndexBound;
let mut x_1: Tstd_Ordering;
let mut r_3: Tstrata_types_IndexBound;
v_0 = __f0;
x_1 = k_strata_types_Value_cmp_bb1e0072_u(a1.f_0.clone(), v_0.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = a1;
}
__nm_Tstd_Ordering::C1 => {
let mut t_2: u8;
t_2 = ((v_0.f_1) & (a1.f_1));
r_3 = Tstrata_types_IndexBound { f_0: v_0.f_0, f_1: t_2 };
}
__nm_Tstd_Ordering::C2 => {
r_3 = v_0;
}
_ => {
__nm_trap();
}
}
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

pub fn k_strata_kernel_query_plan_type_stats_f425c5bc(mut a0: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_kernel_query_plan_TypeStats {
let mut t_0: Tstd_Set_9f8c6afd;
let mut t_1: Tstd_Set_9f8c6afd;
let mut t_3: u64;
let mut t_4: u64;
let mut x_14: Tstd_Set_9f8c6afd;
let mut x_15: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_c9bbe0e9>;
let mut t_20: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_21: u64;
let mut t_22: u64;
let mut x_24: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>;
let mut x_29: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut t_30: Big;
let mut t_31: u64;
let mut t_32: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_33: Tstd_Map_1853843c;
t_0 = k_std_set_empty_2e508217();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.query_plan.type_stats");
let mut t_2: Tstrata_types_Record;
let mut x_6: Tstd_Map_53439446;
let mut t_7: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_8: Tstd_Set_9f8c6afd;
let mut t_10: u64;
let mut t_11: u64;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
x_6 = t_2.f_6;
t_7 = k_std_map_keys_4df52101(x_6);
t_8 = t_1;
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.query_plan.type_stats");
let mut t_9: Tstrata_types_FieldId;
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_std_set_insert_7629e770_u(t_13, t_8, t_9);
t_10 = (t_10).wrapping_add(1u64);
}
t_1 = t_8;
t_3 = (t_3).wrapping_add(1u64);
}
x_14 = t_1;
x_15 = k_std_set_elements_78e553b6(x_14);
t_19 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_c9bbe0e9 { k_strata_kernel_query_plan_type_stats_f425c5bc_l_16(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_c9bbe0e9>) };
t_20 = Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
t_21 = 0u64;
t_22 = (x_15.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.query_plan.type_stats");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
{ let __v = (&*(t_19.clone()))(x_15[__nm_ix(t_21)].clone()); __nm_push("strata.kernel.query_plan.type_stats", &mut t_20, __v); }
t_21 = (t_21).wrapping_add(1u64);
}
x_24 = t_20;
t_28 = { (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> u8 { k_strata_kernel_query_plan_type_stats_f425c5bc_l_25(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>) };
x_29 = k_std_array_filter_59a5e8fa_u(t_28, x_24);
t_30 = __nm_bofu(((({a0}.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_30.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.type_stats", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_31 = ((__nm_btos(t_30)) as u64);
t_32 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_33 = k_std_map_of_entries_b7e26fff_u(t_32, x_29);
return Tstrata_kernel_query_plan_TypeStats { f_0: t_31, f_1: t_33 };
}

pub fn k_strata_kernel_query_plan_type_stats_f425c5bc_l_16(mut cp_17: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_c9bbe0e9 {
let mut t_18: Tstrata_kernel_query_plan_FieldStats;
t_18 = k_strata_kernel_query_plan_field_stats_0de41159_u(cp_17, a0.clone());
return Tstd_Tuple2_c9bbe0e9 { f_0: a0, f_1: t_18 };
}

pub fn k_strata_kernel_query_plan_type_stats_f425c5bc_l_25(mut a0: Tstd_Tuple2_c9bbe0e9) -> u8 {
let mut t_26: u64;
let mut t_27: u64;
t_26 = a0.f_1.f_2.clone();
t_27 = a0.f_1.f_0;
return (((t_26) < (t_27)) as u8);
}

pub fn k_strata_kernel_query_plan_within_a5d8d58c_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_IndexBound, mut a2: Tstrata_types_IndexBound) -> u8 {
let mut t_0: Tstd_Ordering;
let mut r_1: u8;
let mut x_2: u8;
let mut t_3: Tstd_Ordering;
let mut r_4: u8;
let mut x_5: u8;
t_0 = k_strata_types_Value_cmp_bb1e0072_u(a0.clone(), a1.f_0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_1 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_1 = a1.f_1;
}
__nm_Tstd_Ordering::C2 => {
r_1 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = k_strata_types_Value_cmp_bb1e0072_u(a0, a2.f_0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_4 = a2.f_1;
}
__nm_Tstd_Ordering::C2 => {
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
return ((x_2) & (x_5));
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_156: Arc<Vec<Tstrata_types_StateNeed>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.f_1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_156 = k_strata_kernel_read_audience_needs_3570adbd_u_k27df10a0();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
let mut t_3: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_4: Tstd_Set_284063f7;
let mut t_5: Tstd_Set_284063f7;
let mut t_7: u64;
let mut t_8: u64;
let mut x_69: Tstd_Set_284063f7;
let mut r_127: Tstd_Set_284063f7;
let mut x_128: Tstd_Set_284063f7;
let mut t_129: Arc<Vec<Arc<String>>>;
let mut t_130: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_131: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_133: u64;
let mut t_134: u64;
v_2 = __f0;
t_3 = k_std_map_values_8f64977d(a0.f_6);
t_4 = k_std_set_empty_f00da84b();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.read.audience_needs");
let mut t_6: Tstrata_types_PolicyDef;
let mut t_10: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_Action;
let mut t_12: u8;
let mut r_68: Tstd_Set_284063f7;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_read_audience_needs_3570adbd_u_kd6f1e00c();
t_12 = k_std_set_has_996aac9e_u(t_10, t_6.f_3, t_11);
if (t_12) != 0 {
let mut r_15: u8;
let mut r_67: Tstd_Set_284063f7;
{ let __nm_s = t_6.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_13: Tstrata_types_ObjectTypeId;
v_13 = __f0;
r_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_13, a1.f_1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_15 = 1u8;
}
_ => {
r_15 = 0u8;
}
}
}
if (r_15) != 0 {
let mut r_66: Tstd_Set_284063f7;
{ let __nm_s = t_6.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = t_5;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_16: Tstrata_types_Expr;
let mut t_65: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>;
v_16 = __f0;
t_65 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_u_l_17(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_66 = k_strata_kernel_aggregates_walk_312ba010_u(v_16, t_65, t_5);
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
} else {
r_67 = t_5;
}
r_68 = r_67;
} else {
r_68 = t_5;
}
t_5 = r_68;
t_7 = (t_7).wrapping_add(1u64);
}
x_69 = t_5;
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_127 = x_69;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_70: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_71: Tstd_Set_284063f7;
let mut t_73: u64;
let mut t_74: u64;
v_70 = __f0;
t_71 = x_69;
t_73 = 0u64;
t_74 = (v_70.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.read.audience_needs");
let mut t_72: Tstrata_types_ScopedRole;
let mut t_76: u8;
let mut r_126: Tstd_Set_284063f7;
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = v_70[__nm_ix(t_73)].clone();
t_76 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_72.f_2, a1.f_1.clone());
if (t_76) != 0 {
let mut t_125: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>;
t_125 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_u_l_77(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_126 = k_strata_kernel_aggregates_walk_312ba010_u(t_72.f_3, t_125, t_71);
} else {
r_126 = t_71;
}
t_71 = r_126;
t_73 = (t_73).wrapping_add(1u64);
}
r_127 = t_71;
}
_ => {
__nm_trap();
}
}
}
x_128 = r_127;
t_129 = k_std_set_elements_d9bfcab4(x_128);
t_130 = k_strata_kernel_read_audience_needs_3570adbd_u_k27df10a0();
t_131 = t_130;
t_133 = 0u64;
t_134 = (t_129.len() as u64);
'l_L_135: loop {
__nm_tick("strata.kernel.read.audience_needs");
let mut t_132: Arc<String>;
let mut t_136: Tstrata_types_Result_b389dc1d;
let mut r_155: Arc<Vec<Tstrata_types_StateNeed>>;
if ((((t_133) >= (t_134)) as u8)) != 0 {
break 'l_L_135;
} else {
}
t_132 = t_129[__nm_ix(t_133)].clone();
t_136 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_132);
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_137: Tstrata_types_FieldId;
let mut t_138: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_139: Tstd_Option_0e9265c3;
let mut r_153: Arc<Vec<Tstrata_types_StateNeed>>;
v_137 = __f0;
t_138 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_139 = k_std_map_get_57f6cd71_u(t_138, v_2.f_2.clone(), v_137.clone());
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_153 = t_131;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_140: Tstrata_types_FieldDef;
let mut t_141: Tstrata_types_Value;
let mut r_152: Arc<Vec<Tstrata_types_StateNeed>>;
v_140 = __f0;
t_141 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), v_137);
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_146: Tstrata_types_RecordId;
let mut t_147: Tstd_Option_7c596d00;
let mut r_150: Arc<Vec<Tstrata_types_StateNeed>>;
v_146 = __f0;
t_147 = k_strata_kernel_types_FieldType_ref_target_01044950(v_140.f_2);
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_150 = t_131;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_148: Tstd_Tuple3_80823475;
let mut t_149: Tstrata_types_StateNeed;
v_148 = __f0;
t_149 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_148.f_0, v_146)) };
r_150 = { let mut __t = t_131; let __v = t_149; __nm_push("strata.kernel.read.audience_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
}
_ => {
r_152 = t_131;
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
r_155 = r_153;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_155 = t_131;
}
_ => {
__nm_trap();
}
}
}
t_131 = r_155;
t_133 = (t_133).wrapping_add(1u64);
}
r_156 = t_131;
}
_ => {
__nm_trap();
}
}
}
return r_156;
}

fn k_strata_kernel_read_audience_needs_3570adbd_u_k27df10a0__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_k27df10a0() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(5703634350451298732u64, "k_strata_kernel_read_audience_needs_3570adbd_u_k27df10a0", k_strata_kernel_read_audience_needs_3570adbd_u_k27df10a0__nm_init) }

fn k_strata_kernel_read_audience_needs_3570adbd_u_kd6f1e00c__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_kd6f1e00c() -> Tstrata_types_Action { __nm_konst(8204639634650229338u64, "k_strata_kernel_read_audience_needs_3570adbd_u_kd6f1e00c", k_strata_kernel_read_audience_needs_3570adbd_u_kd6f1e00c__nm_init) }

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_17(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_u_l_18(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_18(mut cp_20: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut r_64: Tstd_Set_284063f7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_24: Arc<String>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_24 = __f1;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_64 = k_std_set_insert_9d1a40e7_u(t_26, cp_20, v_24);
}
_ => {
r_64 = cp_20;
}
}
}
return r_64;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_77(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_u_l_78(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_78(mut cp_80: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut r_124: Tstd_Set_284063f7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_84: Arc<String>;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_84 = __f1;
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_124 = k_std_set_insert_9d1a40e7_u(t_86, cp_80, v_84);
}
_ => {
r_124 = cp_80;
}
}
}
return r_124;
}

pub fn k_strata_kernel_read_read_needs_155572f4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Option_bb81b09c;
t_0 = k_strata_kernel_read_read_needs_155572f4_u_kb1ba096e();
return k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(a0, a1, t_0);
}

fn k_strata_kernel_read_read_needs_155572f4_u_kb1ba096e__nm_init() -> Tstd_Option_bb81b09c {
return Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
}

pub fn k_strata_kernel_read_read_needs_155572f4_u_kb1ba096e() -> Tstd_Option_bb81b09c { __nm_konst(13797268956265030662u64, "k_strata_kernel_read_read_needs_155572f4_u_kb1ba096e", k_strata_kernel_read_read_needs_155572f4_u_kb1ba096e__nm_init) }

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ReadRequest, mut a2: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_21: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_0: Tstrata_types_QueryId;
let mut v_1: Tstd_Map_7ba94ddd;
let mut v_2: Tstd_Option_e029f5cd;
let mut v_3: Tstd_Option_05b8896e;
let mut t_4: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_5: Tstd_Option_deb6976a;
let mut r_7: Arc<Vec<Tstrata_types_StateNeed>>;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
v_3 = __f3;
t_4 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_5 = k_std_map_get_44a7418e_u(t_4, a0.f_8.clone(), v_0);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_7 = k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_kfae6d57b();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_6: Tstrata_types_QueryDef;
v_6 = __f0;
r_7 = k_strata_kernel_query_plan_named_needs_74e94e94_u(a0, v_6, v_1, v_2, v_3, a2);
}
_ => {
__nm_trap();
}
}
}
r_21 = r_7;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
let mut v_8: Tstrata_types_ObjectTypeId;
let mut v_9: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut r_20: Arc<Vec<Tstrata_types_StateNeed>>;
v_8 = __f0;
v_9 = __f1;
t_10 = __nm_bofu((((v_9.len() as u64)) as u128));
t_11 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_12 = __nm_ble(t_10, t_11);
if (t_12) != 0 {
let mut t_15: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>;
let mut t_16: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_17: u64;
let mut t_18: u64;
t_15 = { let __c0 = v_8; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_StateNeed { k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>) };
t_16 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_17 = 0u64;
t_18 = (v_9.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.read.read_needs_with_stats");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
{ let __v = (&*(t_15.clone()))(v_9[__nm_ix(t_17)].clone()); __nm_push("strata.kernel.read.read_needs_with_stats", &mut t_16, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
r_20 = t_16;
} else {
r_20 = k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_kfae6d57b();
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

fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_kfae6d57b__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_kfae6d57b() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(13462075036855994924u64, "k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_kfae6d57b", k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_kfae6d57b__nm_init) }

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_l_13(mut cp_14: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_StateNeed {
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(cp_14, a0)) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Timestamp, mut a2: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
let mut r_17: Tstd_Option_d7d56b19;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_17 = k_strata_kernel_retention_due_need_2ab47f41_u_k42ffb671();
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
let mut v_0: Tstrata_types_RetentionRule;
let mut r_16: Tstrata_types_StateNeed;
v_0 = __f0;
{ let __nm_s = v_0.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
let mut v_9: Tstrata_types_FieldId;
let mut t_10: Tstrata_types_IndexBound;
let mut t_11: i64;
let mut t_12: Tstrata_types_Value;
let mut t_13: Tstrata_types_IndexBound;
let mut t_14: Big;
let mut t_15: u32;
v_9 = __f0.clone();
t_10 = k_strata_kernel_retention_due_need_2ab47f41_u_k16534ef4();
t_11 = k_strata_kernel_retention_cutoff_c18b6553_u(v_0, a1);
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_11)) };
t_13 = Tstrata_types_IndexBound { f_0: t_12, f_1: 1u8 };
t_14 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_14.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_15 = ((__nm_btos(t_14)) as u32);
r_16 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(a0.f_0, v_9, t_10, t_13, 0u8, a2, t_15)) };
}
_ => {
let mut r_2: Tstd_Option_9c2dd50d;
let mut t_3: Big;
let mut t_4: u32;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_2 = k_strata_kernel_retention_due_need_2ab47f41_u_k2cb3513e();
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_1: Tstrata_types_IndexPosition;
v_1 = __f0;
r_2 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_1.f_1)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_4 = ((__nm_btos(t_3)) as u32);
r_16 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a0.f_0, r_2, t_4)) };
}
}
}
r_17 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(r_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_retention_due_need_2ab47f41_u_k16534ef4__nm_init() -> Tstrata_types_IndexBound {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: i64;
let mut t_3: Tstrata_types_Value;
t_0 = __nm_blit("9223372036854775808");
t_1 = __nm_bneg(t_0);
if (((__nm_blt(t_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_2 = ((__nm_btos(t_1)) as i64);
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_2)) };
return Tstrata_types_IndexBound { f_0: t_3, f_1: 1u8 };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_u_k16534ef4() -> Tstrata_types_IndexBound { __nm_konst(5997994547629905897u64, "k_strata_kernel_retention_due_need_2ab47f41_u_k16534ef4", k_strata_kernel_retention_due_need_2ab47f41_u_k16534ef4__nm_init) }

fn k_strata_kernel_retention_due_need_2ab47f41_u_k2cb3513e__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_u_k2cb3513e() -> Tstd_Option_9c2dd50d { __nm_konst(12641900175847995680u64, "k_strata_kernel_retention_due_need_2ab47f41_u_k2cb3513e", k_strata_kernel_retention_due_need_2ab47f41_u_k2cb3513e__nm_init) }

fn k_strata_kernel_retention_due_need_2ab47f41_u_k42ffb671__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_u_k42ffb671() -> Tstd_Option_d7d56b19 { __nm_konst(10415653887163302423u64, "k_strata_kernel_retention_due_need_2ab47f41_u_k42ffb671", k_strata_kernel_retention_due_need_2ab47f41_u_k42ffb671__nm_init) }

fn k_strata_kernel_retention_due_page_182e01fb_u_k1b7d6c2d__nm_init() -> Tstrata_types_Result_faa702cf {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
let mut t_1: Tstd_Option_7793767e;
let mut t_2: Tstrata_kernel_retention_DuePage;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_2 = Tstrata_kernel_retention_DuePage { f_0: t_0, f_1: t_1, f_2: 0u8 };
return Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_2)) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_k1b7d6c2d() -> Tstrata_types_Result_faa702cf { __nm_konst(1090831120827792704u64, "k_strata_kernel_retention_due_page_182e01fb_u_k1b7d6c2d", k_strata_kernel_retention_due_page_182e01fb_u_k1b7d6c2d__nm_init) }

fn k_strata_kernel_retention_due_page_182e01fb_u_k8a8efb0b__nm_init() -> Tstd_Option_7793767e {
return Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_k8a8efb0b() -> Tstd_Option_7793767e { __nm_konst(6849691847235387699u64, "k_strata_kernel_retention_due_page_182e01fb_u_k8a8efb0b", k_strata_kernel_retention_due_page_182e01fb_u_k8a8efb0b__nm_init) }

fn k_strata_kernel_retention_due_page_182e01fb_u_k99fcb1ca__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_k99fcb1ca() -> Tstrata_types_Value { __nm_konst(9677718336165038886u64, "k_strata_kernel_retention_due_page_182e01fb_u_k99fcb1ca", k_strata_kernel_retention_due_page_182e01fb_u_k99fcb1ca__nm_init) }

fn k_strata_kernel_retention_due_page_182e01fb_u_kd13fc41e__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_kd13fc41e() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(16766854218471151329u64, "k_strata_kernel_retention_due_page_182e01fb_u_kd13fc41e", k_strata_kernel_retention_due_page_182e01fb_u_kd13fc41e__nm_init) }

pub fn k_strata_kernel_retention_due_page_182e01fb_u_l_21(mut cp_22: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut r_25: u8;
{ let __nm_s = cp_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_23: Tstrata_types_RecordId;
let mut t_24: u64;
v_23 = __f0;
t_24 = a0.f_0.f_0;
r_25 = (((v_23.f_0) < (t_24)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_l_68(mut cp_69: Tstrata_types_ObjectTypeDef, mut cp_70: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_kernel_retention_ended_a1e8debd_u(cp_69, a0, cp_70);
}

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

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22(mut a0: u8) -> Arc<String> {
return k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a();
}

fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a() -> Arc<String> { __nm_konst(5474739828599386169u64, "k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a", k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init) }

pub fn k_strata_kernel_transition_decide_intent_e70eb5f4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_12: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u(a0.clone(), a1.clone(), a2, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
let mut t_2: Tstrata_types_Result_bf6b37d9;
let mut r_10: Tstrata_types_Result_0c0a3f10;
v_1 = __f0;
t_2 = k_strata_kernel_append_only_guard_35a2ce08_u(a0.clone(), a1, v_1.f_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_4: Tstd_Tuple2_e69f42ba;
let mut r_8: Tstrata_types_Result_0c0a3f10;
t_4 = k_strata_kernel_summary_maintain_32b32b98_u(a0, v_1.f_0);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_6: Tstd_Tuple2_4c634254;
t_6 = Tstd_Tuple2_4c634254 { f_0: t_4.f_1, f_1: v_1.f_1 };
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_6)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_7: Tstrata_types_DomainError;
v_7 = __f0;
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_8;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_9: Tstrata_types_DomainError;
v_9 = __f0;
r_10 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_11: Tstrata_types_DomainError;
v_11 = __f0;
r_12 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_516: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0.clone(), a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_DomainError;
t_2 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_3 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_4 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa();
t_5 = a0.f_0.f_0;
t_6 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd();
t_7 = a2.f_0.f_0;
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_5, &*{t_8});
t_10 = __nm_cat(t_4, &*{t_9});
t_11 = k_strata_kernel_transition_refuse_021db25a_u(t_2, t_3, t_10);
r_516 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_11)) };
} else {
r_516 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(a1, a2, a0, a3, a4);
}
return r_516;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_12: Tstrata_types_Result_bf6b37d9;
let mut r_515: Tstrata_types_Result_0c0a3f10;
let mut r_516: Tstrata_types_Result_0c0a3f10;
t_12 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u(a1.clone(), a2.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_515 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(a1, a0, a2, a3, a4);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_514: Tstrata_types_DomainError;
v_514 = __f0;
r_515 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_514)) };
}
_ => {
__nm_trap();
}
}
}
r_516 = r_515;
return r_516;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut r_83: Tstd_Option_5aae9829;
let mut x_84: Tstd_Option_5aae9829;
let mut r_89: Tstd_Option_1e1b3699;
let mut r_513: Tstrata_types_Result_0c0a3f10;
let mut r_515: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut v_14: Arc<String>;
let mut v_15: Tstrata_types_PrincipalId;
let mut t_16: Tstd_Tuple2_5c9deaf4;
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = Tstd_Tuple2_5c9deaf4 { f_0: v_14, f_1: v_15 };
r_83 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C1(t_16)) };
}
_ => {
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
}
}
x_84 = r_83;
{ let __nm_s = x_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
r_89 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut v_85: Tstd_Tuple2_5c9deaf4;
let mut t_86: Tstd_Option_ac72a09a;
let mut r_88: Tstd_Option_1e1b3699;
v_85 = __f0.clone();
t_86 = k_strata_kernel_agents_agent_named_60dd6bb0(v_85.f_1.clone());
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_88 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_88 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_85.f_1)) };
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
{ let __nm_s = r_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_513 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(a0, x_84, a2, a3, a4, a1);
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_505: Tstrata_types_PrincipalId;
let mut t_506: Tstrata_types_ErrorKind;
let mut t_507: Arc<String>;
let mut t_508: Arc<String>;
let mut t_509: Arc<String>;
let mut t_510: Arc<String>;
let mut t_511: Arc<String>;
let mut t_512: Tstrata_types_DomainError;
v_505 = __f0;
t_506 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392();
t_507 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2();
t_508 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9();
t_509 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2();
t_510 = __nm_cat(v_505.f_0, &*{t_509});
t_511 = __nm_cat(t_508, &*{t_510});
t_512 = k_strata_kernel_transition_refuse_021db25a_u(t_506, t_507, t_511);
r_513 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_512)) };
}
_ => {
__nm_trap();
}
}
}
r_515 = r_513;
return r_515;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(mut v_101: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a1: Tstrata_types_Intent, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut x_145: Tstrata_kernel_rules_Lookup;
let mut x_146: Tstrata_kernel_transition_Draft;
let mut r_492: Tstrata_types_Result_0c0a3f10;
let mut r_494: Tstrata_types_Result_0c0a3f10;
x_145 = Tstrata_kernel_rules_Lookup { f_0: v_101.clone(), f_1: a0.f_2.clone() };
x_146 = k_strata_kernel_transition_Draft_new_92826f61_u(v_101.clone(), a2.clone(), x_145.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut r_149: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("handled above"))});
r_492 = r_149;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
let mut v_150: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut v_151: Tstd_Option_5fb31810;
let mut v_152: Tstrata_types_ExistingData;
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o11(x_146, x_145, v_150, v_151, v_152, a3, a2);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
let mut v_163: Tstrata_types_PrincipalId;
let mut v_164: Tstrata_types_RoleId;
v_163 = __f0;
v_164 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o12(x_146, v_163, v_164, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
let mut v_175: Tstrata_types_PrincipalId;
let mut v_176: Tstrata_types_RoleId;
let mut v_177: Tstrata_types_ObjectTypeId;
let mut v_178: Tstrata_types_Expr;
v_175 = __f0;
v_176 = __f1;
v_177 = __f2;
v_178 = __f3;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o13(x_146, v_175, v_176, v_177, v_178, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
let mut v_189: Tstrata_types_PrincipalId;
let mut v_190: Tstrata_types_RoleId;
v_189 = __f0;
v_190 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o14(x_146, v_189, v_190, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
let mut v_201: Tstrata_types_TeamId;
let mut v_202: Arc<String>;
v_201 = __f0;
v_202 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o15(x_146, v_201, v_202, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
let mut v_213: Tstrata_types_TeamId;
let mut v_214: Tstrata_types_RoleId;
v_213 = __f0;
v_214 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o16(x_146, v_213, v_214, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
let mut v_225: Tstrata_types_TeamId;
let mut v_226: Tstrata_types_RoleId;
v_225 = __f0;
v_226 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o17(x_146, v_225, v_226, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
let mut v_237: Tstrata_types_TeamId;
let mut v_238: Tstrata_types_PrincipalId;
v_237 = __f0;
v_238 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o18(x_146, v_237, v_238, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
let mut v_249: Tstrata_types_TeamId;
let mut v_250: Tstrata_types_PrincipalId;
v_249 = __f0;
v_250 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o19(x_146, v_249, v_250, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
let mut v_261: Tstrata_types_InvitationId;
let mut v_262: Arc<String>;
let mut v_263: Tstd_Set_a4e5261e;
v_261 = __f0;
v_262 = __f1;
v_263 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o20(x_146, v_261, v_262, v_263, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C11(__f0) => {
let mut v_274: Tstrata_types_InvitationId;
v_274 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o21(x_146, v_274, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C12(__f0) => {
let mut v_285: Tstrata_types_InvitationId;
v_285 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o22(x_146, v_285, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_296: Tstrata_types_ObjectTypeId;
let mut v_297: Tstd_Map_53439446;
v_296 = __f0;
v_297 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o23(x_146, x_145, v_296, v_297, a2, a3);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
let mut v_308: Tstrata_types_ObjectTypeId;
let mut v_309: Tstrata_types_RecordId;
let mut v_310: Tstd_Map_53439446;
let mut v_311: Tstd_Option_dc91a3d8;
v_308 = __f0;
v_309 = __f1;
v_310 = __f2;
v_311 = __f3;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o24(x_146, x_145, v_308, v_309, v_310, v_311, a2, a3);
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
let mut v_322: Tstrata_types_ObjectTypeId;
let mut v_323: Tstrata_types_RecordId;
let mut v_324: Tstd_Option_dc91a3d8;
v_322 = __f0;
v_323 = __f1;
v_324 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o25(x_146, x_145, v_322, v_323, v_324, a2, a3);
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
let mut v_335: Tstrata_types_PrincipalId;
let mut v_336: Tstd_Option_e247e6e2;
let mut v_337: Tstd_Option_9c2dd50d;
let mut v_338: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut v_339: Arc<Vec<Tstrata_types_InvitationId>>;
v_335 = __f0;
v_336 = __f1;
v_337 = __f2;
v_338 = __f3;
v_339 = __f4;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o26(x_146, x_145, v_335, v_336, v_337, v_338, v_339, a2, a3);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
let mut v_350: Tstrata_types_SettingId;
let mut v_351: Tstrata_types_SettingLevel;
let mut v_352: Tstd_Option_55a4d743;
let mut v_353: Tstd_Option_c822ccc5;
let mut v_354: u64;
v_350 = __f0;
v_351 = __f1;
v_352 = __f2;
v_353 = __f3;
v_354 = __f4;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o27(v_101, a2, v_350, v_351, v_352, v_353, v_354, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_369: Tstrata_types_TenantOperationId;
let mut v_370: Tstd_Map_7ba94ddd;
let mut v_371: Arc<String>;
let mut x_372: Tstrata_types_Result_738e0f60;
let mut r_375: Tstrata_types_Result_738e0f60;
let mut r_379: Tstrata_types_Result_0c0a3f10;
v_369 = __f0;
v_370 = __f1;
v_371 = __f2;
x_372 = k_strata_kernel_operations_invoke_e24596bf_u(v_101, a0.f_2, a2.clone(), v_369, v_370, v_371);
{ let __nm_s = x_372;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_373: Tstrata_types_TransitionResult;
v_373 = __f0;
r_375 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, v_373);
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_374: Tstrata_types_DomainError;
v_374 = __f0;
r_375 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_374)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_376: Tstrata_types_TransitionResult;
let mut t_377: Tstd_Tuple2_4c634254;
v_376 = __f0;
t_377 = Tstd_Tuple2_4c634254 { f_0: v_376, f_1: a3 };
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_377)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_378: Tstrata_types_DomainError;
v_378 = __f0;
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_379;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
let mut v_380: Arc<Vec<Tstrata_types_LedgerPostingRequest>>;
v_380 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o28(a0, v_380, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
let mut v_395: Tstrata_types_LedgerTransaction;
v_395 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o29(a0, v_395, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
let mut v_410: Tstrata_types_LedgerUnit;
let mut v_411: Tstrata_types_Timestamp;
v_410 = __f0;
v_411 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o30(a0, v_410, v_411, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
let mut v_426: Tstrata_types_ObjectTypeId;
let mut v_427: Arc<Vec<Tstrata_types_RecordId>>;
v_426 = __f0;
v_427 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o31(x_145, a2, v_426, v_427, x_146, a3);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
let mut v_442: Tstrata_types_ObjectTypeId;
let mut v_443: Tstd_Option_9c2dd50d;
v_442 = __f0;
v_443 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o32(x_145, v_101, a2, v_442, v_443, x_146, a3);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
let mut v_461: Tstrata_types_HeldChange;
let mut v_462: Tstrata_types_CapabilityName;
let mut v_463: Tstd_Option_1e1b3699;
let mut t_464: Tstd_Option_f944c8a9;
let mut t_465: Tstrata_types_Result_738e0f60;
let mut r_469: Tstrata_types_Result_0c0a3f10;
v_461 = __f0;
v_462 = __f1;
v_463 = __f2;
t_464 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
t_465 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_461, v_462, t_464, v_463);
{ let __nm_s = t_465;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_466: Tstrata_types_TransitionResult;
let mut t_467: Tstd_Tuple2_4c634254;
v_466 = __f0;
t_467 = Tstd_Tuple2_4c634254 { f_0: v_466, f_1: a3 };
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_467)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_468: Tstrata_types_DomainError;
v_468 = __f0;
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_468)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_469;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
let mut v_470: Tstrata_types_HeldOperationId;
let mut v_471: Tstrata_types_HoldDecision;
let mut v_472: u64;
let mut v_473: Tstd_Option_ac72a09a;
let mut t_474: Tstrata_types_Result_738e0f60;
let mut r_478: Tstrata_types_Result_0c0a3f10;
v_470 = __f0;
v_471 = __f1;
v_472 = __f2;
v_473 = __f3;
t_474 = k_strata_kernel_holds_decide_2123c8c5_u(a0, v_101, a2, a3.clone(), v_470, v_471, v_472, v_473);
{ let __nm_s = t_474;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_475: Tstrata_types_TransitionResult;
let mut t_476: Tstd_Tuple2_4c634254;
v_475 = __f0;
t_476 = Tstd_Tuple2_4c634254 { f_0: v_475, f_1: a3 };
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_476)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_477: Tstrata_types_DomainError;
v_477 = __f0;
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_477)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_478;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
let mut v_479: Tstrata_types_PrincipalId;
let mut v_480: Tstrata_types_RoleId;
let mut v_481: Tstrata_types_ObjectTypeId;
v_479 = __f0;
v_480 = __f1;
v_481 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o33(x_146, v_479, v_480, v_481, x_145, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_494 = r_492;
return r_494;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(mut a0: Tstrata_types_State, mut x_84: Tstd_Option_5aae9829, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8, mut a1: Tstrata_types_Intent) -> Tstrata_types_Result_0c0a3f10 {
let mut r_504: Tstrata_types_Result_0c0a3f10;
let mut r_513: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_504 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o3(x_84, a2, a3);
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_101: Tstrata_types_TenantState;
v_101 = __f0.clone();
r_504 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(x_84, v_101, a2, a4, a1, a0, a3);
}
_ => {
__nm_trap();
}
}
}
r_513 = r_504;
return r_513;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(mut x_84: Tstd_Option_5aae9829, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_503: Tstrata_types_Result_0c0a3f10;
let mut r_504: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
r_503 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(v_101, a2, a4, a1, a0, a3);
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut t_499: Tstrata_types_ErrorKind;
let mut t_500: Arc<String>;
let mut t_501: Arc<String>;
let mut t_502: Tstrata_types_DomainError;
t_499 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f();
t_500 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1();
t_501 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b();
t_502 = k_strata_kernel_transition_refuse_021db25a_u(t_499, t_500, t_501);
r_503 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_502)) };
}
_ => {
__nm_trap();
}
}
}
r_504 = r_503;
return r_504;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_102: u8;
let mut t_103: u8;
let mut r_497: Tstrata_types_Result_0c0a3f10;
let mut r_503: Tstrata_types_Result_0c0a3f10;
t_102 = k_strata_types_TenantId_eq_dc38ce95_u(v_101.f_0.clone(), a2.f_0.clone());
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
let mut t_104: Tstrata_types_ErrorKind;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_types_DomainError;
t_104 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_105 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_106 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce();
t_107 = k_strata_kernel_transition_refuse_021db25a_u(t_104, t_105, t_106);
r_497 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_107)) };
} else {
r_497 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(a4, a2, v_101, a1, a0, a3);
}
r_503 = r_497;
return r_503;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(mut a4: u8, mut a2: Tstrata_types_Context, mut v_101: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_130: Tstd_Option_db2de815;
let mut r_496: Tstrata_types_Result_0c0a3f10;
let mut r_497: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(a2.clone(), v_101.clone(), a1.clone(), a0.clone(), a3.clone());
} else {
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_496 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(a4, a1, v_101, a2, a0, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_495: Tstrata_types_Result_0c0a3f10;
v_495 = __f0;
r_496 = v_495;
}
_ => {
__nm_trap();
}
}
}
r_497 = r_496;
return r_497;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(mut a2: Tstrata_types_Context, mut v_101: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut r_129: Tstd_Option_db2de815;
let mut r_130: Tstd_Option_db2de815;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_129 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_108: Tstrata_types_AgentCall;
let mut t_109: Tstrata_types_Result_43d5a869;
let mut r_128: Tstd_Option_db2de815;
v_108 = __f0.clone();
t_109 = k_strata_kernel_agents_gate_3956e953_u(v_101.clone(), a2.clone(), v_108, a1.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_43d5a869::C0(__f0) => {
let mut v_110: Tstrata_kernel_agents_Gate;
let mut r_125: Tstd_Option_db2de815;
v_110 = __f0;
{ let __nm_s = v_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_agents_Gate::C0 => {
r_125 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstrata_kernel_agents_Gate::C1(__f0) => {
let mut v_111: Tstrata_types_CapabilityName;
let mut t_112: Tstd_Option_78041ebc;
let mut r_124: Tstrata_types_Result_0c0a3f10;
v_111 = __f0;
t_112 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
let mut r_113: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("the gate holds a holdable change"))});
r_124 = r_113;
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_114: Tstrata_types_HeldChange;
let mut t_115: Tstd_Option_e1c79640;
let mut r_117: Tstd_Option_f944c8a9;
let mut t_118: Tstd_Option_1e1b3699;
let mut t_119: Tstrata_types_Result_738e0f60;
let mut r_123: Tstrata_types_Result_0c0a3f10;
v_114 = __f0;
t_115 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_114.clone());
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_117 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_116: Tstrata_types_HoldRule;
v_116 = __f0;
r_117 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_116.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_118 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_119 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_114, v_111, r_117, t_118);
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_120: Tstrata_types_TransitionResult;
let mut t_121: Tstd_Tuple2_4c634254;
v_120 = __f0;
t_121 = Tstd_Tuple2_4c634254 { f_0: v_120, f_1: a3 };
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_121)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_122: Tstrata_types_DomainError;
v_122 = __f0;
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_122)) };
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
r_125 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_124)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_125;
}
__nm_Tstrata_types_Result_43d5a869::C1(__f0) => {
let mut v_126: Tstrata_types_DomainError;
let mut t_127: Tstrata_types_Result_0c0a3f10;
v_126 = __f0;
t_127 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_126)) };
r_128 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(t_127)) };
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
r_130 = r_129;
return r_130;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(mut a4: u8, mut a1: Tstrata_types_Intent, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_144: Tstd_Option_db2de815;
let mut r_494: Tstrata_types_Result_0c0a3f10;
let mut r_496: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(a1.clone(), v_101.clone(), a2.clone(), a0.clone(), a3.clone());
} else {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_494 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(v_101, a0, a2, a1, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_493: Tstrata_types_Result_0c0a3f10;
v_493 = __f0;
r_494 = v_493;
}
_ => {
__nm_trap();
}
}
}
r_496 = r_494;
return r_496;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(mut a1: Tstrata_types_Intent, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut t_131: Tstd_Option_78041ebc;
let mut r_143: Tstd_Option_db2de815;
let mut r_144: Tstd_Option_db2de815;
t_131 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
r_143 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_132: Tstrata_types_HeldChange;
let mut t_133: Tstd_Option_e1c79640;
let mut r_142: Tstd_Option_db2de815;
v_132 = __f0;
t_133 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_132.clone());
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_142 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_134: Tstrata_types_HoldRule;
let mut t_135: Tstd_Option_f944c8a9;
let mut t_136: Tstd_Option_1e1b3699;
let mut t_137: Tstrata_types_Result_738e0f60;
let mut r_141: Tstrata_types_Result_0c0a3f10;
v_134 = __f0;
t_135 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_134.f_0)) };
t_136 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_137 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_132, v_134.f_4, t_135, t_136);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_138: Tstrata_types_TransitionResult;
let mut t_139: Tstd_Tuple2_4c634254;
v_138 = __f0;
t_139 = Tstd_Tuple2_4c634254 { f_0: v_138, f_1: a3 };
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_139)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_140: Tstrata_types_DomainError;
v_140 = __f0;
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_140)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_141)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
return r_144;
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

pub fn k_strata_kernel_transition_transition_3bc2a4c6_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Map_59c400e5;
let mut t_1: Tstd_Map_3fb0a56e;
let mut t_2: Tstd_Map_f6f6da5f;
let mut t_3: Tstrata_kernel_evolution_PinBook;
let mut t_4: Tstrata_types_Result_0c0a3f10;
let mut r_7: Tstrata_types_Result_738e0f60;
t_0 = k_std_map_empty_8547e1e9();
t_1 = k_std_map_empty_1508a53d();
t_2 = k_std_map_empty_4822490b();
t_3 = Tstrata_kernel_evolution_PinBook { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = k_strata_kernel_transition_transition_pinn_cb4d19b3_u(a0, a1, a2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_5: Tstd_Tuple2_4c634254;
v_5 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_5.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_6: Tstrata_types_DomainError;
v_6 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_transition_transition_pinn_cb4d19b3_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
return k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 1u8);
}

pub fn k_strata_kernel_transition_transition_unhe_f2afef14_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_3: Tstrata_types_Result_738e0f60;
t_0 = k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 0u8);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
v_1 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_1.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_2: Tstrata_types_DomainError;
v_2 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

