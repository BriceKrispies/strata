#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_strata_kernel_automation::*;
use nma_strata_kernel_debug::*;
use nma_strata_kernel_expr_cyc::*;
use nma_strata_kernel_intent::*;
use nma_strata_kernel_json::*;
use nma_strata_kernel_limits::*;
use nma_strata_kernel_model::*;
use nma_strata_kernel_model_core::*;
use nma_strata_kernel_schema::*;
use nma_strata_kernel_scoped::*;
use nma_strata_kernel_state::*;
use nma_strata_kernel_types::*;
use nma_strata_types::*;

#[derive(Clone)]
pub struct Tstd_Map_1853843c {
pub f_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>,
}

impl Tstd_Map_1853843c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_1853843c { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_4d2b4fbd {
C0,
C1(Tstrata_kernel_query_plan_QueryPlan),
}
#[derive(Clone)]
pub struct Tstd_Option_4d2b4fbd { pub v: Arc<__nm_Tstd_Option_4d2b4fbd> }

impl Tstd_Option_4d2b4fbd {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_51a4190c {
C0,
C1(Tstd_Tuple2_059acdc9),
}
#[derive(Clone)]
pub struct Tstd_Option_51a4190c { pub v: Arc<__nm_Tstd_Option_51a4190c> }

impl Tstd_Option_51a4190c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) } }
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
pub enum __nm_Tstd_Option_cd91190e {
C0,
C1(Tstrata_kernel_query_plan_IndexPlan),
}
#[derive(Clone)]
pub struct Tstd_Option_cd91190e { pub v: Arc<__nm_Tstd_Option_cd91190e> }

impl Tstd_Option_cd91190e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_d8ae6517 {
C0,
C1(Tstrata_kernel_query_plan_Probe),
}
#[derive(Clone)]
pub struct Tstd_Option_d8ae6517 { pub v: Arc<__nm_Tstd_Option_d8ae6517> }

impl Tstd_Option_d8ae6517 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) } }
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
pub enum __nm_Tstd_Option_e957be88 {
C0,
C1(Tstrata_kernel_query_plan_Operand),
}
#[derive(Clone)]
pub struct Tstd_Option_e957be88 { pub v: Arc<__nm_Tstd_Option_e957be88> }

impl Tstd_Option_e957be88 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_ff2f1b3a {
C0,
C1(Tstrata_kernel_query_plan_Collector),
}
#[derive(Clone)]
pub struct Tstd_Option_ff2f1b3a { pub v: Arc<__nm_Tstd_Option_ff2f1b3a> }

impl Tstd_Option_ff2f1b3a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_00b809ce {
pub f_0: Tstrata_types_Result_b82adcc2,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_00b809ce {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_00b809ce { f_0: Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(Tstd_Tuple2_40a9dfb6 { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_059acdc9 {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_query_plan_Atom,
}

impl Tstd_Tuple2_059acdc9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_059acdc9 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0c6e025a {
pub f_0: Tstrata_types_Result_9e232d0a,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_0c6e025a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0c6e025a { f_0: Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(Tstd_Tuple3_1269ca4c { f_0: Tstd_Set_bfa29576 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_16e3b55b {
pub f_0: Tstrata_types_Result_ead41353,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_16e3b55b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_16e3b55b { f_0: Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_17d1bb08 {
pub f_0: Tstrata_types_Result_05a9ac21,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_17d1bb08 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_17d1bb08 { f_0: Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(Tstd_Tuple3_e033cffc { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_1aab4c24 {
pub f_0: Tstd_Option_4d2b4fbd,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstd_Tuple2_1aab4c24 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_1aab4c24 { f_0: Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) }, f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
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
pub struct Tstd_Tuple2_3e60253a {
pub f_0: Tstrata_types_CmpOp,
pub f_1: Tstrata_kernel_query_plan_Operand,
}

impl Tstd_Tuple2_3e60253a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e60253a { f_0: Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) }, f_1: Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5333032e {
pub f_0: Tstrata_kernel_query_plan_End,
pub f_1: Tstd_Tuple6_f3d756e4,
}

impl Tstd_Tuple2_5333032e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5333032e { f_0: Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) }, f_1: Tstd_Tuple6_f3d756e4 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: 0u32, f_3: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_4: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_5: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_59943b88 {
pub f_0: Tstrata_types_Result_7c8f0d18,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_59943b88 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_59943b88 { f_0: Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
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
pub struct Tstd_Tuple2_cb0ad4a2 {
pub f_0: Tstd_Set_434a496e,
pub f_1: Tstrata_kernel_query_plan_Collector,
}

impl Tstd_Tuple2_cb0ad4a2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_cb0ad4a2 { f_0: Tstd_Set_434a496e { f_0: Arc::new(Vec::new()) }, f_1: Tstrata_kernel_query_plan_Collector { f_0: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_434a496e { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_ce3ae208 {
pub f_0: Tstrata_types_Result_c4a3b3f7,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_ce3ae208 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_ce3ae208 { f_0: Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_db21e8b9 {
pub f_0: Tstrata_types_Result_b4953279,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_db21e8b9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_db21e8b9 { f_0: Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e26fc650 {
pub f_0: Tstrata_types_Result_819c7092,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_e26fc650 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e26fc650 { f_0: Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(Tstd_Tuple2_5333032e { f_0: Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) }, f_1: Tstd_Tuple6_f3d756e4 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: 0u32, f_3: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_4: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_5: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) } } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e4792496 {
pub f_0: Tstd_Option_cd91190e,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstd_Tuple2_e4792496 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e4792496 { f_0: Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) }, f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f9962bfe {
pub f_0: Tstrata_types_Result_41d419d2,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_f9962bfe {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f9962bfe { f_0: Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_ffa61582 {
pub f_0: Tstrata_types_Result_65680078,
pub f_1: Tstd_Option_ff2f1b3a,
}

impl Tstd_Tuple2_ffa61582 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_ffa61582 { f_0: Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(Tstrata_types_ReadResult { f_0: Arc::new(Vec::new()), f_1: Tstrata_types_StateRevision { f_0: 0u64 }, f_2: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_3: Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) }, f_4: Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C0) } })) }, f_1: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } }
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
pub struct Tstd_Tuple6_f3d756e4 {
pub f_0: Arc<Vec<Tstrata_kernel_query_plan_Stream>>,
pub f_1: Arc<Vec<Tstrata_types_Record>>,
pub f_2: u32,
pub f_3: Tstd_Option_7793767e,
pub f_4: Tstd_Option_7793767e,
pub f_5: Tstd_Option_7793767e,
}

impl Tstd_Tuple6_f3d756e4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple6_f3d756e4 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: 0u32, f_3: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_4: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_5: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Atom {
C0(Tstrata_kernel_query_plan_Operand),
C1(Tstrata_kernel_query_plan_Probe),
C2(Tstrata_types_CmpOp, Tstrata_kernel_query_plan_Operand),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Atom { pub v: Arc<__nm_Tstrata_kernel_query_plan_Atom> }

impl Tstrata_kernel_query_plan_Atom {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Collector {
pub f_0: Tstd_Set_284063f7,
pub f_1: Tstd_Set_434a496e,
}

impl Tstrata_kernel_query_plan_Collector {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Collector { f_0: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_434a496e { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_End {
C0,
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_End { pub v: Arc<__nm_Tstrata_kernel_query_plan_End> }

impl Tstrata_kernel_query_plan_End {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) } }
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
pub struct Tstrata_kernel_query_plan_IndexPlan {
pub f_0: Tstrata_types_FieldId,
pub f_1: Tstrata_kernel_query_plan_Probe,
pub f_2: Tstrata_kernel_query_plan_PlanOrder,
}

impl Tstrata_kernel_query_plan_IndexPlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Operand {
C0(Tstrata_types_Value),
C1(Arc<String>),
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Operand { pub v: Arc<__nm_Tstrata_kernel_query_plan_Operand> }

impl Tstrata_kernel_query_plan_Operand {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_PlanOrder {
C0,
C1(u8),
C2(Arc<String>, u8),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_PlanOrder { pub v: Arc<__nm_Tstrata_kernel_query_plan_PlanOrder> }

impl Tstrata_kernel_query_plan_PlanOrder {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Probe {
C0(Tstrata_kernel_query_plan_Operand),
C1(Arc<Vec<Tstrata_types_Value>>),
C2(Arc<String>),
C3(Arc<Vec<Tstd_Tuple2_3e60253a>>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Probe { pub v: Arc<__nm_Tstrata_kernel_query_plan_Probe> }

impl Tstrata_kernel_query_plan_Probe {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_QueryPlan {
C0,
C1(Tstrata_kernel_query_plan_IndexPlan),
C2(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_QueryPlan { pub v: Arc<__nm_Tstrata_kernel_query_plan_QueryPlan> }

impl Tstrata_kernel_query_plan_QueryPlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Reader {
pub f_0: Tstrata_kernel_rules_Lookup,
pub f_1: Tstrata_types_Context,
pub f_2: Tstd_Set_a4e5261e,
pub f_3: Tstd_Map_7ba94ddd,
pub f_4: Tstd_Option_ff2f1b3a,
}

impl Tstrata_kernel_query_plan_Reader {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } }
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
pub struct Tstrata_kernel_query_plan_Stream {
pub f_0: Tstrata_types_IndexBound,
pub f_1: Tstrata_types_IndexBound,
pub f_2: Tstd_Option_7793767e,
pub f_3: Arc<Vec<Tstrata_types_Record>>,
pub f_4: u8,
}

impl Tstrata_kernel_query_plan_Stream {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Stream { f_0: Tstrata_types_IndexBound { f_0: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_1: 0u8 }, f_1: Tstrata_types_IndexBound { f_0: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_1: 0u8 }, f_2: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_3: Arc::new(Vec::new()), f_4: 0u8 } }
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
pub enum __nm_Tstrata_types_Result_475e6759 {
C0(Arc<Vec<Tstrata_kernel_query_plan_Stream>>),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_475e6759 { pub v: Arc<__nm_Tstrata_types_Result_475e6759> }

impl Tstrata_types_Result_475e6759 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_819c7092 {
C0(Tstd_Tuple2_5333032e),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_819c7092 { pub v: Arc<__nm_Tstrata_types_Result_819c7092> }

impl Tstrata_types_Result_819c7092 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(Tstd_Tuple2_5333032e { f_0: Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) }, f_1: Tstd_Tuple6_f3d756e4 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: 0u32, f_3: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_4: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_5: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) } } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e38d6b4c {
C0(Tstrata_kernel_query_plan_QueryPlan),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e38d6b4c { pub v: Arc<__nm_Tstrata_types_Result_e38d6b4c> }

impl Tstrata_types_Result_e38d6b4c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e4ffcd7d {
C0(Tstrata_kernel_query_plan_IndexPlan),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e4ffcd7d { pub v: Arc<__nm_Tstrata_types_Result_e4ffcd7d> }

impl Tstrata_types_Result_e4ffcd7d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } })) } }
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
let mut t_5: Arc<dyn Fn(Tstrata_types_CmpOp) -> u8> = (Arc::new(|_p0: Tstrata_types_CmpOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>);
let mut t_6: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> = (Arc::new(|_p0: Tstrata_kernel_query_plan_Operand| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>);
let mut r_9: u8 = 0u8;
t_5 = (&*(cp_4))(cp_3.f_0);
t_6 = (&*(t_5))(a0.f_0);
if (t_6) != 0 {
t_8 = (&*(cp_7))(cp_3.f_1);
r_9 = (&*(t_8))(a0.f_1);
} else {
r_9 = 0u8;
}
return r_9;
}

pub fn k_std_array_any_cd89bbec_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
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

pub fn k_std_array_bsearch_b81fc6a1_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a3: Tstrata_types_FieldId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_3e771657_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_3e771657_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a3: Tstrata_types_FieldId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId> = (Arc::new(|_p0: Tstd_Tuple2_c9bbe0e9| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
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

pub fn k_std_array_concat_e10d104d_u(mut a0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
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

pub fn k_std_array_filter_59a5e8fa_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_59a5e8fa_u_kb0d60501();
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

fn k_std_array_filter_59a5e8fa_u_kb0d60501__nm_init() -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
return Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
}

pub fn k_std_array_filter_59a5e8fa_u_kb0d60501() -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> { __nm_konst(16997801551142008703u64, "k_std_array_filter_59a5e8fa_u_kb0d60501", k_std_array_filter_59a5e8fa_u_kb0d60501__nm_init) }

pub fn k_std_array_insert_at_be62f8a2_u(mut a0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a1: Big, mut a2: Tstd_Tuple2_c9bbe0e9) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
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
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_5: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_6: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_3e60253a| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>);
let mut t_11: Big = Big::default();
let mut t_12: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("std.eq.array");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
if (t_5.f_0) != 0 {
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

pub fn k_std_fst_f0eba4ae(mut a0: Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId {
return a0.f_0;
}

fn k_std_map_empty_c746780d__nm_init() -> Tstd_Map_1853843c {
return k_std_map_empty_c746780d_k70ac766d();
}

pub fn k_std_map_empty_c746780d() -> Tstd_Map_1853843c { __nm_konst(11609048726390684893u64, "k_std_map_empty_c746780d", k_std_map_empty_c746780d__nm_init) }

fn k_std_map_empty_c746780d_k70ac766d__nm_init() -> Tstd_Map_1853843c {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
return Tstd_Map_1853843c { f_0: t_0 };
}

pub fn k_std_map_empty_c746780d_k70ac766d() -> Tstd_Map_1853843c { __nm_konst(12118686571631764101u64, "k_std_map_empty_c746780d_k70ac766d", k_std_map_empty_c746780d_k70ac766d__nm_init) }

pub fn k_std_map_entries_192c32de(mut a0: Tstd_Map_1853843c) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
return a0.f_0;
}

pub fn k_std_map_get_beae0477_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId) -> Tstd_Option_c7491922 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
let mut r_6: Tstd_Option_c7491922 = Tstd_Option_c7491922::__nm_zero();
x_0 = k_std_map_search_39e94165_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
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

pub fn k_std_map_insert_d3059cad_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_kernel_query_plan_FieldStats) -> Tstd_Map_1853843c {
let mut x_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_192c32de(a1.clone());
x_1 = k_std_map_search_39e94165_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_c9bbe0e9 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_c9bbe0e9 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_be62f8a2_u(x_0, t_8, t_9);
}
return Tstd_Map_1853843c { f_0: r_10 };
}

pub fn k_std_map_of_entries_b7e26fff_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>) -> Tstd_Map_1853843c {
let mut t_0: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut t_1: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut t_2: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_empty_c746780d();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.of_entries");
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

pub fn k_std_map_search_39e94165_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId> = (Arc::new(|_p0: Tstd_Tuple2_c9bbe0e9| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> Tstrata_types_FieldId { k_std_fst_f0eba4ae(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>) };
t_1 = k_std_map_entries_192c32de(a1);
return k_std_array_bsearch_b81fc6a1_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Principal, mut a3: Tstd_Set_a4e5261e, mut a4: Tstd_Option_28e54c83) -> Tstrata_kernel_query_plan_Collector {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_6: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_22: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_23: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_28: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_30: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_31: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut x_35: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_37: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_38: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_47: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_52: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_53: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_54: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_55: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_59: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_60: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_61: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_67: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_68: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_69: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_2 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0;
t_1 = k_std_set_empty_f00da84b();
r_2 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_0, t_1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = k_std_map_values_8f64977d(a0.f_6.clone());
t_5 = x_3;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_10 = __f0;
r_12 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_10, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_12 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_11 = __f0;
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_14 = k_std_set_has_4580e789_u(t_13, a3.clone(), t_6.f_1);
t_15 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8();
t_17 = k_std_set_has_996aac9e_u(t_15, t_6.f_3, t_16);
t_18 = ((t_14) & (t_17));
t_19 = ((r_12) & (t_18));
if (t_19) != 0 {
{ let __nm_s = t_6.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_21 = t_5;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_20 = __f0;
r_21 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_20, t_5);
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
} else {
r_22 = t_5;
}
t_5 = r_22;
t_7 = (t_7).wrapping_add(1u64);
}
x_23 = t_5;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_54 = x_23;
}
__nm_Tstrata_types_Principal::C1 => {
r_54 = x_23;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_24 = __f0;
t_27 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_28 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_24);
t_29 = k_std_array_filter_718768e5_u(t_27, t_28);
t_30 = x_23;
t_32 = 0u64;
t_33 = (t_29.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_29[__nm_ix(t_32)].clone();
x_35 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_31.f_3, t_30);
t_36 = k_std_map_values_8f64977d(a0.f_6.clone());
t_37 = x_35;
t_39 = 0u64;
t_40 = (t_36.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_36[__nm_ix(t_39)].clone();
{ let __nm_s = t_38.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_42 = __f0;
r_44 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_42, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_44 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_44 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_43 = __f0;
r_44 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_45 = k_strata_types_RoleId_eq_72a603d0_u(t_38.f_1, t_31.f_1.clone());
t_46 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8();
t_48 = k_std_set_has_996aac9e_u(t_46, t_38.f_3, t_47);
t_49 = ((t_45) & (t_48));
t_50 = ((r_44) & (t_49));
if (t_50) != 0 {
{ let __nm_s = t_38.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_52 = t_37;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_51 = __f0;
r_52 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_51, t_37);
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = t_37;
}
t_37 = r_53;
t_39 = (t_39).wrapping_add(1u64);
}
t_30 = t_37;
t_32 = (t_32).wrapping_add(1u64);
}
r_54 = t_30;
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = k_std_map_get_72d7be2b_u(t_56, a0.f_1, a1);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_67 = x_55;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_58 = __f0;
t_59 = k_std_map_values_e3472a93(v_58.f_2);
t_60 = x_55;
t_62 = 0u64;
t_63 = (t_59.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_59[__nm_ix(t_62)].clone();
{ let __nm_s = t_61.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = t_60;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_65 = __f0;
r_66 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_65, t_60);
}
_ => {
__nm_trap();
}
}
}
t_60 = r_66;
t_62 = (t_62).wrapping_add(1u64);
}
r_67 = t_60;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
t_69 = k_std_set_empty_e303dcfe();
return Tstrata_kernel_query_plan_Collector { f_0: x_68, f_1: t_69 };
}

fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8() -> Tstrata_types_Action { __nm_konst(11275791177937349052u64, "k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8", k_strata_kernel_query_plan_Collector_new_006d22ae_u_kbf08eff8__nm_init) }

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_25(mut cp_26: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_26);
}

pub fn k_strata_kernel_query_plan_Collector_note_83fba374_u(mut a0: Tstrata_kernel_query_plan_Collector, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Record) -> Tstrata_kernel_query_plan_Collector {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: i64 = 0i64;
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: i64 = 0i64;
let mut v_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_19: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_22: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut x_23: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_26: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_27: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_28: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_29: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_30: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_31: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_32: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_33: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_34: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
t_0 = a1.f_0.f_5;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, t_0.f_1, a2.f_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_34 = a0;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0;
t_4 = k_std_set_elements_d9bfcab4(a0.f_0.clone());
t_5 = a0.f_1;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Collector.note");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_6);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_11 = __f0;
t_12 = k_strata_kernel_state_Record_get_4ef205d7_u(a2.clone(), v_11.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_31 = t_5;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_13 = __f0;
r_31 = t_5;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_14 = __f0;
r_31 = t_5;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_15 = __f0;
r_31 = t_5;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_16 = __f0;
r_31 = t_5;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_57f6cd71_u(t_18, v_3.f_2.clone(), v_11);
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_29 = t_5;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_types_FieldType_ref_target_01044950(v_20.f_2);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_28 = t_5;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_22 = __f0;
if (v_22.f_2) != 0 {
r_27 = t_5;
} else {
x_23 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_22.f_0, v_17)) };
t_24 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a1.f_1.clone(), x_23.clone());
if (t_24) != 0 {
r_26 = t_5;
} else {
t_25 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_26 = k_std_set_insert_cc1161f9_u(t_25, t_5, x_23);
}
r_27 = r_26;
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_30 = __f0;
r_31 = t_5;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_31;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_32 = __f0;
r_33 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_33;
t_7 = (t_7).wrapping_add(1u64);
}
r_34 = Tstrata_kernel_query_plan_Collector { f_0: a0.f_0, f_1: t_5 };
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(mut a0: u8) -> Big {
return Big::S(240i64);
}

pub fn k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(mut a0: u8) -> u32 {
return k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
}

pub fn k_strata_kernel_query_plan_IndexPlan_eq_ee8d5553_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_kernel_query_plan_IndexPlan) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
t_0 = k_strata_types_FieldId_eq_929a38f5_u(a0.f_0, a1.f_0);
if (t_0) != 0 {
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

pub fn k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(mut a0: u8) -> Big {
return Big::S(16i64);
}

pub fn k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(mut a0: u8) -> u32 {
let mut t_0: u32 = 0u32;
t_0 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
return (8u32).wrapping_mul(t_0);
}

pub fn k_strata_kernel_query_plan_Operand_eq_96c2e664(mut a0: Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_query_plan_Operand| -> u8 { k_strata_kernel_query_plan_Operand_eq_96c2e664_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>) };
}

pub fn k_strata_kernel_query_plan_Operand_eq_96c2e664_l_0(mut cp_1: Tstrata_kernel_query_plan_Operand, mut a0: Tstrata_kernel_query_plan_Operand) -> u8 {
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut v_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: u8 = 0u8;
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_2 = __f0.clone();
r_4 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_3 = __f0.clone();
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
v_6 = __f0.clone();
r_8 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_7 = __f0.clone();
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
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_11 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_12 = __f0;
r_14 = k_strata_types_Value_eq_f48447d0_u(v_11, v_12);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_13 = __f0;
r_14 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_14;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_15 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_16 = __f0;
r_18 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_17 = __f0;
r_18 = k_std_eq_str_3d2bf7a2_u(v_15, v_17);
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_18 = 0u8;
}
_ => {
__nm_trap();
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
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: u8 = 0u8;
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_0 = __f0.clone();
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_1 = __f0.clone();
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
v_4 = __f0.clone();
r_6 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_5 = __f0.clone();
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
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_9 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_10 = __f0;
r_12 = k_strata_types_Value_eq_f48447d0_u(v_9, v_10);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_11 = __f0;
r_12 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_12;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_14 = __f0;
r_16 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_15 = __f0;
r_16 = k_std_eq_str_3d2bf7a2_u(v_13, v_15);
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_16 = 0u8;
}
_ => {
__nm_trap();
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
let mut v_0: u8 = 0u8;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_3 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_0 = __f0;
r_3 = v_0;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_1 = __f0;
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
let mut v_0: u8 = 0u8;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: u8 = 0u8;
let mut r_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut v_5: u8 = 0u8;
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: u8 = 0u8;
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut v_11: u8 = 0u8;
let mut v_12: u8 = 0u8;
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: u8 = 0u8;
let mut v_18: u8 = 0u8;
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_3 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_0 = __f0.clone();
r_3 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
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
v_5 = __f0.clone();
r_8 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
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
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_24 = 1u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_11 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_15 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_12 = __f0;
r_15 = k_std_eq_bool_1051e979_u(v_11, v_12);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_24 = r_15;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_23 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_18 = __f0;
r_23 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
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
r_25 = r_24;
} else {
r_25 = 0u8;
}
return r_25;
}

pub fn k_strata_kernel_query_plan_Probe_eq_34d73f31_u(mut a0: Tstrata_kernel_query_plan_Probe, mut a1: Tstrata_kernel_query_plan_Probe) -> u8 {
let mut v_0: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut v_6: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut v_13: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_14: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_18: u8 = 0u8;
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_20: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_25: u8 = 0u8;
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_28: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut v_32: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut v_33: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_34: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_37: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>> = (Arc::new(|_p0: Tstrata_types_CmpOp| -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>);
let mut t_38: Arc<dyn Fn(Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>>);
let mut t_39: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>> = (Arc::new(|_p0: Tstrata_kernel_query_plan_Operand| -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>);
let mut t_40: Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>> = (Arc::new(|_p0: Tstd_Tuple2_3e60253a| -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>);
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_0 = __f0.clone();
r_4 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_1 = __f0.clone();
r_4 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_2 = __f0.clone();
r_4 = Big::S(2i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_3 = __f0.clone();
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
v_6 = __f0.clone();
r_10 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_7 = __f0.clone();
r_10 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_8 = __f0.clone();
r_10 = Big::S(2i64);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_9 = __f0.clone();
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
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_14 = __f0;
r_18 = k_strata_kernel_query_plan_Operand_eq_96c2e664_u(v_13, v_14);
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_15 = __f0;
r_18 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_16 = __f0;
r_18 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_17 = __f0;
r_18 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_18;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_19 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_20 = __f0;
r_25 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
r_25 = k_std_eq_array_03706d5a_u(t_22, v_19, v_21);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_23 = __f0;
r_25 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_24 = __f0;
r_25 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_25;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_26 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_27 = __f0;
r_31 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_28 = __f0;
r_31 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_29 = __f0;
r_31 = k_std_eq_str_3d2bf7a2_u(v_26, v_29);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_30 = __f0;
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_31;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_32 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_33 = __f0;
r_41 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_34 = __f0;
r_41 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_35 = __f0;
r_41 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Tstrata_types_CmpOp| -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8> { k_strata_types_CmpOp_eq_8be8127e(_a0) }) as Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>) };
t_38 = k_std_Tuple2_eq_4a1ef9e1(t_37);
t_39 = { (Arc::new(move |_a0: Tstrata_kernel_query_plan_Operand| -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> { k_strata_kernel_query_plan_Operand_eq_96c2e664(_a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) };
t_40 = (&*(t_38))(t_39);
r_41 = k_std_eq_array_d8b82723_u(t_40, v_32, v_36);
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
r_43 = 0u8;
}
return r_43;
}

pub fn k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(mut a0: Tstrata_kernel_query_plan_QueryPlan, mut a1: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut v_4: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_10: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: u8 = 0u8;
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_0 = __f0.clone();
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_1 = __f0.clone();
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
v_4 = __f0.clone();
r_6 = Big::S(1i64);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_5 = __f0.clone();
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
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_17 = 1u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_9 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_12 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_10 = __f0;
r_12 = k_strata_kernel_query_plan_IndexPlan_eq_ee8d5553_u(v_9, v_10);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_11 = __f0;
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_12;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_16 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_14 = __f0;
r_16 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_15 = __f0;
r_16 = k_std_eq_str_3d2bf7a2_u(v_13, v_15);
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
r_18 = r_17;
} else {
r_18 = 0u8;
}
return r_18;
}

pub fn k_strata_kernel_query_plan_Reader_absorb_72f586a4_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Result_c4a3b3f7, mut a3: Arc<dyn Fn(u8) -> u8>) -> Tstd_Tuple2_ce3ae208 {
let mut v_0: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut v_1: u8 = 0u8;
let mut v_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: u8 = 0u8;
let mut v_5: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_14: u32 = 0u32;
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_17: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_20: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_21: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_24: u32 = 0u32;
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: u8 = 0u8;
let mut v_30: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_31: u32 = 0u32;
let mut v_32: Arc<String> = Arc::new(String::new());
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_38: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_39: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_40: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_41: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut r_42: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut r_43: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_43 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_1 = __f0.clone();
r_42 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_kernel_query_plan_Reader_absorb_72f586a4_u_k47a1da4f();
t_4 = k_strata_types_ErrorKind_eq_2f326402_u(v_2.f_0, t_3);
{ let __nm_s = v_2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_33 = 1u8;
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_11 = __f0;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_17 = __f0;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
v_22 = __f4;
v_23 = __f5;
v_24 = __f6;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
v_29 = __f4;
v_30 = __f5;
v_31 = __f6;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_32 = __f0;
r_33 = 0u8;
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
t_35 = ((t_4) & (r_34));
if (t_35) != 0 {
t_36 = (&*(a3))(0u8);
t_37 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_36)) };
t_38 = k_strata_kernel_query_plan_Collector_note_83fba374_u(v_0, a0.f_0.clone(), a1);
t_39 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C1(t_38)) };
t_40 = Tstrata_kernel_query_plan_Reader { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: t_39 };
r_41 = Tstd_Tuple2_ce3ae208 { f_0: t_37, f_1: t_40 };
} else {
r_41 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_query_plan_Reader_absorb_ce2a3ec9_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Result_41d419d2, mut a3: Arc<dyn Fn(u8) -> Tstrata_types_Record>) -> Tstd_Tuple2_f9962bfe {
let mut v_0: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: u8 = 0u8;
let mut v_5: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_14: u32 = 0u32;
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_17: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_20: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_21: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_24: u32 = 0u32;
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: u8 = 0u8;
let mut v_30: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_31: u32 = 0u32;
let mut v_32: Arc<String> = Arc::new(String::new());
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_37: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut t_38: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_39: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_40: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_41: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut r_42: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut r_43: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_43 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_1 = __f0.clone();
r_42 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_kernel_query_plan_Reader_absorb_ce2a3ec9_u_k7d544058();
t_4 = k_strata_types_ErrorKind_eq_2f326402_u(v_2.f_0, t_3);
{ let __nm_s = v_2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_33 = 1u8;
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_11 = __f0;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_17 = __f0;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
v_22 = __f4;
v_23 = __f5;
v_24 = __f6;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
v_29 = __f4;
v_30 = __f5;
v_31 = __f6;
r_33 = 0u8;
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_32 = __f0;
r_33 = 0u8;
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
t_35 = ((t_4) & (r_34));
if (t_35) != 0 {
t_36 = (&*(a3))(0u8);
t_37 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(t_36)) };
t_38 = k_strata_kernel_query_plan_Collector_note_83fba374_u(v_0, a0.f_0.clone(), a1);
t_39 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C1(t_38)) };
t_40 = Tstrata_kernel_query_plan_Reader { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: t_39 };
r_41 = Tstd_Tuple2_f9962bfe { f_0: t_37, f_1: t_40 };
} else {
r_41 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_query_plan_Reader_children_5096d487_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_RecordId, mut a4: Arc<String>) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_3: u32 = 0u32;
let mut t_4: u32 = 0u32;
let mut t_5: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_6: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_8: u32 = 0u32;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: u32 = 0u32;
let mut t_15: Big = Big::default();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_22: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a3)) };
t_1 = k_strata_kernel_query_plan_Reader_children_5096d487_u_kfa5f5956();
t_2 = k_strata_kernel_query_plan_Reader_children_5096d487_u_k33183536();
t_3 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_4 = (t_3).wrapping_add(1u32);
t_5 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C7(a1, a2, t_0, t_1, 0u8, t_2, t_4)) };
t_6 = k_strata_kernel_query_plan_fetch_c93eca5f_u(a0.f_0, t_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_9 = __nm_bofu(((t_8) as u128));
t_10 = __nm_bofu((((v_7.len() as u64)) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
t_12 = k_strata_kernel_query_plan_Reader_children_5096d487_u_kb72bdc44();
t_13 = k_strata_kernel_query_plan_Reader_children_5096d487_u_k439b59a5();
t_14 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_15 = __nm_bofu(((t_14) as u128));
t_16 = __nm_bdec(t_15);
t_17 = __nm_cat(t_13, &*{t_16});
t_18 = k_strata_kernel_query_plan_Reader_children_5096d487_u_k7144cf60();
t_19 = __nm_cat(t_18, &*{a4});
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_20);
r_22 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_21)) };
} else {
r_22 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_7)) };
}
r_24 = r_22;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_23 = __f0;
r_24 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

fn k_strata_kernel_query_plan_Reader_children_5096d487_u_k33183536__nm_init() -> Tstd_Option_7793767e {
return Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_children_5096d487_u_k33183536() -> Tstd_Option_7793767e { __nm_konst(5130555678924603565u64, "k_strata_kernel_query_plan_Reader_children_5096d487_u_k33183536", k_strata_kernel_query_plan_Reader_children_5096d487_u_k33183536__nm_init) }

fn k_strata_kernel_query_plan_Reader_children_5096d487_u_k439b59a5__nm_init() -> Arc<String> {
return Arc::new(String::from("descendants: a record has more than "));
}

pub fn k_strata_kernel_query_plan_Reader_children_5096d487_u_k439b59a5() -> Arc<String> { __nm_konst(16705884631972009605u64, "k_strata_kernel_query_plan_Reader_children_5096d487_u_k439b59a5", k_strata_kernel_query_plan_Reader_children_5096d487_u_k439b59a5__nm_init) }

fn k_strata_kernel_query_plan_Reader_children_5096d487_u_k7144cf60__nm_init() -> Arc<String> {
return Arc::new(String::from(" children through "));
}

pub fn k_strata_kernel_query_plan_Reader_children_5096d487_u_k7144cf60() -> Arc<String> { __nm_konst(17590278659795595134u64, "k_strata_kernel_query_plan_Reader_children_5096d487_u_k7144cf60", k_strata_kernel_query_plan_Reader_children_5096d487_u_k7144cf60__nm_init) }

fn k_strata_kernel_query_plan_Reader_children_5096d487_u_kb72bdc44__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_query_plan_Reader_children_5096d487_u_kb72bdc44() -> Tstrata_types_ErrorKind { __nm_konst(5646202774454419536u64, "k_strata_kernel_query_plan_Reader_children_5096d487_u_kb72bdc44", k_strata_kernel_query_plan_Reader_children_5096d487_u_kb72bdc44__nm_init) }

fn k_strata_kernel_query_plan_Reader_children_5096d487_u_kfa5f5956__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_query_plan_Reader_children_5096d487_u_kfa5f5956() -> Arc<String> { __nm_konst(14946287218943711048u64, "k_strata_kernel_query_plan_Reader_children_5096d487_u_kfa5f5956", k_strata_kernel_query_plan_Reader_children_5096d487_u_kfa5f5956__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_TreeDef, mut a3: Tstd_Option_05b8896e, mut a4: u32) -> Tstd_Tuple2_17d1bb08 {
let mut v_0: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: u32 = 0u32;
let mut t_4: Big = Big::default();
let mut v_5: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_7: Tstrata_types_Result_48a6c641 = Tstrata_types_Result_48a6c641::__nm_zero();
let mut r_8: Tstrata_types_Result_48a6c641 = Tstrata_types_Result_48a6c641::__nm_zero();
let mut v_9: Big = Big::default();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_12: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_15: u8 = 0u8;
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_24: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_25: i64 = 0i64;
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_44: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_45: i64 = 0i64;
let mut t_46: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_55: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_56: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_58: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_59: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_60: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_61: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_62: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut t_65: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_68: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_69: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_70: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_71: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut r_72: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut v_73: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut x_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut x_77: Big = Big::default();
let mut x_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut x_81: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_83: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_94ed71ff| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>);
let mut t_84: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut x_88: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32> = (Arc::new(|_p0: Tstd_Tuple2_94ed71ff| -> u32 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>);
let mut t_91: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_92: u64 = 0u64;
let mut t_93: u64 = 0u64;
let mut x_95: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_96: u8 = 0u8;
let mut t_97: u32 = 0u32;
let mut t_98: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_99: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_100: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_101: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_102: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_104: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_105: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut t_106: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_107: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_109: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_110: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut r_111: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_112: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_113: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_114: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_115: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_116: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_119: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_120: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_121: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_122: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_130: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_131: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut r_132: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_134: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_135: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
r_8 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017();
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
r_7 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C1(t_2)) };
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_3 = __f0;
t_4 = __nm_bofu(((v_3) as u128));
r_7 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C0(t_4)) };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
r_7 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C1(t_6)) };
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
{ let __nm_s = r_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_48a6c641::C0(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_ede6dc89_u(t_10, a0.f_3.clone(), a2.f_1.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
t_12 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_132 = Tstd_Tuple2_17d1bb08 { f_0: t_12, f_1: a0 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_13 = __f0;
{ let __nm_s = v_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_14 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_14, f_1: a0 };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_17 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb();
t_18 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f();
t_19 = k_strata_kernel_debug_types_Value_e585e563(v_13);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = __nm_cat(a2.f_1, &*{t_20});
t_22 = __nm_cat(t_17, &*{t_21});
t_23 = k_strata_kernel_intent_DomainError_new_996df661_u(t_16, t_22);
t_24 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_23)) };
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_24, f_1: a0 };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_27 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb();
t_28 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f();
t_29 = k_strata_kernel_debug_types_Value_e585e563(v_13);
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = __nm_cat(a2.f_1, &*{t_30});
t_32 = __nm_cat(t_27, &*{t_31});
t_33 = k_strata_kernel_intent_DomainError_new_996df661_u(t_26, t_32);
t_34 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_33)) };
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_34, f_1: a0 };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_35 = __f0.clone();
t_36 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_37 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb();
t_38 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f();
t_39 = k_strata_kernel_debug_types_Value_e585e563(v_13);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = __nm_cat(a2.f_1, &*{t_40});
t_42 = __nm_cat(t_37, &*{t_41});
t_43 = k_strata_kernel_intent_DomainError_new_996df661_u(t_36, t_42);
t_44 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_43)) };
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_45 = __f0.clone();
t_46 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_47 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb();
t_48 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f();
t_49 = k_strata_kernel_debug_types_Value_e585e563(v_13);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = __nm_cat(a2.f_1, &*{t_50});
t_52 = __nm_cat(t_47, &*{t_51});
t_53 = k_strata_kernel_intent_DomainError_new_996df661_u(t_46, t_52);
t_54 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_53)) };
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.f_0.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_57 = __f0;
t_58 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.f_0.clone(), a1.f_1.clone(), v_55.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_60 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_111 = Tstd_Tuple2_17d1bb08 { f_0: t_60, f_1: a0 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(a0, v_61);
{ let __nm_s = t_62.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_63 = __f0;
if (v_63) != 0 {
t_64 = (((a2.f_2.clone()) == (0u32)) as u8);
if (t_64) != 0 {
t_65 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1();
r_72 = Tstd_Tuple2_59943b88 { f_0: t_65, f_1: t_62.f_1 };
} else {
t_66 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12();
t_67 = { let mut __t = t_66; let __v = v_55.clone(); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut __t, __v); __t };
t_68 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_69 = k_std_set_empty_dda9c184();
t_70 = k_std_set_insert_52a42234_u(t_68, t_69, v_55);
t_71 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec();
r_72 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(v_57, a2.f_2, a2.f_0, a1.f_2, a1.f_1, 1u32, t_67, t_70, t_71, t_62.f_1);
}
{ let __nm_s = r_72.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7c8f0d18::C0(__f0) => {
v_73 = __f0;
x_74 = __nm_bofu((((v_73.len() as u64)) as u128));
t_75 = __nm_bofu(((a4) as u128));
t_76 = __nm_badd(v_9.clone(), t_75);
x_77 = k_std_int_min_dc475d91_u(x_74.clone(), t_76);
x_78 = k_std_int_min_dc475d91_u(v_9, x_74.clone());
t_79 = __nm_bsub(x_77.clone(), x_78.clone());
t_80 = __nm_bofu((((v_73.len() as u64)) as u128));
if (((__nm_blt(x_78.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), Big::S(0i64))) | (((__nm_blt(t_80.clone(), x_78.clone())) | (__nm_blt(__nm_bsub(t_80.clone(), x_78.clone()), t_79.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_81 = __nm_arr_slice("strata.kernel.query_plan.Reader.descendants", v_73, ((__nm_btos(x_78)) as u64), ((__nm_btos(t_79)) as u64));
t_83 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_82(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>) };
t_84 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_85 = 0u64;
t_86 = (x_81.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
{ let __v = (&*(t_83.clone()))(x_81[__nm_ix(t_85)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_84, __v); }
t_85 = (t_85).wrapping_add(1u64);
}
x_88 = t_84;
t_90 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> u32 { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_89(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>) };
t_91 = Arc::new(Vec::<u32>::new());
t_92 = 0u64;
t_93 = (x_81.len() as u64);
'l_L_94: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_92) >= (t_93)) as u8)) != 0 {
break 'l_L_94;
} else {
}
{ let __v = (&*(t_90.clone()))(x_81[__nm_ix(t_92)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_91, __v); }
t_92 = (t_92).wrapping_add(1u64);
}
x_95 = t_91;
t_96 = __nm_blt(x_77.clone(), x_74);
if (t_96) != 0 {
if (((__nm_blt(x_77.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_77.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_97 = ((__nm_btos(x_77)) as u32);
t_98 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_97)) };
r_99 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_98)) };
} else {
r_99 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_ke39845db();
}
x_100 = r_99;
t_101 = Tstd_Tuple3_e033cffc { f_0: x_88, f_1: x_95, f_2: x_100 };
t_102 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_101)) };
r_105 = Tstd_Tuple2_17d1bb08 { f_0: t_102, f_1: r_72.f_1 };
}
__nm_Tstrata_types_Result_7c8f0d18::C1(__f0) => {
v_103 = __f0;
t_104 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_103)) };
r_105 = Tstd_Tuple2_17d1bb08 { f_0: t_104, f_1: r_72.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
} else {
t_106 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_107 = Tstd_Tuple2_17d1bb08 { f_0: t_106, f_1: t_62.f_1 };
}
r_110 = r_107;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_108 = __f0;
t_109 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_108)) };
r_110 = Tstd_Tuple2_17d1bb08 { f_0: t_109, f_1: t_62.f_1 };
}
_ => {
__nm_trap();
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
r_114 = r_111;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_112 = __f0;
t_113 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_112)) };
r_114 = Tstd_Tuple2_17d1bb08 { f_0: t_113, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_114;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_115 = __f0;
t_116 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_117 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_115);
t_118 = k_strata_kernel_intent_DomainError_new_996df661_u(t_116, t_117);
t_119 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_118)) };
r_120 = Tstd_Tuple2_17d1bb08 { f_0: t_119, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_120;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9();
t_123 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb();
t_124 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f();
t_125 = k_strata_kernel_debug_types_Value_e585e563(v_13);
t_126 = __nm_cat(t_124, &*{t_125});
t_127 = __nm_cat(a2.f_1, &*{t_126});
t_128 = __nm_cat(t_123, &*{t_127});
t_129 = k_strata_kernel_intent_DomainError_new_996df661_u(t_122, t_128);
t_130 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_129)) };
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_130, f_1: a0 };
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
r_135 = r_132;
}
__nm_Tstrata_types_Result_48a6c641::C1(__f0) => {
v_133 = __f0;
t_134 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_133)) };
r_135 = Tstd_Tuple2_17d1bb08 { f_0: t_134, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_135;
}

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c__nm_init() -> Tstrata_types_Result_05a9ac21 {
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_3: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = Arc::new(Vec::<u32>::new());
t_2 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_3 = Tstd_Tuple3_e033cffc { f_0: t_0, f_1: t_1, f_2: t_2 };
return Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_3)) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c() -> Tstrata_types_Result_05a9ac21 { __nm_konst(12337925090498250425u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1__nm_init() -> Tstrata_types_Result_7c8f0d18 {
let mut t_0: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_94ed71ff>::new());
return Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1() -> Tstrata_types_Result_7c8f0d18 { __nm_konst(3577173960327782602u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017__nm_init() -> Tstrata_types_Result_48a6c641 {
let mut t_0: Big = Big::default();
t_0 = Big::S(0i64);
return Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017() -> Tstrata_types_Result_48a6c641 { __nm_konst(468105334663996187u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f__nm_init() -> Arc<String> {
return Arc::new(String::from(" must be a record reference, not "));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f() -> Arc<String> { __nm_konst(6870471166625702343u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k790c939f__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12__nm_init() -> Arc<Vec<Tstrata_types_RecordId>> {
return Arc::new(Vec::<Tstrata_types_RecordId>::new());
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12() -> Arc<Vec<Tstrata_types_RecordId>> { __nm_konst(13577080311886206354u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9() -> Tstrata_types_ErrorKind { __nm_konst(3773621628006277508u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kd3ed50a9__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_ke39845db__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_ke39845db() -> Tstd_Option_05b8896e { __nm_konst(8904640608379218792u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_ke39845db", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_ke39845db__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec__nm_init() -> Arc<Vec<Tstd_Tuple2_94ed71ff>> {
return Arc::new(Vec::<Tstd_Tuple2_94ed71ff>::new());
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec() -> Arc<Vec<Tstd_Tuple2_94ed71ff>> { __nm_konst(606131940403791113u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb__nm_init() -> Arc<String> {
return Arc::new(String::from("the root parameter "));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb() -> Arc<String> { __nm_konst(6932517885928271883u64, "k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb", k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kfe76babb__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_82(mut a0: Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record {
return a0.f_0;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_89(mut a0: Tstd_Tuple2_94ed71ff) -> u32 {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(mut a0: Tstrata_types_FieldId, mut a1: u32, mut a2: Arc<String>, mut a3: Tstd_Option_28e54c83, mut a4: Tstrata_types_ObjectTypeId, mut a5: u32, mut a6: Arc<Vec<Tstrata_types_RecordId>>, mut a7: Tstd_Set_bfa29576, mut a8: Arc<Vec<Tstd_Tuple2_94ed71ff>>, mut a9: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_59943b88 {
let mut t_0: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_2: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_3: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_4: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_10: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_13: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut v_17: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_28: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_29: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_30: u8 = 0u8;
let mut t_31: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut v_34: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_35: Tstd_Tuple2_94ed71ff = Tstd_Tuple2_94ed71ff::__nm_zero();
let mut t_36: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_38: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_39: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_41: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_42: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_44: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_45: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_46: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_48: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_49: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_50: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_51: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_52: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_55: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut r_56: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_60: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_61: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_64: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Big = Big::default();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_80: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: u8 = 0u8;
let mut t_84: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_85: u8 = 0u8;
let mut t_86: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_87: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_88: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_89: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_90: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut v_94: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_95: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_96: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: u8 = 0u8;
let mut t_100: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Big = Big::default();
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_111: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_112: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_114: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut r_115: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_116: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_117: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_118: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_119: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut v_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_121: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut r_122: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut t_123: u32 = 0u32;
let mut r_124: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut r_125: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut r_126: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut v_127: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_128: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut r_129: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut tcp_a0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut tcp_a1: u32 = 0u32;
let mut tcp_a2: Arc<String> = Arc::new(String::new());
let mut tcp_a3: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut tcp_a4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut tcp_a5: u32 = 0u32;
let mut tcp_a6: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut tcp_a7: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut tcp_a8: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut tcp_a9: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
t_0 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7();
t_1 = Tstd_Tuple3_1269ca4c { f_0: a7, f_1: a8, f_2: t_0 };
t_2 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_1)) };
t_3 = Tstd_Tuple2_0c6e025a { f_0: t_2, f_1: a9 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (a6.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a6[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_query_plan_Reader_children_5096d487_u(t_4.f_1.clone(), a4.clone(), a0.clone(), t_5, a2.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_11 = __f0;
t_12 = t_4;
t_14 = 0u64;
t_15 = (v_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_11[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_19 = k_std_set_has_4921f2be_u(t_18, v_17.f_0.clone(), t_13.f_0.clone());
if (t_19) != 0 {
t_20 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e();
t_21 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k7f7d21e8();
t_22 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kda10cdc2();
t_23 = __nm_cat(a2.clone(), &*{t_22});
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_intent_DomainError_new_996df661_u(t_20, t_24);
t_26 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(t_25)) };
r_56 = Tstd_Tuple2_0c6e025a { f_0: t_26, f_1: t_12.f_1 };
} else {
t_27 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_28 = k_std_set_insert_52a42234_u(t_27, v_17.f_0, t_13.f_0.clone());
t_29 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_12.f_1, t_13.clone());
{ let __nm_s = t_29.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_30 = __f0;
if (v_30) != 0 {
t_31 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(t_29.f_1, a3.clone(), t_13.clone());
{ let __nm_s = t_31.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_32 = __f0;
if (v_32) != 0 {
t_33 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_31.f_1, t_13.clone());
{ let __nm_s = t_33.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_34 = __f0;
t_35 = Tstd_Tuple2_94ed71ff { f_0: v_34, f_1: a5 };
t_36 = { let mut __t = v_17.f_1; let __v = t_35; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_37 = { let mut __t = v_17.f_2; let __v = t_13.f_0; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_38 = Tstd_Tuple3_1269ca4c { f_0: x_28, f_1: t_36, f_2: t_37 };
t_39 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_38)) };
r_42 = Tstd_Tuple2_0c6e025a { f_0: t_39, f_1: t_33.f_1 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_40 = __f0;
t_41 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_40)) };
r_42 = Tstd_Tuple2_0c6e025a { f_0: t_41, f_1: t_33.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_42;
} else {
t_43 = { let mut __t = v_17.f_2; let __v = t_13.f_0; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_44 = Tstd_Tuple3_1269ca4c { f_0: x_28, f_1: v_17.f_1, f_2: t_43 };
t_45 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_44)) };
r_46 = Tstd_Tuple2_0c6e025a { f_0: t_45, f_1: t_31.f_1 };
}
r_49 = r_46;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_47 = __f0;
t_48 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_47)) };
r_49 = Tstd_Tuple2_0c6e025a { f_0: t_48, f_1: t_31.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_49;
} else {
t_50 = Tstd_Tuple3_1269ca4c { f_0: x_28, f_1: v_17.f_1, f_2: v_17.f_2 };
t_51 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_50)) };
r_52 = Tstd_Tuple2_0c6e025a { f_0: t_51, f_1: t_29.f_1 };
}
r_55 = r_52;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_53 = __f0;
t_54 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_53)) };
r_55 = Tstd_Tuple2_0c6e025a { f_0: t_54, f_1: t_29.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_57 = __f0.clone();
r_58 = t_12;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_58;
t_14 = (t_14).wrapping_add(1u64);
}
r_61 = t_12;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_59 = __f0;
t_60 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_59)) };
r_61 = Tstd_Tuple2_0c6e025a { f_0: t_60, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_62 = __f0.clone();
r_63 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_63;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_64 = __f0;
t_65 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_66 = __nm_bofu((((v_64.f_1.len() as u64)) as u128));
t_67 = __nm_blt(t_65, t_66);
t_68 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_69 = k_std_set_size_df07b284(v_64.f_0.clone());
t_70 = __nm_blt(t_68, t_69);
t_71 = ((t_67) | (t_70));
if (t_71) != 0 {
t_72 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e();
t_73 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1dba066b();
t_74 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_75 = __nm_bdec(t_74);
t_76 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k50cf8b27();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = __nm_cat(t_73, &*{t_77});
t_79 = k_strata_kernel_intent_DomainError_new_996df661_u(t_72, t_78);
t_80 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(t_79)) };
r_126 = Tstd_Tuple2_59943b88 { f_0: t_80, f_1: t_4.f_1 };
} else {
t_81 = __nm_bofu((((v_64.f_2.len() as u64)) as u128));
t_82 = Big::S(0i64);
t_83 = __nm_beq(t_81, t_82);
if (t_83) != 0 {
t_84 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(v_64.f_1)) };
r_125 = Tstd_Tuple2_59943b88 { f_0: t_84, f_1: t_4.f_1 };
} else {
t_85 = (((a5) == (a1)) as u8);
if (t_85) != 0 {
t_86 = Tstd_Tuple3_1269ca4c { f_0: v_64.f_0, f_1: v_64.f_1.clone(), f_2: v_64.f_2.clone() };
t_87 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_86)) };
t_88 = Tstd_Tuple2_0c6e025a { f_0: t_87, f_1: t_4.f_1 };
t_89 = t_88;
t_91 = 0u64;
t_92 = (v_64.f_2.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = v_64.f_2[__nm_ix(t_91)].clone();
{ let __nm_s = t_89.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_94 = __f0.clone();
t_95 = k_strata_kernel_query_plan_Reader_children_5096d487_u(t_89.f_1.clone(), a4.clone(), a0.clone(), t_90, a2.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_96 = __f0;
t_97 = __nm_bofu(((({v_96}.len() as u64)) as u128));
t_98 = Big::S(0i64);
t_99 = __nm_beq(t_97, t_98);
if (t_99) != 0 {
r_112 = t_89;
} else {
t_100 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e();
t_101 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kf5807d4c();
t_102 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k05b05cfb();
t_103 = __nm_bofu(((a1) as u128));
t_104 = __nm_bdec(t_103);
t_105 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k334480fd();
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = __nm_cat(t_102, &*{t_106});
t_108 = __nm_cat(a2.clone(), &*{t_107});
t_109 = __nm_cat(t_101, &*{t_108});
t_110 = k_strata_kernel_intent_DomainError_new_996df661_u(t_100, t_109);
t_111 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(t_110)) };
r_112 = Tstd_Tuple2_0c6e025a { f_0: t_111, f_1: t_89.f_1 };
}
r_115 = r_112;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_113 = __f0;
t_114 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_113)) };
r_115 = Tstd_Tuple2_0c6e025a { f_0: t_114, f_1: t_89.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_116 = __f0.clone();
r_117 = t_89;
}
_ => {
__nm_trap();
}
}
}
t_89 = r_117;
t_91 = (t_91).wrapping_add(1u64);
}
{ let __nm_s = t_89.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_118 = __f0;
t_119 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(v_64.f_1)) };
r_122 = Tstd_Tuple2_59943b88 { f_0: t_119, f_1: t_89.f_1 };
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_120 = __f0;
t_121 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_120)) };
r_122 = Tstd_Tuple2_59943b88 { f_0: t_121, f_1: t_89.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
} else {
t_123 = (a5).wrapping_add(1u32);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_123;
tcp_a6 = v_64.f_2;
tcp_a7 = v_64.f_0;
tcp_a8 = v_64.f_1;
tcp_a9 = t_4.f_1;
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
continue 'l_tail;
}
r_125 = r_124;
}
r_126 = r_125;
}
r_129 = r_126;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_127 = __f0;
t_128 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_127)) };
r_129 = Tstd_Tuple2_59943b88 { f_0: t_128, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_129;
}
}

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k05b05cfb__nm_init() -> Arc<String> {
return Arc::new(String::from(" is deeper than "));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k05b05cfb() -> Arc<String> { __nm_konst(16528085823440003255u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k05b05cfb", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k05b05cfb__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7__nm_init() -> Arc<Vec<Tstrata_types_RecordId>> {
return Arc::new(Vec::<Tstrata_types_RecordId>::new());
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7() -> Arc<Vec<Tstrata_types_RecordId>> { __nm_konst(18131433645169401063u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1dba066b__nm_init() -> Arc<String> {
return Arc::new(String::from("descendants: the tree has more than "));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1dba066b() -> Arc<String> { __nm_konst(3690032769579260387u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1dba066b", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1dba066b__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k334480fd__nm_init() -> Arc<String> {
return Arc::new(String::from(" levels"));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k334480fd() -> Arc<String> { __nm_konst(9811322494825384602u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k334480fd", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k334480fd__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e() -> Tstrata_types_ErrorKind { __nm_konst(6227716606742011013u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k4db92b2e__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k50cf8b27__nm_init() -> Arc<String> {
return Arc::new(String::from(" records"));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k50cf8b27() -> Arc<String> { __nm_konst(2576535025756627850u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k50cf8b27", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k50cf8b27__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k7f7d21e8__nm_init() -> Arc<String> {
return Arc::new(String::from("descendants: the references through "));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k7f7d21e8() -> Arc<String> { __nm_konst(7024766650474027432u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k7f7d21e8", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k7f7d21e8__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kda10cdc2__nm_init() -> Arc<String> {
return Arc::new(String::from(" form a cycle"));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kda10cdc2() -> Arc<String> { __nm_konst(11371253799667425702u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kda10cdc2", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kda10cdc2__nm_init) }

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kf5807d4c__nm_init() -> Arc<String> {
return Arc::new(String::from("descendants: the tree through "));
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kf5807d4c() -> Arc<String> { __nm_konst(10982436417058203479u64, "k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kf5807d4c", k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_kf5807d4c__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstd_Option_28e54c83, mut a2: Tstrata_types_Record) -> Tstrata_types_Result_c4a3b3f7 {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_6: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_7: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_8: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_11: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_18: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_19: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_20: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
x_0 = a0.f_1.f_3.clone();
x_1 = a0.f_1.f_1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_20 = k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_2 = __f0;
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_5 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_6 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0.f_0)) };
x_7 = Tstrata_kernel_expr_Env { f_0: t_3, f_1: t_4, f_2: t_5, f_3: a0.f_3, f_4: x_0, f_5: x_1, f_6: a0.f_2, f_7: t_6 };
t_8 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_2.clone(), x_7.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_9 = __f0;
r_19 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_9)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_2, x_7);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_12 = k_strata_kernel_expr_ANCESTOR_REFUSAL_9c3f75b1(0u8);
t_13 = k_std_str_starts_with_27c40306_u(v_10.f_0.clone(), t_12);
if (t_13) != 0 {
t_14 = k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kad2e12aa();
t_15 = k_strata_kernel_intent_DomainError_new_996df661_u(t_14, v_10.f_0);
r_16 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_15)) };
} else {
r_16 = k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae();
}
r_18 = r_16;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_17 = __f0;
r_18 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_17)) };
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
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(17355586113842050840u64, "k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04", k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04__nm_init) }

fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kad2e12aa__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kad2e12aa() -> Tstrata_types_ErrorKind { __nm_konst(8539254287579628494u64, "k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kad2e12aa", k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kad2e12aa__nm_init) }

fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(13902511384708045499u64, "k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae", k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a4: Arc<Vec<Tstd_Tuple2_eb5678cb>>, mut a5: Tstrata_kernel_query_plan_Start, mut a6: u32) -> Tstd_Tuple2_00b809ce {
let mut t_4: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream> = (Arc::new(|_p0: Tstd_Tuple2_eb5678cb| -> Tstrata_kernel_query_plan_Stream { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream>);
let mut t_5: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: u32 = 0u32;
let mut t_12: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_13: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_14: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_15: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_16: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_17: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_19: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_20: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_21: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_33: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_34: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_35: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_36: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_38: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_39: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_40: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_41: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_49: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_50: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_51: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_52: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_53: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_54: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_55: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut t_66: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_68: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_69: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_70: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_71: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_72: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_73: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_74: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_75: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_83: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_84: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_85: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_86: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_87: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_88: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_89: u8 = 0u8;
let mut t_90: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_91: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_92: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_93: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_94: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_95: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_96: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_97: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_98: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_106: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_107: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_108: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_109: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_110: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_111: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut v_113: u8 = 0u8;
let mut t_114: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_115: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_116: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_118: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_119: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_120: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_121: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_122: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_130: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_131: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_132: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_133: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_134: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_135: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_136: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_137: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_138: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_140: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_141: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_4 = { let __c0 = a5.clone(); (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_kernel_query_plan_Stream { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream>) };
t_5 = Arc::new(Vec::<Tstrata_kernel_query_plan_Stream>::new());
t_6 = 0u64;
t_7 = (a4.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
{ let __v = (&*(t_4.clone()))(a4[__nm_ix(t_6)].clone()); __nm_push("strata.kernel.query_plan.Reader.index", &mut t_5, __v); }
t_6 = (t_6).wrapping_add(1u64);
}
t_9 = k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1();
t_10 = Big::S(0i64);
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_11 = ((__nm_btos(t_10)) as u32);
t_12 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k0d33cafd();
t_13 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k0d33cafd();
t_14 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k0d33cafd();
t_15 = Tstd_Tuple6_f3d756e4 { f_0: t_5, f_1: t_9, f_2: t_11, f_3: t_12, f_4: t_13, f_5: t_14 };
t_16 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u(a6, a3.clone(), a1.clone(), t_15, a0);
{ let __nm_s = t_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_819c7092::C0(__f0) => {
v_17 = __f0;
{ let __nm_s = v_17.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_End::C0 => {
t_18 = v_17.f_1.f_1;
t_19 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806();
t_20 = Tstd_Tuple2_40a9dfb6 { f_0: t_18, f_1: t_19 };
t_21 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_20)) };
r_138 = Tstd_Tuple2_00b809ce { f_0: t_21, f_1: t_16.f_1 };
}
__nm_Tstrata_kernel_query_plan_End::C1 => {
t_22 = v_17.f_1.f_0.clone();
t_23 = 1u8;
t_25 = 0u64;
t_26 = (t_22.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_22[__nm_ix(t_25)].clone();
t_28 = __nm_bofu(((({t_24.f_3}.len() as u64)) as u128));
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
t_31 = ((t_24.f_4) & (t_30));
t_23 = ((t_23) & (t_31));
t_25 = (t_25).wrapping_add(1u64);
}
if (t_23) != 0 {
t_32 = v_17.f_1.f_1;
t_33 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806();
t_34 = Tstd_Tuple2_40a9dfb6 { f_0: t_32, f_1: t_33 };
t_35 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_34)) };
r_55 = Tstd_Tuple2_00b809ce { f_0: t_35, f_1: t_16.f_1 };
} else {
t_36 = v_17.f_1.f_5.clone();
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
t_37 = v_17.f_1.f_1;
t_38 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806();
t_39 = Tstd_Tuple2_40a9dfb6 { f_0: t_37, f_1: t_38 };
t_40 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_39)) };
r_54 = Tstd_Tuple2_00b809ce { f_0: t_40, f_1: t_16.f_1 };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_41 = __f0;
t_42 = v_17.f_1.f_1;
t_49 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_43(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_50 = (&*(t_49))(v_41);
t_51 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_50)) };
t_52 = Tstd_Tuple2_40a9dfb6 { f_0: t_42, f_1: t_51 };
t_53 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_52)) };
r_54 = Tstd_Tuple2_00b809ce { f_0: t_53, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
r_138 = r_55;
}
__nm_Tstrata_kernel_query_plan_End::C2 => {
t_56 = v_17.f_1.f_0.clone();
t_57 = 1u8;
t_59 = 0u64;
t_60 = (t_56.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = t_56[__nm_ix(t_59)].clone();
t_62 = __nm_bofu(((({t_58.f_3}.len() as u64)) as u128));
t_63 = Big::S(0i64);
t_64 = __nm_beq(t_62, t_63);
t_65 = ((t_58.f_4) & (t_64));
t_57 = ((t_57) & (t_65));
t_59 = (t_59).wrapping_add(1u64);
}
if (t_57) != 0 {
t_66 = v_17.f_1.f_1;
t_67 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806();
t_68 = Tstd_Tuple2_40a9dfb6 { f_0: t_66, f_1: t_67 };
t_69 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_68)) };
r_137 = Tstd_Tuple2_00b809ce { f_0: t_69, f_1: t_16.f_1 };
} else {
{ let __nm_s = a3.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_70 = v_17.f_1.f_3.clone();
{ let __nm_s = t_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
t_71 = v_17.f_1.f_1;
t_72 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806();
t_73 = Tstd_Tuple2_40a9dfb6 { f_0: t_71, f_1: t_72 };
t_74 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_73)) };
r_88 = Tstd_Tuple2_00b809ce { f_0: t_74, f_1: t_16.f_1 };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_75 = __f0;
t_76 = v_17.f_1.f_1;
t_83 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_84 = (&*(t_83))(v_75);
t_85 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_84)) };
t_86 = Tstd_Tuple2_40a9dfb6 { f_0: t_76, f_1: t_85 };
t_87 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_86)) };
r_88 = Tstd_Tuple2_00b809ce { f_0: t_87, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_88;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_89 = __f0.clone();
t_90 = v_17.f_1.f_4.clone();
{ let __nm_s = t_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
t_91 = t_16.f_1.f_4.clone();
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_97 = k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(t_16.f_1, a1, a2, a3, a5, a6);
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_92 = __f0;
t_93 = v_17.f_1.f_1;
t_94 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806();
t_95 = Tstd_Tuple2_40a9dfb6 { f_0: t_93, f_1: t_94 };
t_96 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_95)) };
r_97 = Tstd_Tuple2_00b809ce { f_0: t_96, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_97;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_98 = __f0;
t_99 = v_17.f_1.f_1;
t_106 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_100(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_107 = (&*(t_106))(v_98);
t_108 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_107)) };
t_109 = Tstd_Tuple2_40a9dfb6 { f_0: t_99, f_1: t_108 };
t_110 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_109)) };
r_111 = Tstd_Tuple2_00b809ce { f_0: t_110, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_111;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
t_114 = v_17.f_1.f_4.clone();
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
t_115 = t_16.f_1.f_4.clone();
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_121 = k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(t_16.f_1, a1, a2, a3, a5, a6);
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_116 = __f0;
t_117 = v_17.f_1.f_1;
t_118 = k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806();
t_119 = Tstd_Tuple2_40a9dfb6 { f_0: t_117, f_1: t_118 };
t_120 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_119)) };
r_121 = Tstd_Tuple2_00b809ce { f_0: t_120, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_121;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_122 = __f0;
t_123 = v_17.f_1.f_1;
t_130 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_124(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_131 = (&*(t_130))(v_122);
t_132 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_131)) };
t_133 = Tstd_Tuple2_40a9dfb6 { f_0: t_123, f_1: t_132 };
t_134 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_133)) };
r_135 = Tstd_Tuple2_00b809ce { f_0: t_134, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
}
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_138;
}
__nm_Tstrata_types_Result_819c7092::C1(__f0) => {
v_139 = __f0;
t_140 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_139)) };
r_141 = Tstd_Tuple2_00b809ce { f_0: t_140, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_141;
}

fn k_strata_kernel_query_plan_Reader_index_26451b77_u_k0d33cafd__nm_init() -> Tstd_Option_7793767e {
return Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_k0d33cafd() -> Tstd_Option_7793767e { __nm_konst(13123741973135242961u64, "k_strata_kernel_query_plan_Reader_index_26451b77_u_k0d33cafd", k_strata_kernel_query_plan_Reader_index_26451b77_u_k0d33cafd__nm_init) }

fn k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806() -> Tstd_Option_05b8896e { __nm_konst(16303141648650301422u64, "k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806", k_strata_kernel_query_plan_Reader_index_26451b77_u_k313a5806__nm_init) }

fn k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(6636702926433458975u64, "k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1", k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_0(mut cp_1: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream {
let mut t_2: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
t_2 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_1, a0.f_0.clone());
t_3 = k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1();
return Tstrata_kernel_query_plan_Stream { f_0: a0.f_0, f_1: a0.f_1, f_2: t_2, f_3: t_3, f_4: 0u8 };
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_100(mut cp_101: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut v_102: u8 = 0u8;
let mut v_103: Arc<String> = Arc::new(String::new());
let mut v_104: u8 = 0u8;
let mut r_105: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
{ let __nm_s = cp_101.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_105 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_102 = __f0;
r_105 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
r_105 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_105;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_124(mut cp_125: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut v_126: u8 = 0u8;
let mut v_127: Arc<String> = Arc::new(String::new());
let mut v_128: u8 = 0u8;
let mut r_129: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
{ let __nm_s = cp_125.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_129 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_126 = __f0;
r_129 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_127 = __f0;
v_128 = __f1;
r_129 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_129;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_43(mut cp_44: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut v_45: u8 = 0u8;
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: u8 = 0u8;
let mut r_48: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
{ let __nm_s = cp_44.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_48 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_45 = __f0;
r_48 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_46 = __f0;
v_47 = __f1;
r_48 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_77(mut cp_78: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut v_79: u8 = 0u8;
let mut v_80: Arc<String> = Arc::new(String::new());
let mut v_81: u8 = 0u8;
let mut r_82: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
{ let __nm_s = cp_78.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_82 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_79 = __f0;
r_82 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_80 = __f0;
v_81 = __f1;
r_82 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_82;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u(mut a0: u32, mut a1: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstrata_types_QueryDef, mut a3: Tstd_Tuple6_f3d756e4, mut a4: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_e26fc650 {
let mut t_0: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut t_1: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut t_2: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_13: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_23: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_24: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: u32 = 0u32;
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut r_34: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_36: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut x_37: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_39: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut t_40: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut t_41: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut t_50: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut v_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut x_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut x_59: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut v_62: u8 = 0u8;
let mut t_63: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_64: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_67: u8 = 0u8;
let mut v_68: Arc<String> = Arc::new(String::new());
let mut v_69: u8 = 0u8;
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_71: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_74: u8 = 0u8;
let mut r_75: u8 = 0u8;
let mut t_76: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_77: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut r_78: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut r_79: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut x_80: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut t_81: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_82: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_83: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_84: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut v_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut x_90: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut x_96: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_97: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_98: Big = Big::default();
let mut x_99: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut x_100: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_101: Big = Big::default();
let mut t_102: u32 = 0u32;
let mut x_103: u32 = 0u32;
let mut x_104: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_105: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_106: u8 = 0u8;
let mut x_107: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_108: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut v_109: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_110: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_111: u8 = 0u8;
let mut x_112: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_113: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_114: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: u8 = 0u8;
let mut t_118: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_119: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_120: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_121: u32 = 0u32;
let mut t_122: u8 = 0u8;
let mut t_123: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_124: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_125: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_126: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_127: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut x_128: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_129: u32 = 0u32;
let mut t_130: u8 = 0u8;
let mut t_131: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_132: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_133: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_134: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_135: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_136: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_137: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_138: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_140: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_141: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut x_142: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_143: u32 = 0u32;
let mut t_144: u8 = 0u8;
let mut t_145: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_146: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_147: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_148: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_149: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_150: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_151: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_152: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_153: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_154: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_155: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_156: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut tcp_a0: u32 = 0u32;
let mut tcp_a1: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut tcp_a2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut tcp_a3: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut tcp_a4: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
t_0 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a3.f_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a3.f_0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_475e6759::C0(__f0) => {
v_6 = __f0.clone();
t_7 = __nm_bofu((((t_2.f_3.len() as u64)) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
t_10 = ((t_2.f_4.clone()) ^ (1u8));
t_11 = ((t_9) & (t_10));
if (t_11) != 0 {
t_12 = k_strata_kernel_query_plan_index_need_2cca5f07_u(a2.clone(), a1.clone(), t_2.f_0.clone(), t_2.f_1.clone(), t_2.f_2.clone());
t_13 = k_strata_kernel_query_plan_fetch_c93eca5f_u(a4.f_0.clone(), t_12);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_14 = __f0;
t_15 = Big::S(0i64);
t_16 = __nm_bofu((((v_14.len() as u64)) as u128));
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
t_18 = __nm_bofu((((v_14.len() as u64)) as u128));
t_19 = Big::S(1i64);
t_20 = __nm_bsub(t_18, t_19);
t_21 = __nm_bofu((((v_14.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_22 = v_14[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
t_23 = k_strata_kernel_query_plan_position_9d25ac82_u(a1.clone(), t_22);
r_24 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_23)) };
} else {
r_24 = t_2.f_2;
}
t_25 = __nm_bofu((((v_14.len() as u64)) as u128));
t_26 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
t_27 = __nm_bofu(((t_26) as u128));
t_28 = __nm_blt(t_25, t_27);
t_29 = Tstrata_kernel_query_plan_Stream { f_0: t_2.f_0, f_1: t_2.f_1, f_2: r_24, f_3: v_14, f_4: t_28 };
t_30 = { let mut __t = v_6; let __v = t_29; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
r_32 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_30)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_31 = __f0;
r_32 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
} else {
t_33 = { let mut __t = v_6; let __v = t_2; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
r_34 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_33)) };
}
r_36 = r_34;
}
__nm_Tstrata_types_Result_475e6759::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_36;
t_3 = (t_3).wrapping_add(1u64);
}
x_37 = t_1;
{ let __nm_s = x_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_475e6759::C0(__f0) => {
v_38 = __f0;
t_39 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k60e7e586();
t_40 = t_39;
t_42 = 0u64;
t_43 = (v_38.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = v_38[__nm_ix(t_42)].clone();
t_45 = Big::S(1i64);
x_46 = __nm_badd(t_40.f_1.clone(), t_45);
t_47 = __nm_bofu((((t_41.f_3.len() as u64)) as u128));
t_48 = Big::S(0i64);
t_49 = __nm_beq(t_47, t_48);
if (t_49) != 0 {
r_79 = Tstd_Tuple2_acd9b332 { f_0: t_40.f_0, f_1: x_46 };
} else {
{ let __nm_s = t_40.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
t_50 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_40.f_1)) };
r_78 = Tstd_Tuple2_acd9b332 { f_0: t_50, f_1: x_46 };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_51 = __f0.clone();
t_52 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(v_51.clone(), Big::S(0i64))) | (__nm_ble(t_52, v_51.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_53 = v_38[__nm_ix(((__nm_btos(v_51)) as u64))].clone();
t_54 = Big::S(0i64);
t_55 = __nm_bofu((((t_53.f_3.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_ble(t_55, t_54.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_56 = {t_53.f_3}[__nm_ix(((__nm_btos(t_54)) as u64))].clone();
t_57 = Big::S(0i64);
t_58 = __nm_bofu((((t_41.f_3.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_59 = {t_41.f_3}[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_60 = x_59.f_0.f_0;
t_61 = x_56.f_0.f_0;
r_75 = (((t_60) < (t_61)) as u8);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_56.clone());
t_64 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_59.clone());
t_65 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(a1.f_2.clone());
t_66 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_63, x_56.f_0, t_64, x_59.f_0, t_65);
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_67 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_67 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_67 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_75 = r_67;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_56.clone());
t_71 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_59.clone());
t_72 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(a1.f_2.clone());
t_73 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_70, x_56.f_0, t_71, x_59.f_0, t_72);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_74 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_74 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_74 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
if (r_75) != 0 {
t_76 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_40.f_1)) };
r_77 = Tstd_Tuple2_acd9b332 { f_0: t_76, f_1: x_46 };
} else {
r_77 = Tstd_Tuple2_acd9b332 { f_0: t_40.f_0, f_1: x_46 };
}
r_78 = r_77;
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
t_40 = r_79;
t_42 = (t_42).wrapping_add(1u64);
}
x_80 = t_40;
{ let __nm_s = x_80.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
t_81 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k8b405ba7();
t_82 = Tstd_Tuple6_f3d756e4 { f_0: v_38, f_1: a3.f_1, f_2: a3.f_2, f_3: a3.f_3, f_4: a3.f_4, f_5: a3.f_5 };
t_83 = Tstd_Tuple2_5333032e { f_0: t_81, f_1: t_82 };
t_84 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_83)) };
r_153 = Tstd_Tuple2_e26fc650 { f_0: t_84, f_1: a4 };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_85 = __f0;
t_86 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(v_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, v_85.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_87 = v_38[__nm_ix(((__nm_btos(v_85.clone())) as u64))].clone();
t_88 = Big::S(0i64);
t_89 = __nm_bofu((((t_87.f_3.len() as u64)) as u128));
if (((__nm_blt(t_88.clone(), Big::S(0i64))) | (__nm_ble(t_89, t_88.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_90 = t_87.f_3[__nm_ix(((__nm_btos(t_88)) as u64))].clone();
t_91 = Big::S(1i64);
t_92 = __nm_bofu((((t_87.f_3.len() as u64)) as u128));
t_93 = Big::S(1i64);
t_94 = __nm_bsub(t_92, t_93);
t_95 = __nm_bofu((((t_87.f_3.len() as u64)) as u128));
if (((__nm_blt(t_91.clone(), Big::S(0i64))) | (((__nm_blt(t_94.clone(), Big::S(0i64))) | (((__nm_blt(t_95.clone(), t_91.clone())) | (__nm_blt(__nm_bsub(t_95.clone(), t_91.clone()), t_94.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_96 = __nm_arr_slice("strata.kernel.query_plan.Reader.index/loop0", t_87.f_3, ((__nm_btos(t_91)) as u64), ((__nm_btos(t_94)) as u64));
t_97 = Tstrata_kernel_query_plan_Stream { f_0: t_87.f_0, f_1: t_87.f_1, f_2: t_87.f_2, f_3: x_96, f_4: t_87.f_4 };
t_98 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(v_85.clone(), Big::S(0i64))) | (__nm_ble(t_98, v_85.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_99 = { let mut __t = v_38; let __i = __nm_ix(((__nm_btos(v_85)) as u64)); let __v = t_97; __nm_set("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __i, __v); __t };
x_100 = k_strata_kernel_query_plan_position_9d25ac82_u(a1.clone(), x_90.clone());
t_101 = Big::S(1i64);
if (((__nm_blt(t_101.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_101.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_102 = ((__nm_btos(t_101)) as u32);
x_103 = (a3.f_2).wrapping_add(t_102);
x_104 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_100.clone())) };
t_105 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(a4, x_90.clone());
{ let __nm_s = t_105.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_106 = __f0;
if (v_106) != 0 {
x_107 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_100.clone())) };
t_108 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_105.f_1, x_90);
{ let __nm_s = t_108.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_109 = __f0;
t_110 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(t_108.f_1, a2.f_2.clone(), v_109.clone());
{ let __nm_s = t_110.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_111 = __f0;
if (v_111) != 0 {
x_112 = { let mut __t = a3.f_1; let __v = v_109; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
t_113 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_100)) };
x_114 = Tstd_Tuple6_f3d756e4 { f_0: x_99, f_1: x_112.clone(), f_2: x_103, f_3: x_104, f_4: x_107, f_5: t_113 };
t_115 = __nm_bofu(((({x_112}.len() as u64)) as u128));
t_116 = __nm_bofu(((a0) as u128));
t_117 = __nm_beq(t_115, t_116);
if (t_117) != 0 {
t_118 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k80de6e0c();
t_119 = Tstd_Tuple2_5333032e { f_0: t_118, f_1: x_114 };
t_120 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_119)) };
r_127 = Tstd_Tuple2_e26fc650 { f_0: t_120, f_1: t_110.f_1 };
} else {
t_121 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_122 = (((x_103) >= (t_121)) as u8);
if (t_122) != 0 {
t_123 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k1fb89b05();
t_124 = Tstd_Tuple2_5333032e { f_0: t_123, f_1: x_114 };
t_125 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_124)) };
r_126 = Tstd_Tuple2_e26fc650 { f_0: t_125, f_1: t_110.f_1 };
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_114;
tcp_a4 = t_110.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_127 = r_126;
}
r_135 = r_127;
} else {
x_128 = Tstd_Tuple6_f3d756e4 { f_0: x_99, f_1: a3.f_1, f_2: x_103, f_3: x_104, f_4: x_107, f_5: a3.f_5 };
t_129 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_130 = (((x_103) >= (t_129)) as u8);
if (t_130) != 0 {
t_131 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k1fb89b05();
t_132 = Tstd_Tuple2_5333032e { f_0: t_131, f_1: x_128 };
t_133 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_132)) };
r_134 = Tstd_Tuple2_e26fc650 { f_0: t_133, f_1: t_110.f_1 };
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_128;
tcp_a4 = t_110.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_135 = r_134;
}
r_138 = r_135;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_136 = __f0;
t_137 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_136)) };
r_138 = Tstd_Tuple2_e26fc650 { f_0: t_137, f_1: t_110.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_138;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_139 = __f0;
t_140 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_139)) };
r_141 = Tstd_Tuple2_e26fc650 { f_0: t_140, f_1: t_108.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_141;
} else {
x_142 = Tstd_Tuple6_f3d756e4 { f_0: x_99, f_1: a3.f_1, f_2: x_103, f_3: x_104, f_4: a3.f_4, f_5: a3.f_5 };
t_143 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_144 = (((x_103) >= (t_143)) as u8);
if (t_144) != 0 {
t_145 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k1fb89b05();
t_146 = Tstd_Tuple2_5333032e { f_0: t_145, f_1: x_142 };
t_147 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_146)) };
r_148 = Tstd_Tuple2_e26fc650 { f_0: t_147, f_1: t_105.f_1 };
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_142;
tcp_a4 = t_105.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_149 = r_148;
}
r_152 = r_149;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_150 = __f0;
t_151 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_150)) };
r_152 = Tstd_Tuple2_e26fc650 { f_0: t_151, f_1: t_105.f_1 };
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
r_156 = r_153;
}
__nm_Tstrata_types_Result_475e6759::C1(__f0) => {
v_154 = __f0;
t_155 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_154)) };
r_156 = Tstd_Tuple2_e26fc650 { f_0: t_155, f_1: a4 };
}
_ => {
__nm_trap();
}
}
}
return r_156;
}
}

fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k1fb89b05__nm_init() -> Tstrata_kernel_query_plan_End {
return Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C2) };
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k1fb89b05() -> Tstrata_kernel_query_plan_End { __nm_konst(17261722366220523404u64, "k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k1fb89b05", k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k1fb89b05__nm_init) }

fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3__nm_init() -> Tstrata_types_Result_475e6759 {
let mut t_0: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_query_plan_Stream>::new());
return Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3() -> Tstrata_types_Result_475e6759 { __nm_konst(18050469813165969354u64, "k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3", k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3__nm_init) }

fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k60e7e586__nm_init() -> Tstd_Tuple2_acd9b332 {
let mut t_0: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_1: Big = Big::default();
t_0 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
t_1 = Big::S(0i64);
return Tstd_Tuple2_acd9b332 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k60e7e586() -> Tstd_Tuple2_acd9b332 { __nm_konst(3166509585413911185u64, "k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k60e7e586", k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k60e7e586__nm_init) }

fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k80de6e0c__nm_init() -> Tstrata_kernel_query_plan_End {
return Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C1) };
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k80de6e0c() -> Tstrata_kernel_query_plan_End { __nm_konst(11799370607134720396u64, "k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k80de6e0c", k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k80de6e0c__nm_init) }

fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k8b405ba7__nm_init() -> Tstrata_kernel_query_plan_End {
return Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k8b405ba7() -> Tstrata_kernel_query_plan_End { __nm_konst(2815617297970279005u64, "k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k8b405ba7", k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k8b405ba7__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId) -> Tstd_Tuple2_db21e8b9 {
let mut t_0: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_1: u32 = 0u32;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u32 = 0u32;
let mut t_6: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_8: u32 = 0u32;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u32 = 0u32;
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_33: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_34: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_35: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_36: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut v_41: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut x_42: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_43: u8 = 0u8;
let mut x_44: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut v_45: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_46: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_47: u8 = 0u8;
let mut t_48: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut t_49: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut t_50: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut v_54: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_55: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_56: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_58: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_59: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_60: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut r_61: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut t_62: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut v_63: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_64: Tstd_Tuple2_02b9dd6b = Tstd_Tuple2_02b9dd6b::__nm_zero();
let mut t_65: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_66: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_67: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_68: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_69: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_71: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_72: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_74: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_75: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_76: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_77: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_79: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_80: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_81: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_82: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut x_83: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_84: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_115: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_02b9dd6b| -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>>);
let mut t_116: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_117: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut v_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_119: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut r_120: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_121: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_122: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_123: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
t_0 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kfd089feb();
t_1 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_2 = __nm_bofu(((t_1) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_badd(t_2, t_3);
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_5 = ((__nm_btos(t_4)) as u32);
t_6 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0.f_0.clone(), a1.f_1.clone(), t_0, t_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_9 = __nm_bofu(((t_8) as u128));
t_10 = __nm_bofu((((v_7.len() as u64)) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
t_12 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kb8160f9a();
t_13 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kea36f95e();
t_14 = __nm_cat(t_13, &*{a2.f_0.clone()});
t_15 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k8420af38();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = a1.f_1.f_0;
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k9a4c8c9c();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_22 = __nm_bofu(((t_21) as u128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_20, &*{t_23});
t_25 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_24);
t_26 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa();
t_27 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k1965cb57();
t_28 = __nm_cat(t_27, &*{a2.f_0});
t_29 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k505dfa96();
t_30 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_28, t_29);
t_31 = { let mut __t = t_26; let __v = t_30; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
t_32 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_25, t_31);
t_33 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(t_32)) };
r_120 = Tstd_Tuple2_db21e8b9 { f_0: t_33, f_1: a0 };
} else {
t_34 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9();
t_35 = Tstd_Tuple2_db21e8b9 { f_0: t_34, f_1: a0 };
t_36 = t_35;
t_38 = 0u64;
t_39 = (v_7.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = v_7[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_41 = __f0.clone();
x_42 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_36.f_1, t_37.clone());
{ let __nm_s = x_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_43 = __f0;
if (v_43) != 0 {
x_44 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(x_42.f_1, t_37);
{ let __nm_s = x_44.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_45 = __f0;
x_46 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(x_44.f_1, a1.f_2.clone(), v_45.clone());
{ let __nm_s = x_46.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_47 = __f0;
if (v_47) != 0 {
t_48 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3();
t_49 = t_48;
t_51 = 0u64;
t_52 = (a1.f_4.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = a1.f_4[__nm_ix(t_51)].clone();
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1153bb03::C0 => {
r_61 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kbc1555ec();
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
v_54 = __f0;
t_55 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_45.clone())) };
t_56 = k_strata_kernel_expr_attribute_c35d369f_u(t_55, t_50.f_0);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_57 = __f0;
t_58 = { let mut __t = v_54; let __v = v_57; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
r_60 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_58)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_59 = __f0;
r_60 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kbc1555ec();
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
t_49 = r_61;
t_51 = (t_51).wrapping_add(1u64);
}
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1153bb03::C0 => {
t_62 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_41)) };
r_67 = Tstd_Tuple2_db21e8b9 { f_0: t_62, f_1: x_46.f_1 };
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
v_63 = __f0;
t_64 = Tstd_Tuple2_02b9dd6b { f_0: v_63, f_1: v_45 };
t_65 = { let mut __t = v_41; let __v = t_64; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
t_66 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_65)) };
r_67 = Tstd_Tuple2_db21e8b9 { f_0: t_66, f_1: x_46.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
} else {
t_68 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_41)) };
r_69 = Tstd_Tuple2_db21e8b9 { f_0: t_68, f_1: x_46.f_1 };
}
r_72 = r_69;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_70 = __f0;
t_71 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_70)) };
r_72 = Tstd_Tuple2_db21e8b9 { f_0: t_71, f_1: x_46.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_72;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_73 = __f0;
t_74 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_73)) };
r_75 = Tstd_Tuple2_db21e8b9 { f_0: t_74, f_1: x_44.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_75;
} else {
t_76 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_41)) };
r_77 = Tstd_Tuple2_db21e8b9 { f_0: t_76, f_1: x_42.f_1 };
}
r_80 = r_77;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_78 = __f0;
t_79 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_78)) };
r_80 = Tstd_Tuple2_db21e8b9 { f_0: t_79, f_1: x_42.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_81 = __f0.clone();
r_82 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_82;
t_38 = (t_38).wrapping_add(1u64);
}
x_83 = t_36;
{ let __nm_s = x_83.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_84 = __f0.clone();
t_115 = { let __c0 = a1.f_4; (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> { k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_85(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>>) };
t_116 = k_std_array_sort_6c3c2939_u(t_115, v_84);
t_117 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_116)) };
r_119 = Tstd_Tuple2_db21e8b9 { f_0: t_117, f_1: x_83.f_1 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_118 = __f0.clone();
r_119 = x_83;
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
r_123 = r_120;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_121 = __f0;
t_122 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_121)) };
r_123 = Tstd_Tuple2_db21e8b9 { f_0: t_122, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_123;
}

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k1965cb57__nm_init() -> Arc<String> {
return Arc::new(String::from("scan-bound:"));
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k1965cb57() -> Arc<String> { __nm_konst(5484798057490182651u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k1965cb57", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k1965cb57__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(5820437670503953456u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k505dfa96__nm_init() -> Arc<String> {
return Arc::new(String::from("the query is not served by a window of the object type"));
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k505dfa96() -> Arc<String> { __nm_konst(3861082939610996814u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k505dfa96", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k505dfa96__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k8420af38__nm_init() -> Arc<String> {
return Arc::new(String::from(" orders "));
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k8420af38() -> Arc<String> { __nm_konst(12130863918900768533u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k8420af38", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k8420af38__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3__nm_init() -> Tstd_Option_1153bb03 {
let mut t_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
return Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3() -> Tstd_Option_1153bb03 { __nm_konst(2641006139649329459u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k9a4c8c9c__nm_init() -> Arc<String> {
return Arc::new(String::from(" records, more than the scan bound of "));
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k9a4c8c9c() -> Arc<String> { __nm_konst(10634419455336726928u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k9a4c8c9c", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k9a4c8c9c__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_ka70895a1__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_ka70895a1() -> Tstd_Ordering { __nm_konst(16531768392397524722u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_ka70895a1", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_ka70895a1__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kb8160f9a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kb8160f9a() -> Tstrata_types_ErrorKind { __nm_konst(11486495295295363587u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kb8160f9a", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kb8160f9a__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kbc1555ec__nm_init() -> Tstd_Option_1153bb03 {
return Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kbc1555ec() -> Tstd_Option_1153bb03 { __nm_konst(3381966611996868263u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kbc1555ec", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kbc1555ec__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kcb216476__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kcb216476() -> Tstd_Ordering { __nm_konst(15828749110764343667u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kcb216476", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kcb216476__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kea36f95e__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kea36f95e() -> Arc<String> { __nm_konst(15366996270012595226u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kea36f95e", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kea36f95e__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kef692dc0__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kef692dc0() -> Tstd_Ordering { __nm_konst(16250766446152490535u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kef692dc0", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kef692dc0__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9__nm_init() -> Tstrata_types_Result_b4953279 {
let mut t_0: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_02b9dd6b>::new());
return Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9() -> Tstrata_types_Result_b4953279 { __nm_konst(9578694432754225351u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9__nm_init) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kfd089feb__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kfd089feb() -> Tstd_Option_9c2dd50d { __nm_konst(11542217549101108087u64, "k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kfd089feb", k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kfd089feb__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_85(mut cp_114: Arc<Vec<Tstrata_types_OrderKey>>, mut a0: Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_114; (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Tstd_Ordering { k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_86(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_86(mut cp_87: Tstd_Tuple2_02b9dd6b, mut cp_106: Arc<Vec<Tstrata_types_OrderKey>>, mut a0: Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering {
let mut x_88: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_89: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_90: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_91: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_95: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_96: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_97: Big = Big::default();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut t_101: Big = Big::default();
let mut t_102: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_103: Big = Big::default();
let mut t_104: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_105: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_107: Big = Big::default();
let mut t_108: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut x_109: u8 = 0u8;
let mut r_110: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_111: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_112: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_113: Tstd_Ordering = Tstd_Ordering::__nm_zero();
x_88 = cp_87.f_0;
x_89 = a0.f_0;
x_90 = cp_87.f_1;
x_91 = a0.f_1;
t_92 = Big::S(0i64);
t_93 = __nm_bofu((((x_88.len() as u64)) as u128));
t_94 = k_std_array_range_b5e8a0dd_u(t_92, t_93);
t_95 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_ka70895a1();
t_96 = t_95;
t_98 = 0u64;
t_99 = (t_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = t_94[__nm_ix(t_98)].clone();
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_112 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kef692dc0();
}
__nm_Tstd_Ordering::C1 => {
t_101 = __nm_bofu((((x_88.len() as u64)) as u128));
if (((__nm_blt(t_97.clone(), Big::S(0i64))) | (__nm_ble(t_101, t_97.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_102 = x_88[__nm_ix(((__nm_btos(t_97.clone())) as u64))].clone();
t_103 = __nm_bofu((((x_89.len() as u64)) as u128));
if (((__nm_blt(t_97.clone(), Big::S(0i64))) | (__nm_ble(t_103, t_97.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_104 = x_89[__nm_ix(((__nm_btos(t_97.clone())) as u64))].clone();
x_105 = k_strata_types_Value_cmp_bb1e0072_u(t_102, t_104);
t_107 = __nm_bofu((((cp_106.len() as u64)) as u128));
if (((__nm_blt(t_97.clone(), Big::S(0i64))) | (__nm_ble(t_107, t_97.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_108 = cp_106[__nm_ix(((__nm_btos(t_97)) as u64))].clone();
x_109 = t_108.f_1;
if (x_109) != 0 {
{ let __nm_s = x_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_110 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kcb216476();
}
__nm_Tstd_Ordering::C1 => {
r_110 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_ka70895a1();
}
__nm_Tstd_Ordering::C2 => {
r_110 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kef692dc0();
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
} else {
r_111 = x_105;
}
r_112 = r_111;
}
__nm_Tstd_Ordering::C2 => {
r_112 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kcb216476();
}
_ => {
__nm_trap();
}
}
}
t_96 = r_112;
t_98 = (t_98).wrapping_add(1u64);
}
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_113 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kef692dc0();
}
__nm_Tstd_Ordering::C1 => {
r_113 = k_strata_types_RecordId_cmp_56318dd7_u(x_90.f_0, x_91.f_0);
}
__nm_Tstd_Ordering::C2 => {
r_113 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kcb216476();
}
_ => {
__nm_trap();
}
}
}
return r_113;
}

pub fn k_strata_kernel_query_plan_Reader_passes_9e910be1_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstd_Option_28e54c83, mut a2: Tstrata_types_Record) -> Tstd_Tuple2_ce3ae208 {
let mut t_0: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_2: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
t_0 = k_strata_kernel_query_plan_Reader_evaluate_72879edc_u(a0.clone(), a1, a2.clone());
t_2 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_kernel_query_plan_Reader_passes_9e910be1_u_l_1(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
return k_strata_kernel_query_plan_Reader_absorb_72f586a4_u(a0, a2, t_0, t_2);
}

pub fn k_strata_kernel_query_plan_Reader_passes_9e910be1_u_l_1(mut a0: u8) -> u8 {
return 0u8;
}

pub fn k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Big, mut a4: u32) -> Tstd_Tuple2_00b809ce {
let mut t_0: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_1: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>);
let mut t_14: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u32 = 0u32;
let mut t_25: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_26: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_27: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_28: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_30: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_31: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_0 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(a0, a1, a2);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_1 = __f0;
t_2 = __nm_bofu((((v_1.len() as u64)) as u128));
t_3 = k_std_int_min_dc475d91_u(a3.clone(), t_2);
t_4 = __nm_bofu(((a4) as u128));
t_5 = __nm_bofu((((v_1.len() as u64)) as u128));
t_6 = __nm_bofu((((v_1.len() as u64)) as u128));
t_7 = k_std_int_min_dc475d91_u(a3.clone(), t_6);
t_8 = __nm_bsub(t_5, t_7);
t_9 = k_std_int_min_dc475d91_u(t_4, t_8);
t_10 = __nm_bofu((((v_1.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), t_3.clone()), t_9.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = __nm_arr_slice("strata.kernel.query_plan.Reader.scan", v_1.clone(), ((__nm_btos(t_3)) as u64), ((__nm_btos(t_9)) as u64));
t_13 = { (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_l_12(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>) };
t_14 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_15 = 0u64;
t_16 = (t_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.query_plan.Reader.scan");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
{ let __v = (&*(t_13.clone()))(t_11[__nm_ix(t_15)].clone()); __nm_push("strata.kernel.query_plan.Reader.scan", &mut t_14, __v); }
t_15 = (t_15).wrapping_add(1u64);
}
t_18 = __nm_bofu(((a4) as u128));
t_19 = __nm_badd(a3.clone(), t_18);
t_20 = __nm_bofu(((({v_1}.len() as u64)) as u128));
t_21 = __nm_blt(t_19, t_20);
if (t_21) != 0 {
t_22 = __nm_bofu(((a4) as u128));
t_23 = __nm_badd(a3, t_22);
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_23.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_24 = ((__nm_btos(t_23)) as u32);
t_25 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_24)) };
r_26 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_25)) };
} else {
r_26 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_kd30162ea();
}
t_27 = Tstd_Tuple2_40a9dfb6 { f_0: t_14, f_1: r_26 };
t_28 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_27)) };
r_31 = Tstd_Tuple2_00b809ce { f_0: t_28, f_1: t_0.f_1 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_29 = __f0;
t_30 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_29)) };
r_31 = Tstd_Tuple2_00b809ce { f_0: t_30, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

fn k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_kd30162ea__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_kd30162ea() -> Tstd_Option_05b8896e { __nm_konst(2098893330806710396u64, "k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_kd30162ea", k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_kd30162ea__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_l_12(mut a0: Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a4: Tstrata_kernel_query_plan_Start, mut a5: u32) -> Tstd_Tuple2_00b809ce {
let mut t_0: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_1: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_4: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_5: Tstd_Tuple2_02b9dd6b = Tstd_Tuple2_02b9dd6b::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_10: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_11: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut x_21: Big = Big::default();
let mut x_22: Big = Big::default();
let mut x_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: u32 = 0u32;
let mut t_28: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_29: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_30: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>);
let mut t_37: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut x_41: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_42: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_43: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_45: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_46: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_0 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(a0, a1, a2);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_1 = __f0;
t_2 = Big::S(0i64);
t_3 = Tstd_Tuple2_13075b9b { f_0: t_2, f_1: 1u8 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (v_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.Reader.scan_from");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = v_1[__nm_ix(t_6)].clone();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Start::C0 => {
r_15 = 1u8;
}
__nm_Tstrata_kernel_query_plan_Start::C1(__f0) => {
v_9 = __f0.clone();
t_10 = t_5.f_1.f_0;
r_15 = (((v_9.f_0) < (t_10.f_0)) as u8);
}
__nm_Tstrata_kernel_query_plan_Start::C2(__f0) => {
v_11 = __f0.clone();
t_12 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a3.clone(), t_5.f_1.clone());
t_13 = t_5.f_1.f_0;
t_14 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(a3.f_2.clone());
r_15 = k_strata_kernel_query_plan_is_after_e127fd68_u(t_12, t_13, v_11, t_14);
}
_ => {
__nm_trap();
}
}
}
t_16 = ((r_15) ^ (1u8));
t_17 = ((t_4.f_1) & (t_16));
if (t_17) != 0 {
t_18 = Big::S(1i64);
t_19 = __nm_badd(t_4.f_0, t_18);
r_20 = Tstd_Tuple2_13075b9b { f_0: t_19, f_1: 1u8 };
} else {
r_20 = Tstd_Tuple2_13075b9b { f_0: t_4.f_0, f_1: 0u8 };
}
t_4 = r_20;
t_6 = (t_6).wrapping_add(1u64);
}
x_21 = t_4.f_0;
x_22 = __nm_bofu(((a5) as u128));
x_23 = __nm_bofu((((v_1.len() as u64)) as u128));
t_24 = __nm_badd(x_21.clone(), x_22.clone());
t_25 = __nm_blt(t_24, x_23.clone());
if (t_25) != 0 {
t_26 = __nm_badd(x_21.clone(), x_22.clone());
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_26.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan_from", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_27 = ((__nm_btos(t_26)) as u32);
t_28 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_27)) };
r_29 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_28)) };
} else {
r_29 = k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_k20bd8839();
}
x_30 = r_29;
t_31 = __nm_bsub(x_23, x_21.clone());
t_32 = k_std_int_min_dc475d91_u(x_22, t_31);
t_33 = __nm_bofu((((v_1.len() as u64)) as u128));
if (((__nm_blt(x_21.clone(), Big::S(0i64))) | (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), x_21.clone())) | (__nm_blt(__nm_bsub(t_33.clone(), x_21.clone()), t_32.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan_from", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_34 = __nm_arr_slice("strata.kernel.query_plan.Reader.scan_from", v_1, ((__nm_btos(x_21)) as u64), ((__nm_btos(t_32)) as u64));
t_36 = { (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_l_35(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>) };
t_37 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_38 = 0u64;
t_39 = (t_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.query_plan.Reader.scan_from");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
{ let __v = (&*(t_36.clone()))(t_34[__nm_ix(t_38)].clone()); __nm_push("strata.kernel.query_plan.Reader.scan_from", &mut t_37, __v); }
t_38 = (t_38).wrapping_add(1u64);
}
x_41 = t_37;
t_42 = Tstd_Tuple2_40a9dfb6 { f_0: x_41, f_1: x_30 };
t_43 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_42)) };
r_46 = Tstd_Tuple2_00b809ce { f_0: t_43, f_1: t_0.f_1 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_44 = __f0;
t_45 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_44)) };
r_46 = Tstd_Tuple2_00b809ce { f_0: t_45, f_1: t_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_46;
}

fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_k20bd8839__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_k20bd8839() -> Tstd_Option_05b8896e { __nm_konst(518655861862309603u64, "k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_k20bd8839", k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_k20bd8839__nm_init) }

pub fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_l_35(mut a0: Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_Reader_shown_46474f87_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record) -> Tstd_Tuple2_f9962bfe {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut t_5: Arc<dyn Fn(u8) -> Tstrata_types_Record> = (Arc::new(|_p0: u8| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstrata_types_Record>);
t_0 = a0.f_1.f_1.clone();
t_1 = a0.f_1.f_3.clone();
t_2 = k_strata_kernel_read_redact_690b229f_u(a0.f_0.clone(), t_0, a0.f_2.clone(), t_1, a1.clone());
t_5 = { let __c0 = a1.clone(); (Arc::new(move |_a0: u8| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_shown_46474f87_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Record>) };
return k_strata_kernel_query_plan_Reader_absorb_ce2a3ec9_u(a0, a1, t_2, t_5);
}

pub fn k_strata_kernel_query_plan_Reader_shown_46474f87_u_l_3(mut cp_4: Tstrata_types_Record, mut a0: u8) -> Tstrata_types_Record {
return cp_4;
}

pub fn k_strata_kernel_query_plan_Reader_visible_84210cb8_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record) -> Tstd_Tuple2_ce3ae208 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_4: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
t_0 = a0.f_1.f_1.clone();
t_1 = a0.f_1.f_3.clone();
t_2 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.f_0.clone(), t_0, a1.clone(), t_1);
t_4 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_kernel_query_plan_Reader_visible_84210cb8_u_l_3(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
return k_strata_kernel_query_plan_Reader_absorb_72f586a4_u(a0, a1, t_2, t_4);
}

pub fn k_strata_kernel_query_plan_Reader_visible_84210cb8_u_l_3(mut a0: u8) -> u8 {
return 0u8;
}

pub fn k_strata_kernel_query_plan_Reader_window_084c6731_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Option_9c2dd50d, mut a3: u32) -> Tstd_Tuple2_00b809ce {
let mut t_0: u32 = 0u32;
let mut t_1: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_4: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_5: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut v_12: u8 = 0u8;
let mut t_13: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_15: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_16: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_18: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_19: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_23: Big = Big::default();
let mut x_24: Big = Big::default();
let mut t_25: u32 = 0u32;
let mut x_26: Big = Big::default();
let mut x_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_33: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_34: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_43: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_44: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_45: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_46: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_47: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_48: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut x_52: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_54: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_55: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut v_60: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_61: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut v_62: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_63: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_64: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_66: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_67: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_69: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_70: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_71: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_72: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_74: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_75: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_77: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_78: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_80: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_81: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_0 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_1 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0.f_0.clone(), a1.f_1, a2, t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e();
t_4 = Tstd_Tuple2_16e3b55b { f_0: t_3, f_1: a0 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Reader.window");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_2[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_10 = __f0.clone();
t_11 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_5.f_1, t_6.clone());
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_12 = __f0;
if (v_12) != 0 {
t_13 = { let mut __t = v_10; let __v = t_6; __nm_push("strata.kernel.query_plan.Reader.window", &mut __t, __v); __t };
t_14 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_13)) };
r_16 = Tstd_Tuple2_16e3b55b { f_0: t_14, f_1: t_11.f_1 };
} else {
t_15 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_10)) };
r_16 = Tstd_Tuple2_16e3b55b { f_0: t_15, f_1: t_11.f_1 };
}
r_19 = r_16;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_17 = __f0;
t_18 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_17)) };
r_19 = Tstd_Tuple2_16e3b55b { f_0: t_18, f_1: t_11.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_20 = __f0.clone();
r_21 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_21;
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = t_5.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_22 = __f0;
x_23 = __nm_bofu(((a3) as u128));
x_24 = __nm_bofu((((v_2.len() as u64)) as u128));
t_25 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
x_26 = __nm_bofu(((t_25) as u128));
x_27 = __nm_bofu((((v_22.len() as u64)) as u128));
t_28 = __nm_beq(x_24.clone(), x_26);
if (t_28) != 0 {
t_29 = Big::S(1i64);
t_30 = __nm_bsub(x_24, t_29);
t_31 = __nm_bofu((((v_2.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_32 = {v_2}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
r_33 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_32.f_0)) };
} else {
r_33 = k_strata_kernel_query_plan_Reader_window_084c6731_u_k78170af6();
}
x_34 = r_33;
t_35 = Big::S(0i64);
t_36 = __nm_blt(t_35, x_23.clone());
t_37 = __nm_blt(x_23.clone(), x_27.clone());
t_38 = ((t_36) & (t_37));
if (t_38) != 0 {
t_39 = Big::S(1i64);
t_40 = __nm_bsub(x_23.clone(), t_39);
t_41 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (__nm_ble(t_41, t_40.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_42 = v_22[__nm_ix(((__nm_btos(t_40)) as u64))].clone();
t_43 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_42.f_0)) };
r_47 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_43)) };
} else {
{ let __nm_s = x_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_46 = k_strata_kernel_query_plan_Reader_window_084c6731_u_k63d729bd();
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_44 = __f0;
t_45 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(v_44)) };
r_46 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
x_48 = r_47;
t_49 = Big::S(0i64);
t_50 = k_std_int_min_dc475d91_u(x_23, x_27);
t_51 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_49.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_49.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_52 = __nm_arr_slice("strata.kernel.query_plan.Reader.window", v_22, ((__nm_btos(t_49)) as u64), ((__nm_btos(t_50)) as u64));
t_53 = k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e();
t_54 = Tstd_Tuple2_16e3b55b { f_0: t_53, f_1: t_5.f_1 };
t_55 = t_54;
t_57 = 0u64;
t_58 = (x_52.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.query_plan.Reader.window");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = x_52[__nm_ix(t_57)].clone();
{ let __nm_s = t_55.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_60 = __f0.clone();
t_61 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_55.f_1, t_56);
{ let __nm_s = t_61.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_62 = __f0;
t_63 = { let mut __t = v_60; let __v = v_62; __nm_push("strata.kernel.query_plan.Reader.window", &mut __t, __v); __t };
t_64 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_63)) };
r_67 = Tstd_Tuple2_16e3b55b { f_0: t_64, f_1: t_61.f_1 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_65 = __f0;
t_66 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_65)) };
r_67 = Tstd_Tuple2_16e3b55b { f_0: t_66, f_1: t_61.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_68 = __f0.clone();
r_69 = t_55;
}
_ => {
__nm_trap();
}
}
}
t_55 = r_69;
t_57 = (t_57).wrapping_add(1u64);
}
{ let __nm_s = t_55.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_70 = __f0;
t_71 = Tstd_Tuple2_40a9dfb6 { f_0: v_70, f_1: x_48 };
t_72 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_71)) };
r_75 = Tstd_Tuple2_00b809ce { f_0: t_72, f_1: t_55.f_1 };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_73 = __f0;
t_74 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_73)) };
r_75 = Tstd_Tuple2_00b809ce { f_0: t_74, f_1: t_55.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_75;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_76 = __f0;
t_77 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_76)) };
r_78 = Tstd_Tuple2_00b809ce { f_0: t_77, f_1: t_5.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_78;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_79 = __f0;
t_80 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_79)) };
r_81 = Tstd_Tuple2_00b809ce { f_0: t_80, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_81;
}

fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k63d729bd__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k63d729bd() -> Tstd_Option_05b8896e { __nm_konst(14546421116898155658u64, "k_strata_kernel_query_plan_Reader_window_084c6731_u_k63d729bd", k_strata_kernel_query_plan_Reader_window_084c6731_u_k63d729bd__nm_init) }

fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k78170af6__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k78170af6() -> Tstd_Option_9c2dd50d { __nm_konst(9774672656064803823u64, "k_strata_kernel_query_plan_Reader_window_084c6731_u_k78170af6", k_strata_kernel_query_plan_Reader_window_084c6731_u_k78170af6__nm_init) }

fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e() -> Tstrata_types_Result_ead41353 { __nm_konst(17330791215949451493u64, "k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e", k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e__nm_init) }

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_51a4190c {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_18: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut x_19: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_20: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_21: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_22: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_23: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_24: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_25: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_26: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_27: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_28: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_29: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_30: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_31: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_32: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_35: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut x_36: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_37: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_38: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_39: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_40: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_41: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_42: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_43: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_44: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_45: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_46: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_47: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_48: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_49: Arc<String> = Arc::new(String::new());
let mut r_50: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_51: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Arc<String> = Arc::new(String::new());
let mut v_56: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_57: u8 = 0u8;
let mut v_58: i64 = 0i64;
let mut v_59: Arc<String> = Arc::new(String::new());
let mut v_60: i64 = 0i64;
let mut v_61: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_62: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_71: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_72: u8 = 0u8;
let mut t_73: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_74: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_75: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_76: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_77: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_78: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut v_80: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut v_82: Arc<String> = Arc::new(String::new());
let mut v_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_85: u8 = 0u8;
let mut t_86: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_87: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_88: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_89: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_90: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_93: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_126: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_127: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_145: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_147: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_150: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_155: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C4 => {
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C5 => {
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
x_14 = k_strata_kernel_query_plan_field_of_55b3a04b(v_12.clone());
x_15 = k_strata_kernel_query_plan_field_of_55b3a04b(v_13.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_12, a1);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_31 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_18 = __f0;
x_19 = k_strata_kernel_query_plan_flip_d1a56db3(v_11);
{ let __nm_s = x_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_20 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_18)) };
t_21 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_20 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_21)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_30 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_CmpOp::C2 => {
t_22 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_23 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_22 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_23)) };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_24 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_25 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_24 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_25)) };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_26 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_27 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_26 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_27)) };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_28 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_29 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_28 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_29)) };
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
_ => {
__nm_trap();
}
}
}
r_51 = r_32;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_34 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_13, a1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_48 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_35 = __f0;
x_36 = v_11;
{ let __nm_s = x_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_37 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_35)) };
t_38 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_37 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_38)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_47 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_CmpOp::C2 => {
t_39 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_40 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_39 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_40)) };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_41 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_42 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_41 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_42)) };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_43 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_44 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_43 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_44)) };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_45 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_46 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_45 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_46)) };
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
r_50 = r_48;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_49 = __f0;
r_50 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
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
r_155 = r_51;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
x_54 = k_strata_kernel_query_plan_field_of_55b3a04b(v_52);
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_127 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_56 = __f0;
{ let __nm_s = v_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_57 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_58 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_59 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_60 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_61 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_62 = __f0;
t_71 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_72 = k_std_array_all_5c74c297_u(t_71, v_62.clone());
if (x_72) != 0 {
t_73 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C1(v_62)) };
t_74 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_73)) };
t_75 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_74 };
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_75)) };
} else {
r_76 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_77;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_78 = __f0;
v_79 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_80 = __f0;
v_81 = __f1;
v_82 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_83 = __f0;
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_std_set_has_d3ea80de_u(t_84, a1.f_3, v_83.clone());
if (t_85) != 0 {
t_86 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C2(v_83)) };
t_87 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_86)) };
t_88 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_87 };
r_89 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_88)) };
} else {
r_89 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
r_126 = r_89;
}
__nm_Tstrata_types_Expr::C4 => {
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C5 => {
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_90 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_91 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_92 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_93 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_99 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_100 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_101 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_102 = __f0;
v_103 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_104 = __f0;
v_105 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_106 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_107 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_108 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
v_112 = __f3;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_113 = __f0;
v_114 = __f1;
v_115 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_116 = __f0;
v_117 = __f1;
v_118 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_119 = __f0;
v_120 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_121 = __f0;
v_122 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_123 = __f0;
v_124 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_125 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
_ => {
__nm_trap();
}
}
}
r_127 = r_126;
}
_ => {
__nm_trap();
}
}
}
r_155 = r_127;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_128 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_129 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_130 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_131 = __f0;
v_132 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_133 = __f0;
v_134 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_135 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_136 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_137 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_142 = __f0;
v_143 = __f1;
v_144 = __f2;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_145 = __f0;
v_146 = __f1;
v_147 = __f2;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_148 = __f0;
v_149 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_150 = __f0;
v_151 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_152 = __f0;
v_153 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_154 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
_ => {
__nm_trap();
}
}
}
return r_155;
}

fn k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9__nm_init() -> Tstd_Option_51a4190c {
return Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9() -> Tstd_Option_51a4190c { __nm_konst(4025478372946972208u64, "k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9", k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9__nm_init) }

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(mut a0: Tstrata_types_Value) -> u8 {
let mut v_64: u8 = 0u8;
let mut v_65: i64 = 0i64;
let mut v_66: Arc<String> = Arc::new(String::new());
let mut v_67: i64 = 0i64;
let mut v_68: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_70: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_64 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_65 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_66 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_67 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_68 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_69 = __f0;
r_70 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_70;
}

pub fn k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Option_bb81b09c) -> Tstrata_kernel_query_plan_QueryPlan {
let mut v_0: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
let mut x_1: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
let mut r_2: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bb81b09c::C0 => {
r_2 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0, a1);
}
__nm_Tstd_Option_bb81b09c::C1(__f0) => {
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

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u(mut a0: Tstrata_types_Expr, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<Vec<Tstrata_types_Expr>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut v_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_74: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(v_0)) };
r_74 = { let mut __t = a1; let __v = t_1; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_74 = { let mut __t = a1; let __v = t_4; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_5, v_6, v_7)) };
r_74 = { let mut __t = a1; let __v = t_8; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0;
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_9)) };
r_74 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
t_11 = k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5();
r_74 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C5 => {
t_12 = k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93();
r_74 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_13 = __f0;
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_13)) };
r_74 = { let mut __t = a1; let __v = t_14; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0;
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_15)) };
r_74 = { let mut __t = a1; let __v = t_16; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_17 = __f0;
t_18 = a1;
t_20 = 0u64;
t_21 = (v_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.query_plan.conjuncts");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = v_17[__nm_ix(t_20)].clone();
t_18 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(t_19, t_18);
t_20 = (t_20).wrapping_add(1u64);
}
r_74 = t_18;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_23 = __f0;
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_23)) };
r_74 = { let mut __t = a1; let __v = t_24; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
t_28 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_25, v_26, v_27)) };
r_74 = { let mut __t = a1; let __v = t_28; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_29, v_30)) };
r_74 = { let mut __t = a1; let __v = t_31; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_32 = __f0;
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_32)) };
r_74 = { let mut __t = a1; let __v = t_33; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_34 = __f0;
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_34)) };
r_74 = { let mut __t = a1; let __v = t_35; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_36 = __f0;
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_36)) };
r_74 = { let mut __t = a1; let __v = t_37; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_38 = __f0;
v_39 = __f1;
t_40 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_38, v_39)) };
r_74 = { let mut __t = a1; let __v = t_40; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_41, v_42)) };
r_74 = { let mut __t = a1; let __v = t_43; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_44 = __f0;
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_44)) };
r_74 = { let mut __t = a1; let __v = t_45; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_46 = __f0;
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_46)) };
r_74 = { let mut __t = a1; let __v = t_47; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_48 = __f0;
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_48)) };
r_74 = { let mut __t = a1; let __v = t_49; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
v_53 = __f3;
t_54 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_50, v_51, v_52, v_53)) };
r_74 = { let mut __t = a1; let __v = t_54; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_55, v_56, v_57)) };
r_74 = { let mut __t = a1; let __v = t_58; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_59, v_60, v_61)) };
r_74 = { let mut __t = a1; let __v = t_62; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_63, v_64)) };
r_74 = { let mut __t = a1; let __v = t_65; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_66, v_67)) };
r_74 = { let mut __t = a1; let __v = t_68; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_69, v_70)) };
r_74 = { let mut __t = a1; let __v = t_71; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_72 = __f0;
t_73 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_72)) };
r_74 = { let mut __t = a1; let __v = t_73; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_74;
}

fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
}

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93() -> Tstrata_types_Expr { __nm_konst(2718563818354774238u64, "k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93", k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93__nm_init) }

fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
}

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5() -> Tstrata_types_Expr { __nm_konst(1437164106404316196u64, "k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5", k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5__nm_init) }

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u(mut a0: Tstrata_kernel_query_plan_QueryPlan, mut a1: Tstd_Map_1853843c, mut a2: u64) -> u64 {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_c7491922 = Tstd_Option_c7491922::__nm_zero();
let mut v_3: Tstrata_kernel_query_plan_FieldStats = Tstrata_kernel_query_plan_FieldStats::__nm_zero();
let mut x_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: u64 = 0u64;
let mut x_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_10: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut x_14: u64 = 0u64;
let mut t_15: u8 = 0u8;
let mut r_16: u64 = 0u64;
let mut x_17: u64 = 0u64;
let mut x_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut x_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut r_22: u64 = 0u64;
let mut x_23: u64 = 0u64;
let mut t_24: u8 = 0u8;
let mut r_25: u64 = 0u64;
let mut x_26: u64 = 0u64;
let mut x_27: u64 = 0u64;
let mut x_28: u64 = 0u64;
let mut t_29: u8 = 0u8;
let mut r_30: u64 = 0u64;
let mut x_31: u64 = 0u64;
let mut x_32: u64 = 0u64;
let mut t_33: u8 = 0u8;
let mut r_34: u64 = 0u64;
let mut x_35: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut x_39: u64 = 0u64;
let mut v_40: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_42: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_43: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_44: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut x_48: u8 = 0u8;
let mut r_49: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut v_50: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_51: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut x_52: u64 = 0u64;
let mut x_53: u64 = 0u64;
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut v_57: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_58: u64 = 0u64;
let mut v_59: Arc<String> = Arc::new(String::new());
let mut r_60: u64 = 0u64;
let mut v_61: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_62: u64 = 0u64;
let mut t_63: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_68: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_69: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut x_73: u8 = 0u8;
let mut r_74: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut v_75: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_76: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut x_77: u64 = 0u64;
let mut x_78: u64 = 0u64;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut v_82: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_83: u64 = 0u64;
let mut v_84: Arc<String> = Arc::new(String::new());
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut v_92: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut r_96: u64 = 0u64;
let mut r_97: u64 = 0u64;
let mut v_98: Arc<String> = Arc::new(String::new());
let mut r_99: u64 = 0u64;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_99 = a2;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_beae0477_u(t_1, a1, v_0.f_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c7491922::C0 => {
r_97 = a2;
}
__nm_Tstd_Option_c7491922::C1(__f0) => {
v_3 = __f0;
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
x_28 = v_3.f_2;
t_29 = (((x_27) < (x_28)) as u8);
if (t_29) != 0 {
r_30 = 0u64;
} else {
r_30 = (x_27).wrapping_sub(x_28);
}
x_31 = r_30;
x_32 = v_3.f_1;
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
v_40 = __f0;
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed();
t_43 = t_42;
t_45 = 0u64;
t_46 = (v_3.f_3.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.query_plan.estimate");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = v_3.f_3[__nm_ix(t_45)].clone();
{ let __nm_s = t_43.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
x_48 = k_strata_types_Value_eq_f48447d0_u(t_44.f_0.clone(), v_41.clone());
if (x_48) != 0 {
r_49 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C1(t_44)) };
} else {
r_49 = k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed();
}
r_51 = r_49;
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
v_50 = __f0.clone();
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
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_59 = __f0;
r_60 = x_39;
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_60 = x_39;
}
_ => {
__nm_trap();
}
}
}
r_96 = r_60;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_61 = __f0;
t_62 = 0u64;
t_64 = 0u64;
t_65 = (v_61.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.query_plan.estimate");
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
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = v_3.f_3[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
x_73 = k_strata_types_Value_eq_f48447d0_u(t_69.f_0.clone(), t_63.clone());
if (x_73) != 0 {
r_74 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C1(t_69)) };
} else {
r_74 = k_strata_kernel_query_plan_estimate_1c8481f0_u_kf9d560ed();
}
r_76 = r_74;
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
v_75 = __f0.clone();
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
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_84 = __f0;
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
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_92 = __f0;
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
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_98 = __f0;
r_99 = a2;
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_query_plan_exactly_bd4f468e(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb {
let mut t_0: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_1: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
t_0 = Tstrata_types_IndexBound { f_0: a0.clone(), f_1: 1u8 };
t_1 = Tstrata_types_IndexBound { f_0: a0, f_1: 1u8 };
return Tstd_Tuple2_eb5678cb { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_fetch_c93eca5f_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_StateNeed) -> Tstrata_types_Result_ead41353 {
let mut t_0: u8 = 0u8;
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_9: u32 = 0u32;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_12: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_15: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_16: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_17: u8 = 0u8;
let mut v_18: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_19: u32 = 0u32;
let mut t_20: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_21: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_22: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_23: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_24: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: u8 = 0u8;
let mut v_30: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_31: u32 = 0u32;
let mut t_32: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_34: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_35: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_36: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut r_38: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_40: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, a1.clone());
if (t_0) != 0 {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_6 = __f0;
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_12 = __f0;
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_13 = __f0;
v_14 = __f1;
v_15 = __f2;
v_16 = __f3;
v_17 = __f4;
v_18 = __f5;
v_19 = __f6;
t_20 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_21 = a0.f_0.f_7;
t_22 = k_std_map_get_c0f25c9a_u(t_20, t_21, v_13);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_24 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_23 = __f0;
r_24 = k_std_map_values_f3310c06(v_23);
}
_ => {
__nm_trap();
}
}
}
r_38 = k_strata_kernel_query_plan_index_page_b3ecd293_u(r_24, v_14, v_15, v_16, v_17, v_18, v_19);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
v_29 = __f4;
v_30 = __f5;
v_31 = __f6;
t_32 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_33 = a0.f_0.f_7;
t_34 = k_std_map_get_c0f25c9a_u(t_32, t_33, v_25);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_36 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_35 = __f0;
r_36 = k_std_map_values_f3310c06(v_35);
}
_ => {
__nm_trap();
}
}
}
r_38 = k_strata_kernel_query_plan_pair_page_4a1187d5_u(r_36, v_26, v_27, v_28, v_29, v_30, v_31);
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_37 = __f0;
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
_ => {
__nm_trap();
}
}
}
r_40 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(r_38)) };
} else {
t_39 = k_strata_kernel_rules_insufficient_f1fa08ec(a1);
r_40 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_39)) };
}
return r_40;
}

fn k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(15446855313121533391u64, "k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b", k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b__nm_init) }

pub fn k_strata_kernel_query_plan_field_of_55b3a04b(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut v_33: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C4 => {
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C5 => {
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_16 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_17 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_18 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_23 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_24 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_25 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_26 = __f0;
v_27 = __f1;
v_28 = __f2;
v_29 = __f3;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_38 = __f0;
v_39 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_40 = __f0;
v_41 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_42 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

fn k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8() -> Tstd_Option_ac72a09a { __nm_konst(15751179393391096312u64, "k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8", k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8__nm_init) }

pub fn k_strata_kernel_query_plan_flip_d1a56db3(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_CmpOp {
let mut r_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k591223e5();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k2313232f();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6() -> Tstrata_types_CmpOp { __nm_konst(16238081715967533975u64, "k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6", k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80() -> Tstrata_types_CmpOp { __nm_konst(846196335947520687u64, "k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80", k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k2313232f__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k2313232f() -> Tstrata_types_CmpOp { __nm_konst(2271931879586503204u64, "k_strata_kernel_query_plan_flip_d1a56db3_k2313232f", k_strata_kernel_query_plan_flip_d1a56db3_k2313232f__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb() -> Tstrata_types_CmpOp { __nm_konst(9583229560068677081u64, "k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb", k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k591223e5__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k591223e5() -> Tstrata_types_CmpOp { __nm_konst(3854954840696544809u64, "k_strata_kernel_query_plan_flip_d1a56db3_k591223e5", k_strata_kernel_query_plan_flip_d1a56db3_k591223e5__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031() -> Tstrata_types_CmpOp { __nm_konst(17477019532274550650u64, "k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031", k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031__nm_init) }

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut v_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut v_22: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_25: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_28: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_34: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_37: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_45: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_46: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_47: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_51: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_52: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_53: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_56: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_59: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_60: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_64: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.followed");
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_66 = a1;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_66 = a1;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_66 = k_std_set_insert_9d1a40e7_u(t_6, a1, v_4);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_7 = __f0;
r_66 = a1;
}
__nm_Tstrata_types_Expr::C4 => {
r_66 = a1;
}
__nm_Tstrata_types_Expr::C5 => {
r_66 = a1;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_8 = __f0;
r_66 = a1;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_9 = __f0;
tcp_a0 = v_9;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_10 = __f0;
t_11 = a1;
t_13 = 0u64;
t_14 = (v_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.query_plan.followed");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10[__nm_ix(t_13)].clone();
t_11 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_12, t_11);
t_13 = (t_13).wrapping_add(1u64);
}
r_66 = t_11;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_16 = __f0;
t_17 = a1;
t_19 = 0u64;
t_20 = (v_16.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.query_plan.followed");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = v_16[__nm_ix(t_19)].clone();
t_17 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_18, t_17);
t_19 = (t_19).wrapping_add(1u64);
}
r_66 = t_17;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_22 = __f0;
v_23 = __f1;
v_24 = __f2;
x_25 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_23, a1);
tcp_a0 = v_24;
tcp_a1 = x_25;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
x_28 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_26, a1);
tcp_a0 = v_27;
tcp_a1 = x_28;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_29 = __f0;
tcp_a0 = v_29;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_30 = __f0;
tcp_a0 = v_30;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_31 = __f0;
tcp_a0 = v_31;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_32 = __f0;
v_33 = __f1;
x_34 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_32, a1);
tcp_a0 = v_33;
tcp_a1 = x_34;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
x_37 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_35, a1);
tcp_a0 = v_36;
tcp_a1 = x_37;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_38 = __f0;
tcp_a0 = v_38;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_39 = __f0;
tcp_a0 = v_39;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_40 = __f0;
tcp_a0 = v_40;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_41 = __f0;
v_42 = __f1;
v_43 = __f2;
v_44 = __f3;
x_45 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_41, a1);
x_46 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_42, x_45);
x_47 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_43, x_46);
tcp_a0 = v_44;
tcp_a1 = x_47;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
x_51 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_48, a1);
x_52 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_49, x_51);
tcp_a0 = v_50;
tcp_a1 = x_52;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_53 = __f0;
v_54 = __f1;
v_55 = __f2;
x_56 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_54, a1);
tcp_a0 = v_55;
tcp_a1 = x_56;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
x_59 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_57, a1);
tcp_a0 = v_58;
tcp_a1 = x_59;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
tcp_a0 = v_61;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_62 = __f0;
v_63 = __f1;
x_64 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_62, a1);
tcp_a0 = v_63;
tcp_a1 = x_64;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_65 = __f0;
tcp_a0 = v_65;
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
return r_66;
}
}

pub fn k_strata_kernel_query_plan_for_query_ada696e4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_kernel_query_plan_TypeStats) -> Tstrata_kernel_query_plan_TypeStats {
let mut x_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_c9bbe0e9| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>);
let mut t_14: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_16: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut r_17: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
x_0 = a1.f_1;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, a0.f_1, x_0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = k_std_map_empty_c746780d();
r_17 = Tstrata_kernel_query_plan_TypeStats { f_0: 0u64, f_1: t_3 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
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
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_10: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: u8 = 0u8;
t_8 = a0.f_0.f_0;
t_9 = k_strata_kernel_query_plan_indexable_e8945287_u(cp_7, t_8);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_10 = __f0;
r_12 = 1u8;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_11 = __f0;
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
let mut x_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut x_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
x_0 = k_strata_types_Value_cmp_bb1e0072_u(a0, a2);
if (a4) != 0 {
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
__nm_Tstd_Ordering::C0 => {
r_4 = x_3;
}
__nm_Tstd_Ordering::C1 => {
r_4 = k_strata_types_RecordId_cmp_56318dd7_u(a1, a3);
}
__nm_Tstd_Ordering::C2 => {
r_4 = x_3;
}
_ => {
__nm_trap();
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
let mut t_0: u8 = 0u8;
let mut t_1: u32 = 0u32;
let mut v_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u32 = 0u32;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: u8 = 0u8;
let mut t_7: u32 = 0u32;
let mut r_8: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_0 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(a1.f_2);
t_1 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(a0.f_1, a1.f_0, a2, a3, t_0, a4, t_1)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(a1.f_2);
t_4 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(a0.f_1, a1.f_0, a2, a3, t_3, a4, t_4)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C7(a0.f_1, a1.f_0, a2.f_0, v_5, v_6, a4, t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId, mut a2: Tstrata_types_IndexBound, mut a3: Tstrata_types_IndexBound, mut a4: u8, mut a5: Tstd_Option_7793767e, mut a6: u32) -> Arc<Vec<Tstrata_types_Record>> {
let mut t_13: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_14: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_25: Tstd_Set_c175244e = Tstd_Set_c175244e::__nm_zero();
let mut x_26: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
t_13 = { let __c0 = a1.clone(); let __c1 = a2; let __c2 = a3; let __c3 = a5; let __c4 = a4; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_14 = k_std_array_filter_7cea53a3_u(t_13, a0);
t_24 = { let __c0 = a1; let __c1 = a4; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_15(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_25 = k_std_set_of_array_72b533e0_u(t_24, x_14);
x_26 = k_std_set_elements_fa4cca79(t_25);
t_27 = Big::S(0i64);
t_28 = __nm_bofu(((a6) as u128));
t_29 = __nm_bofu((((x_26.len() as u64)) as u128));
t_30 = k_std_int_min_dc475d91_u(t_28, t_29);
t_31 = __nm_bofu((((x_26.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_27.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_27.clone()), t_30.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.index_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
return __nm_arr_slice("strata.kernel.query_plan.index_page", x_26, ((__nm_btos(t_27)) as u64), ((__nm_btos(t_30)) as u64));
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(mut cp_1: Tstrata_types_FieldId, mut cp_4: Tstrata_types_IndexBound, mut cp_5: Tstrata_types_IndexBound, mut cp_7: Tstd_Option_7793767e, mut cp_9: u8, mut a0: Tstrata_types_Record) -> u8 {
let mut x_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut v_8: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
x_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), cp_1);
t_3 = k_strata_kernel_query_plan_scalar_669f4979(x_2.clone());
if (t_3) != 0 {
t_6 = k_strata_kernel_query_plan_within_a5d8d58c_u(x_2.clone(), cp_4, cp_5);
if (t_6) != 0 {
{ let __nm_s = cp_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_10 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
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
let mut t_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_19 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_17.clone(), cp_18.clone());
t_20 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), cp_18);
return k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_19, cp_17.f_0, t_20, a0.f_0, cp_21);
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_567d44e7 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut t_11: u8 = 0u8;
let mut t_19: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut x_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_25: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_33: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_35: u64 = 0u64;
let mut v_36: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut r_41: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_46: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_50: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
t_0 = k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c();
x_1 = k_std_str_starts_with_27c40306_u(a1.clone(), t_0);
if (x_1) != 0 {
t_2 = k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232();
t_3 = __nm_cat(a1, &*{t_2});
r_50 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_3)) };
} else {
x_4 = k_std_str_char_len_96e96389(a1.clone());
t_5 = Big::S(1i64);
t_6 = __nm_blt(x_4.clone(), t_5);
if (t_6) != 0 {
r_22 = 0u8;
} else {
t_7 = Big::S(64i64);
t_8 = __nm_blt(t_7, x_4);
if (t_8) != 0 {
r_21 = 0u8;
} else {
t_9 = Big::S(0i64);
t_10 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_9);
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(t_10);
if (t_11) != 0 {
t_19 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_query_plan_indexable_e8945287_u_l_12(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_20 = k_std_str_all_chars_2cab6ee1_u(a1.clone(), t_19);
} else {
r_20 = 0u8;
}
r_21 = r_20;
}
r_22 = r_21;
}
if (r_22) != 0 {
x_23 = Tstrata_types_FieldId { f_0: a1.clone() };
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_25 = k_std_map_get_57f6cd71_u(t_24, a0.f_2, x_23.clone());
{ let __nm_s = x_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_26 = k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b();
t_27 = a0.f_0.f_0;
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(a1, &*{t_28});
r_46 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_29)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_30 = __f0;
{ let __nm_s = v_30.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = v_30.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_33 = __f0.clone();
r_37 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_37 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
t_38 = k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b();
t_39 = __nm_cat(a1, &*{t_38});
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_39)) };
} else {
t_40 = Tstd_Tuple2_0a298ea2 { f_0: x_23, f_1: v_30 };
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C0(t_40)) };
}
r_45 = r_41;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac();
t_44 = __nm_cat(a1, &*{t_43});
r_45 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_44)) };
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
r_49 = r_46;
} else {
t_47 = k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e();
t_48 = __nm_cat(a1, &*{t_47});
r_49 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_48)) };
}
r_50 = r_49;
}
return r_50;
}

fn k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a system attribute, which the record index does not hold"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232() -> Arc<String> { __nm_konst(9744226568420169767u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232", k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field name"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e() -> Arc<String> { __nm_konst(10417970725217929484u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e", k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a list field, whose index holds its items, not its value"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b() -> Arc<String> { __nm_konst(10242394447632496611u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b", k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field of "));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b() -> Arc<String> { __nm_konst(6463271324134655559u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b", k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a read condition, and candidates taken from its index would show through the order and the page boundaries what a reader may not read"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac() -> Arc<String> { __nm_konst(6828058986765254199u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac", k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c() -> Arc<String> { __nm_konst(14472249362615456705u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c", k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c__nm_init) }

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_l_12(mut a0: u32) -> u8 {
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

pub fn k_strata_kernel_query_plan_is_after_e127fd68_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_RecordId, mut a2: Tstrata_types_IndexPosition, mut a3: u8) -> u8 {
let mut x_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
x_0 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(a0, a1, a2.f_0, a2.f_1, a3);
t_1 = k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744();
return k_std_Ordering_eq_f93106f1_u(x_0, t_1);
}

fn k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744() -> Tstd_Ordering { __nm_konst(4378387292882180003u64, "k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744", k_strata_kernel_query_plan_is_after_e127fd68_u_k0b837744__nm_init) }

pub fn k_strata_kernel_query_plan_keyable_0352fa7a(mut a0: Tstrata_types_Value) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = k_strata_kernel_limits_encoded_len_e589fe17(a0);
t_1 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
return __nm_ble(t_0, t_1);
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Tstrata_kernel_query_plan_Resolved {
let mut t_13: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_14: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_18: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_20: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut x_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstd_Tuple2_eb5678cb { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb>);
let mut t_29: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut r_33: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_34: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_35: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_list_streams_b3851882_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_14 = k_std_array_any_8ead2542_u(t_13, a0.clone());
if (x_14) != 0 {
r_35 = k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b();
} else {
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
t_24 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_25 = __nm_blt(t_24, x_21);
if (t_25) != 0 {
r_33 = k_strata_kernel_query_plan_list_streams_b3851882_k9cb4571b();
} else {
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
let mut v_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut t_4: u8 = 0u8;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut v_7: i64 = 0i64;
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_10: u8 = 0u8;
let mut v_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_12: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_query_plan_keyable_0352fa7a(a0);
r_12 = ((t_2) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_query_plan_keyable_0352fa7a(a0);
r_12 = ((t_4) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_query_plan_keyable_0352fa7a(a0);
r_12 = ((t_6) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_query_plan_keyable_0352fa7a(a0);
r_12 = ((t_8) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_query_plan_keyable_0352fa7a(a0);
r_12 = ((t_10) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_11 = __f0.clone();
r_12 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882_l_15(mut a0: Tstrata_types_Value) -> u8 {
let mut t_16: u8 = 0u8;
t_16 = k_strata_kernel_types_Value_is_null_1f043704(a0);
return ((t_16) ^ (1u8));
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882_l_27(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb {
return k_strata_kernel_query_plan_exactly_bd4f468e(a0);
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_e957be88 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_3: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_13: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_query_plan_scalar_669f4979(v_0.clone());
if (t_1) != 0 {
t_2 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(v_0)) };
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_2)) };
} else {
r_3 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
r_50 = r_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_d3ea80de_u(t_10, a1.f_3, v_9.clone());
if (t_11) != 0 {
t_12 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C1(v_9)) };
r_13 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_12)) };
} else {
r_13 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
r_50 = r_13;
}
__nm_Tstrata_types_Expr::C4 => {
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C5 => {
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_14 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_16 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_17 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_23 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_24 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_30 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_31 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_32 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_49 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

fn k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e__nm_init() -> Tstd_Option_e957be88 {
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e() -> Tstd_Option_e957be88 { __nm_konst(17282760488732169454u64, "k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e", k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e__nm_init) }

fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init() -> Tstd_Option_e957be88 {
let mut t_0: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
t_0 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C2) };
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d() -> Tstd_Option_e957be88 { __nm_konst(1638002156136690206u64, "k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d", k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init) }

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u(mut a0: Tstrata_kernel_query_plan_Operand, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_9: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_10: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_11: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_0 = __f0;
r_11 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_ede6dc89_u(t_2, a1, v_1);
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_5 = k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_4 = __f0;
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
r_11 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_5)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_661ee55f::C0 => {
r_10 = k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d();
}
__nm_Tstd_Option_661ee55f::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_9 = k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3();
}
__nm_Tstrata_types_Principal::C1 => {
r_9 = k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_7 = __f0;
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_7.f_0)) };
r_9 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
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

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d() -> Tstd_Option_c822ccc5 { __nm_konst(402512253906947021u64, "k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d", k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d__nm_init) }

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea() -> Tstrata_types_Value { __nm_konst(11393827284432605073u64, "k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea", k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea__nm_init) }

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3() -> Tstd_Option_c822ccc5 { __nm_konst(11182264082580280207u64, "k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3", k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init) }

pub fn k_strata_kernel_query_plan_order_value_711cfc0d_u(mut a0: Tstrata_types_Record, mut a1: Arc<String>) -> Tstrata_types_Value {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_3: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
t_1 = k_strata_kernel_expr_attribute_c35d369f_u(t_0, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_2 = __f0;
r_4 = v_2;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_3 = __f0;
r_4 = k_strata_kernel_query_plan_order_value_711cfc0d_u_k141a75c0();
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_kernel_query_plan_order_value_711cfc0d_u_k141a75c0__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_query_plan_order_value_711cfc0d_u_k141a75c0() -> Tstrata_types_Value { __nm_konst(1294762578671832161u64, "k_strata_kernel_query_plan_order_value_711cfc0d_u_k141a75c0", k_strata_kernel_query_plan_order_value_711cfc0d_u_k141a75c0__nm_init) }

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_10: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_11: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut r_22: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_23: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_24: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384();
t_1 = __nm_seq(&*{a1.clone()}, &*{t_0});
t_2 = k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208();
t_3 = __nm_seq(&*{a1.clone()}, &*{t_2});
t_4 = ((t_1) | (t_3));
if (t_4) != 0 {
r_24 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
t_5 = k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609();
t_6 = k_std_str_starts_with_27c40306_u(a1.clone(), t_5);
if (t_6) != 0 {
t_7 = k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281();
t_8 = __nm_cat(a1, &*{t_7});
r_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_8)) };
} else {
t_9 = k_strata_kernel_query_plan_indexable_e8945287_u(a0, a1.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_10 = __f0;
t_11 = v_10.f_1.f_2;
t_12 = k_strata_kernel_query_plan_rangeable_fa804c60(t_11);
if (t_12) != 0 {
r_20 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
t_13 = k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9();
t_14 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_15 = __nm_bdec(t_14);
t_16 = k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_13, &*{t_17});
t_19 = __nm_cat(a1, &*{t_18});
r_20 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_19)) };
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_21 = __f0;
r_22 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609() -> Arc<String> { __nm_konst(13330169132831165142u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609", k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2() -> Tstrata_types_Result_6525f067 { __nm_konst(11682952465761816954u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2", k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208__nm_init() -> Arc<String> {
return Arc::new(String::from("$updated_at"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208() -> Arc<String> { __nm_konst(5269006204943104847u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208", k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an integer or time field, and the pair index orders only integers and times (text longer than "));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9() -> Arc<String> { __nm_konst(6512935013681597166u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9", k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384() -> Arc<String> { __nm_konst(16124999064113411445u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384", k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a system attribute the pair index does not order by (it orders by $created_at, $updated_at and integer and time fields)"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281() -> Arc<String> { __nm_konst(17114519283773059598u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281", k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes has no key, and references and truth values have no order)"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b() -> Arc<String> { __nm_konst(13111756689632882118u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b", k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b__nm_init) }

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstd_Option_e029f5cd) -> Tstrata_types_Result_3de91a2c {
let mut v_0: u32 = 0u32;
let mut r_1: u32 = 0u32;
let mut v_2: u32 = 0u32;
let mut r_3: u32 = 0u32;
let mut x_4: u32 = 0u32;
let mut x_5: u32 = 0u32;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Big = Big::default();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut r_22: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_1 = k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(0u8);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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
t_7 = (((x_4) > (x_5)) as u8);
if (t_7) != 0 {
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
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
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

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId, mut a2: Tstrata_types_Value, mut a3: Arc<String>, mut a4: u8, mut a5: Tstd_Option_7793767e, mut a6: u32) -> Arc<Vec<Tstrata_types_Record>> {
let mut t_0: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_6: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstd_Tuple2_441a7394 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394>);
let mut t_11: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut x_15: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_441a7394| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8>);
let mut x_23: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_441a7394| -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>>);
let mut t_32: Tstd_Set_e8c88a55 = Tstd_Set_e8c88a55::__nm_zero();
let mut x_33: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_41: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_441a7394| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>);
let mut t_42: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut r_46: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_query_plan_scalar_669f4979(a2.clone());
if (t_0) != 0 {
t_5 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_6 = k_std_array_filter_7cea53a3_u(t_5, a0);
t_10 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Tuple2_441a7394 { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394>) };
t_11 = Arc::new(Vec::<Tstd_Tuple2_441a7394>::new());
t_12 = 0u64;
t_13 = (x_6.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.query_plan.pair_page");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
{ let __v = (&*(t_10.clone()))(x_6[__nm_ix(t_12)].clone()); __nm_push("strata.kernel.query_plan.pair_page", &mut t_11, __v); }
t_12 = (t_12).wrapping_add(1u64);
}
x_15 = t_11;
t_22 = { let __c0 = a5; let __c1 = a4; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> u8 { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_16(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8>) };
x_23 = k_std_array_filter_0e60150a_u(t_22, x_15);
t_31 = { let __c0 = a4; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>>) };
t_32 = k_std_set_of_array_ba78f77f_u(t_31, x_23);
x_33 = k_std_set_elements_44831743(t_32);
t_34 = Big::S(0i64);
t_35 = __nm_bofu(((a6) as u128));
t_36 = __nm_bofu((((x_33.len() as u64)) as u128));
t_37 = k_std_int_min_dc475d91_u(t_35, t_36);
t_38 = __nm_bofu((((x_33.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (((__nm_blt(t_37.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), t_34.clone())) | (__nm_blt(__nm_bsub(t_38.clone(), t_34.clone()), t_37.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.pair_page", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_39 = __nm_arr_slice("strata.kernel.query_plan.pair_page", x_33, ((__nm_btos(t_34)) as u64), ((__nm_btos(t_37)) as u64));
t_41 = { (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Tstrata_types_Record { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_40(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>) };
t_42 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_43 = 0u64;
t_44 = (t_39.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.query_plan.pair_page");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(t_39[__nm_ix(t_43)].clone()); __nm_push("strata.kernel.query_plan.pair_page", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
r_46 = t_42;
} else {
r_46 = k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c();
}
return r_46;
}

fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(7759072914188730994u64, "k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c", k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c__nm_init) }

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_1(mut cp_2: Tstrata_types_FieldId, mut cp_4: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_2);
return k_strata_types_Value_eq_f48447d0_u(t_3, cp_4);
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_16(mut cp_17: Tstd_Option_7793767e, mut cp_20: u8, mut a0: Tstd_Tuple2_441a7394) -> u8 {
let mut v_18: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_19: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_21: u8 = 0u8;
{ let __nm_s = cp_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_21 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_18 = __f0;
t_19 = a0.f_1.f_0;
r_21 = k_strata_kernel_query_plan_is_after_e127fd68_u(a0.f_0, t_19, v_18, cp_20);
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_24(mut cp_30: u8, mut a0: Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_30; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Tstd_Ordering { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_25(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_25(mut cp_26: Tstd_Tuple2_441a7394, mut cp_29: u8, mut a0: Tstd_Tuple2_441a7394) -> Tstd_Ordering {
let mut t_27: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_27 = cp_26.f_1.f_0;
t_28 = a0.f_1.f_0;
return k_strata_kernel_query_plan_index_cmp_21965ad2_u(cp_26.f_0, t_27, a0.f_0, t_28, cp_29);
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_40(mut a0: Tstd_Tuple2_441a7394) -> Tstrata_types_Record {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_7(mut cp_8: Arc<String>, mut a0: Tstrata_types_Record) -> Tstd_Tuple2_441a7394 {
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_9 = k_strata_kernel_query_plan_order_value_711cfc0d_u(a0.clone(), cp_8);
return Tstd_Tuple2_441a7394 { f_0: t_9, f_1: a0 };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut a2: Tstrata_types_OrderKey) -> Tstrata_types_Result_e4ffcd7d {
let mut t_0: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_3: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_4: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_10: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_11: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_12: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_13: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_14: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_15: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_28: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_29: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_30: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_31: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_32: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_33: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_34: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_35: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_36: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_37: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_38: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut v_43: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_44: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_45: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_46: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_47: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_48: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_49: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut v_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut v_60: Arc<String> = Arc::new(String::new());
let mut r_61: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_62: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_63: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_64: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_65: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_66: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_67: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_68: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_69: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut v_73: Arc<String> = Arc::new(String::new());
let mut r_74: Arc<String> = Arc::new(String::new());
let mut v_75: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_76: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut r_83: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u(a0.clone(), a2.f_0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_8 = __nm_seq(&*{t_4.f_0.clone()}, &*{a2.f_0.clone()});
if (t_8) != 0 {
r_33 = t_3;
} else {
{ let __nm_s = t_4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_9 = __f0;
t_10 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_4.f_0.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_11 = __f0;
t_12 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_9)) };
t_13 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_14 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_11.f_0, f_1: t_12, f_2: t_13 };
t_15 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_14)) };
r_28 = Tstd_Tuple2_e4792496 { f_0: t_15, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72();
{ let __nm_s = t_3.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_18 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf();
t_19 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a();
t_20 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432();
t_21 = __nm_cat(t_20, &*{v_16});
t_22 = __nm_cat(a2.f_0.clone(), &*{t_21});
t_23 = __nm_cat(t_19, &*{t_22});
t_24 = __nm_cat(t_4.f_0, &*{t_23});
t_25 = __nm_cat(t_18, &*{t_24});
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_25)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_26 = __f0.clone();
r_27 = t_3.f_1;
}
_ => {
__nm_trap();
}
}
}
r_28 = Tstd_Tuple2_e4792496 { f_0: t_17, f_1: r_27 };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_28;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_29 = __f0;
r_32 = t_3;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_30 = __f0;
v_31 = __f1;
r_32 = t_3;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
r_35 = r_33;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_34 = __f0.clone();
r_35 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_35;
t_5 = (t_5).wrapping_add(1u64);
}
x_36 = t_3;
t_37 = x_36;
t_39 = 0u64;
t_40 = (a1.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = a1[__nm_ix(t_39)].clone();
{ let __nm_s = t_37.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_42 = __nm_seq(&*{t_38.f_0.clone()}, &*{a2.f_0.clone()});
if (t_42) != 0 {
r_66 = t_37;
} else {
{ let __nm_s = t_38.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_43 = __f0;
r_65 = t_37;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_44 = __f0;
t_45 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_38.f_0.clone());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_46 = __f0;
t_47 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_48 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_46.f_0, f_1: v_44, f_2: t_47 };
t_49 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_48)) };
r_62 = Tstd_Tuple2_e4792496 { f_0: t_49, f_1: t_37.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_50 = __f0;
t_51 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72();
{ let __nm_s = t_37.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_52 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf();
t_53 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a();
t_54 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432();
t_55 = __nm_cat(t_54, &*{v_50});
t_56 = __nm_cat(a2.f_0.clone(), &*{t_55});
t_57 = __nm_cat(t_53, &*{t_56});
t_58 = __nm_cat(t_38.f_0, &*{t_57});
t_59 = __nm_cat(t_52, &*{t_58});
r_61 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_59)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_60 = __f0.clone();
r_61 = t_37.f_1;
}
_ => {
__nm_trap();
}
}
}
r_62 = Tstd_Tuple2_e4792496 { f_0: t_51, f_1: r_61 };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_62;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_65 = t_37;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
r_68 = r_66;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_37;
}
_ => {
__nm_trap();
}
}
}
t_37 = r_68;
t_39 = (t_39).wrapping_add(1u64);
}
x_69 = t_37;
{ let __nm_s = x_69.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd91190e::C0 => {
{ let __nm_s = x_69.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_70 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b();
t_71 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66();
t_72 = __nm_cat(a2.f_0, &*{t_71});
r_74 = __nm_cat(t_70, &*{t_72});
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
r_76 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(r_74)) };
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_75 = __f0;
r_76 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_76;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f();
t_79 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df();
t_80 = __nm_cat(t_79, &*{v_77});
t_81 = __nm_cat(a2.f_0, &*{t_80});
t_82 = __nm_cat(t_78, &*{t_81});
r_83 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
return r_83;
}

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432__nm_init() -> Arc<String> {
return Arc::new(String::from(") cannot serve it: "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432() -> Arc<String> { __nm_konst(614045462467347031u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432", k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df__nm_init() -> Arc<String> {
return Arc::new(String::from(") serves it: "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df() -> Arc<String> { __nm_konst(15705547375681431469u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df", k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf__nm_init() -> Arc<String> {
return Arc::new(String::from("the pair index ("));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf() -> Arc<String> { __nm_konst(12013228901547984445u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf", k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66__nm_init() -> Arc<String> {
return Arc::new(String::from(") would serve."));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66() -> Arc<String> { __nm_konst(5048945102207607373u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66", k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc__nm_init() -> Tstd_Tuple2_e4792496 {
let mut t_0: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstd_Tuple2_e4792496 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc() -> Tstd_Tuple2_e4792496 { __nm_konst(2466518182153952013u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc", k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72__nm_init() -> Tstd_Option_cd91190e {
return Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72() -> Tstd_Option_cd91190e { __nm_konst(13768645303640399882u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72", k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a() -> Arc<String> { __nm_konst(8131159403459657083u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a", k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f__nm_init() -> Arc<String> {
return Arc::new(String::from("no pair index (field, "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f() -> Arc<String> { __nm_konst(7844887180710020714u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f", k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b__nm_init() -> Arc<String> {
return Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level on another field, which a pair index (field, "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b() -> Arc<String> { __nm_konst(4627098884771045050u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b", k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b__nm_init) }

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut x_7: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut r_13: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut x_14: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut v_15: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_23: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_37: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_38: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_40: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_41: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_42: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut v_46: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_47: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_48: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_49: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_50: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_51: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_52: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_53: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut r_57: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_58: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_59: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_60: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_61: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_62: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_63: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_64: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_65: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_66: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_67: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_72: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_73: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_74: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_75: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_76: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_77: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_78: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut r_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_83: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_84: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_85: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_86: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_87: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_88: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_89: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_90: Arc<String> = Arc::new(String::new());
let mut r_91: Arc<String> = Arc::new(String::new());
let mut v_92: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_93: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_94: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: u8 = 0u8;
let mut t_97: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_98: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_101: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_105: u8 = 0u8;
let mut r_106: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut x_107: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_108: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_109: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_110: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_111: u64 = 0u64;
let mut t_112: u64 = 0u64;
let mut v_114: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_115: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_116: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_117: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_118: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_119: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_120: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_121: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_122: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_123: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut v_127: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_128: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_129: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_130: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_131: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut v_132: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut r_133: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_134: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_136: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_137: u64 = 0u64;
let mut t_138: u64 = 0u64;
let mut v_140: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_141: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_142: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_143: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_144: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut r_145: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut x_146: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_147: Big = Big::default();
let mut t_148: Big = Big::default();
let mut t_149: u8 = 0u8;
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_158: u8 = 0u8;
let mut t_159: u8 = 0u8;
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_165: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_166: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_167: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_168: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut r_169: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_170: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_171: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_172: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_173: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_174: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_175: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_176: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_177: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_178: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_179: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_180: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut r_187: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut x_188: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_189: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_192: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut r_197: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_198: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_199: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_200: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_201: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_202: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_203: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
x_0 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_1, x_0.clone());
if (t_2) != 0 {
r_203 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435();
} else {
t_3 = Big::S(0i64);
t_4 = __nm_beq(x_0, t_3);
if (t_4) != 0 {
r_13 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba();
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_query", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_7 = a1.f_4[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb();
t_9 = __nm_seq(&*{x_7.f_0.clone()}, &*{t_8});
t_10 = ((x_7.f_1.clone()) ^ (1u8));
t_11 = ((t_9) & (t_10));
if (t_11) != 0 {
r_12 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba();
} else {
r_12 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C1(x_7)) };
}
r_13 = r_12;
}
x_14 = r_13;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_20 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6();
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31();
t_17 = __nm_cat(t_16, &*{v_15.f_0});
t_18 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c();
t_19 = __nm_cat(t_17, &*{t_18});
r_20 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_19)) };
}
_ => {
__nm_trap();
}
}
}
r_202 = r_20;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_23 = k_std_map_get_72d7be2b_u(t_22, a0.f_1, a1.f_1.clone());
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_24 = a1.f_1.f_0;
t_25 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48();
t_26 = __nm_cat(t_24, &*{t_25});
r_201 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_26)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208();
x_29 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_21, t_28);
t_30 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65();
t_31 = t_30;
t_33 = 0u64;
t_34 = (x_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = x_29[__nm_ix(t_33)].clone();
t_36 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_32, a1.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_38 = t_31;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_37 = __f0;
r_38 = { let mut __t = t_31; let __v = v_37; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_38;
t_33 = (t_33).wrapping_add(1u64);
}
x_39 = t_31;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
t_40 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_39.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_39[__nm_ix(t_43)].clone();
{ let __nm_s = t_42.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_46 = __f0;
{ let __nm_s = t_41.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_47 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), t_42.f_0);
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_48 = __f0;
t_49 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_46)) };
t_50 = k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00();
t_51 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_48.f_0, f_1: t_49, f_2: t_50 };
t_52 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_51)) };
t_53 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_52)) };
r_58 = Tstd_Tuple2_1aab4c24 { f_0: t_53, f_1: t_41.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_54 = __f0;
t_55 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41();
{ let __nm_s = t_41.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_54)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_56 = __f0.clone();
r_57 = t_41.f_1;
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstd_Tuple2_1aab4c24 { f_0: t_55, f_1: r_57 };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_59 = __f0.clone();
r_60 = t_41;
}
_ => {
__nm_trap();
}
}
}
r_64 = r_60;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_61 = __f0;
r_64 = t_41;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_62 = __f0;
v_63 = __f1;
r_64 = t_41;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_64;
t_43 = (t_43).wrapping_add(1u64);
}
x_65 = t_41;
t_66 = x_65;
t_68 = 0u64;
t_69 = (x_39.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_39[__nm_ix(t_68)].clone();
{ let __nm_s = t_67.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_71 = __f0;
r_88 = t_66;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_72 = __f0;
{ let __nm_s = t_66.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_73 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), t_67.f_0);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00();
t_76 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_74.f_0, f_1: v_72, f_2: t_75 };
t_77 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_76)) };
t_78 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_77)) };
r_83 = Tstd_Tuple2_1aab4c24 { f_0: t_78, f_1: t_66.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_79 = __f0;
t_80 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41();
{ let __nm_s = t_66.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_79)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_81 = __f0.clone();
r_82 = t_66.f_1;
}
_ => {
__nm_trap();
}
}
}
r_83 = Tstd_Tuple2_1aab4c24 { f_0: t_80, f_1: r_82 };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_84 = __f0.clone();
r_85 = t_66;
}
_ => {
__nm_trap();
}
}
}
r_88 = r_85;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_86 = __f0;
v_87 = __f1;
r_88 = t_66;
}
_ => {
__nm_trap();
}
}
}
t_66 = r_88;
t_68 = (t_68).wrapping_add(1u64);
}
x_89 = t_66;
{ let __nm_s = x_89.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
{ let __nm_s = x_89.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_91 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_90 = __f0;
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
r_93 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(r_91)) };
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_92 = __f0;
r_93 = v_92;
}
_ => {
__nm_trap();
}
}
}
r_200 = r_93;
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb();
t_96 = __nm_seq(&*{v_94.f_0.clone()}, &*{t_95});
if (t_96) != 0 {
r_199 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912();
} else {
t_97 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), v_94.f_0.clone());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db();
t_100 = t_99;
t_102 = 0u64;
t_103 = (x_39.len() as u64);
'l_L_104: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = x_39[__nm_ix(t_102)].clone();
t_105 = __nm_seq(&*{t_101.f_0}, &*{v_94.f_0.clone()});
if (t_105) != 0 {
r_106 = { let mut __t = t_100; let __v = t_101.f_1; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
} else {
r_106 = t_100;
}
t_100 = r_106;
t_102 = (t_102).wrapping_add(1u64);
}
x_107 = t_100;
t_108 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
t_109 = t_108;
t_111 = 0u64;
t_112 = (x_107.len() as u64);
'l_L_113: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_111) >= (t_112)) as u8)) != 0 {
break 'l_L_113;
} else {
}
t_110 = x_107[__nm_ix(t_111)].clone();
{ let __nm_s = t_109.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_114 = __f0;
r_118 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(v_114)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_115 = __f0;
r_118 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_116 = __f0;
v_117 = __f1;
r_118 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_119 = __f0.clone();
r_120 = t_109;
}
_ => {
__nm_trap();
}
}
}
t_109 = r_120;
t_111 = (t_111).wrapping_add(1u64);
}
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
t_121 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
t_122 = t_121;
t_124 = 0u64;
t_125 = (x_107.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_107[__nm_ix(t_124)].clone();
{ let __nm_s = t_122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_127 = __f0;
r_131 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_128 = __f0;
r_131 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C1(v_128)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_129 = __f0;
v_130 = __f1;
r_131 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
}
_ => {
__nm_trap();
}
}
}
r_133 = r_131;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_132 = __f0.clone();
r_133 = t_122;
}
_ => {
__nm_trap();
}
}
}
t_122 = r_133;
t_124 = (t_124).wrapping_add(1u64);
}
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d8ae6517::C0 => {
t_134 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c();
t_135 = t_134;
t_137 = 0u64;
t_138 = (x_107.len() as u64);
'l_L_139: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_137) >= (t_138)) as u8)) != 0 {
break 'l_L_139;
} else {
}
t_136 = x_107[__nm_ix(t_137)].clone();
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_140 = __f0;
r_145 = t_135;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_141 = __f0;
r_145 = t_135;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_142 = __f0;
v_143 = __f1;
t_144 = Tstd_Tuple2_3e60253a { f_0: v_142, f_1: v_143 };
r_145 = { let mut __t = t_135; let __v = t_144; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_135 = r_145;
t_137 = (t_137).wrapping_add(1u64);
}
x_146 = t_135;
t_147 = __nm_bofu((((x_146.len() as u64)) as u128));
t_148 = Big::S(0i64);
t_149 = __nm_beq(t_147, t_148);
if (t_149) != 0 {
t_150 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556();
t_151 = __nm_cat(t_150, &*{v_94.f_0.clone()});
t_152 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558();
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = __nm_cat(t_153, &*{v_94.f_0.clone()});
t_155 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55();
t_156 = __nm_cat(t_154, &*{t_155});
r_169 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_156)) };
} else {
t_157 = v_98.f_1.f_2;
t_158 = k_strata_kernel_query_plan_rangeable_fa804c60(t_157);
t_159 = ((t_158) ^ (1u8));
if (t_159) != 0 {
t_160 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60();
t_161 = __nm_cat(t_160, &*{v_94.f_0.clone()});
t_162 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e();
t_163 = __nm_cat(t_161, &*{t_162});
r_168 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_163)) };
} else {
t_164 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C3(x_146)) };
t_165 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1.clone())) };
t_166 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: t_164, f_2: t_165 };
t_167 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_166)) };
r_168 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_167)) };
}
r_169 = r_168;
}
r_174 = r_169;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_170 = __f0;
t_171 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1.clone())) };
t_172 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: v_170, f_2: t_171 };
t_173 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_172)) };
r_174 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_173)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_174;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_175 = __f0;
t_176 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_175)) };
t_177 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1.clone())) };
t_178 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: t_176, f_2: t_177 };
t_179 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_178)) };
r_180 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_179)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_180;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_181 = __f0;
t_182 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556();
t_183 = __nm_cat(t_182, &*{v_94.f_0.clone()});
t_184 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = __nm_cat(t_185, &*{v_181});
r_187 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_186)) };
}
_ => {
__nm_trap();
}
}
}
x_188 = r_187;
{ let __nm_s = x_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e38d6b4c::C0(__f0) => {
v_189 = __f0;
r_198 = v_189;
}
__nm_Tstrata_types_Result_e38d6b4c::C1(__f0) => {
v_190 = __f0;
t_191 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_27, x_39, v_94);
{ let __nm_s = t_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
v_192 = __f0;
r_197 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(v_192)) };
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
v_193 = __f0;
t_194 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993();
t_195 = __nm_cat(v_190, &*{t_194});
t_196 = __nm_cat(t_195, &*{v_193});
r_197 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_196)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
}
r_200 = r_199;
}
_ => {
__nm_trap();
}
}
}
r_201 = r_200;
}
_ => {
__nm_trap();
}
}
}
r_202 = r_201;
}
_ => {
__nm_trap();
}
}
}
r_203 = r_202;
}
return r_203;
}

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396__nm_init() -> Tstd_Option_e957be88 {
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396() -> Tstd_Option_e957be88 { __nm_konst(3925861547904108946u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396", k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init() -> Arc<Vec<Tstd_Tuple2_3e60253a>> {
return Arc::new(Vec::<Tstd_Tuple2_3e60253a>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c() -> Arc<Vec<Tstd_Tuple2_3e60253a>> { __nm_konst(2871968160684515984u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c", k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::new(String::from("it orders by the record id descending, and an index serves the id ascending")))) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(3923712019375400614u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912", k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556__nm_init() -> Arc<String> {
return Arc::new(String::from("it orders by "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556() -> Arc<String> { __nm_konst(2398541057876474765u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556", k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb() -> Arc<String> { __nm_konst(6270156455959939260u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb", k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55__nm_init() -> Arc<String> {
return Arc::new(String::from(" at its top level, and an index serves the field it orders by"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55() -> Arc<String> { __nm_konst(4298849640192511979u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55", k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e__nm_init() -> Arc<String> {
return Arc::new(String::from(" with <, <=, > or >=, and the index orders only integer and time fields (text longer than 240 bytes has no index key, and references and truth values have no order)"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e() -> Arc<String> { __nm_konst(16790421063110857778u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e", k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae__nm_init() -> Arc<String> {
return Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level, which is what an index serves in record id order"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae() -> Arc<String> { __nm_konst(1156486626179001537u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae", k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba__nm_init() -> Tstd_Option_b0897ed0 {
return Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba() -> Tstd_Option_b0897ed0 { __nm_konst(3084957403046842534u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba", k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60__nm_init() -> Arc<String> {
return Arc::new(String::from("it compares "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60() -> Arc<String> { __nm_konst(12779571293241655159u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60", k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(16974388560579137928u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208", k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __nm_konst(10645297831612055449u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65", k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558__nm_init() -> Arc<String> {
return Arc::new(String::from(", but its filter has no condition on "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558() -> Arc<String> { __nm_konst(7226809442799656562u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558", k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(17834589227432568463u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6", k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::new(String::from("it orders by more than one key, and an index serves an order by one field or by the record id")))) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(8263549564133854112u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435", k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an object type"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48() -> Arc<String> { __nm_konst(10128981730643328382u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48", k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a record without a value of the field takes part in the order, and the index holds no entry for a missing value"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c() -> Arc<String> { __nm_konst(4622868717849915286u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c", k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00__nm_init() -> Tstrata_kernel_query_plan_PlanOrder {
return Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00() -> Tstrata_kernel_query_plan_PlanOrder { __nm_konst(14453841488675462991u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00", k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41__nm_init() -> Tstd_Option_4d2b4fbd {
return Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41() -> Tstd_Option_4d2b4fbd { __nm_konst(4333579400175820523u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41", k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd() -> Arc<String> { __nm_konst(7218821337757620806u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd", k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f__nm_init() -> Tstd_Tuple2_1aab4c24 {
let mut t_0: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstd_Tuple2_1aab4c24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f() -> Tstd_Tuple2_1aab4c24 { __nm_konst(2938942757940798482u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f", k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_Atom>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> { __nm_konst(3845321005868145028u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db", k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993__nm_init() -> Arc<String> {
return Arc::new(String::from("; and "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993() -> Arc<String> { __nm_konst(14159320366379398721u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993", k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a__nm_init() -> Tstd_Option_d8ae6517 {
return Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a() -> Tstd_Option_d8ae6517 { __nm_konst(4974336510574103033u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a", k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31__nm_init() -> Arc<String> {
return Arc::new(String::from("it has no filter and orders by "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31() -> Arc<String> { __nm_konst(11998047929315700031u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31", k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31__nm_init) }

pub fn k_strata_kernel_query_plan_plan_value_4b7df8d4_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_Record) -> Tstrata_types_Value {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: u8 = 0u8;
let mut r_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, a0.f_0);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_0 = __f0;
r_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, a0.f_0);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_3 = k_strata_kernel_query_plan_order_value_711cfc0d_u(a1, v_1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_query_plan_plan_with_stats_642ca0de_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_1853843c, mut a3: u64) -> Tstrata_kernel_query_plan_QueryPlan {
let mut x_0: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut x_4: u64 = 0u64;
let mut t_5: Tstd_Tuple2_3b224119 = Tstd_Tuple2_3b224119::__nm_zero();
let mut t_6: Tstd_Tuple2_3b224119 = Tstd_Tuple2_3b224119::__nm_zero();
let mut t_7: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut x_11: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Tuple2_3b224119 = Tstd_Tuple2_3b224119::__nm_zero();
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

pub fn k_strata_kernel_query_plan_position_9d25ac82_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_Record) -> Tstrata_types_IndexPosition {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a0, a1.clone());
return Tstrata_types_IndexPosition { f_0: t_0, f_1: a1.f_0 };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u(mut a0: Arc<Vec<Tstd_Tuple2_3e60253a>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_Resolved {
let mut t_0: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_1: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_2: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_7: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut v_10: u8 = 0u8;
let mut t_11: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut v_12: i64 = 0i64;
let mut t_13: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_14: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_15: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_16: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_17: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_18: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_19: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_20: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_21: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_22: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_23: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_25: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_26: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_27: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_28: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_29: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_30: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_31: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_32: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_33: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_34: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_35: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_36: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_37: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_41: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_42: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_43: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_44: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_45: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_46: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_47: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_48: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_49: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_50: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_51: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_52: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_53: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_54: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_55: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_56: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_57: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_58: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_59: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut r_60: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut r_61: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut v_64: i64 = 0i64;
let mut t_65: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_66: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_67: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_68: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_69: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_70: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_71: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_72: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_73: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_74: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_75: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_76: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_77: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_78: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_79: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_80: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_81: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_82: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_83: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_84: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_85: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_86: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_87: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_88: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_89: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_93: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_94: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_95: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_96: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_97: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_98: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_99: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_100: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_101: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_102: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_103: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_104: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_105: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_106: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_107: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_108: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_109: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_110: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_111: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut r_112: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut r_113: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_114: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_115: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut v_116: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_117: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut r_118: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut r_119: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_120: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_121: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut x_122: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_123: u8 = 0u8;
let mut r_124: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_125: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_126: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut x_127: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_128: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_129: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_130: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut x_131: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_132: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_133: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_134: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_135: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_136: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_137: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
t_0 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k18924e49();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.query_plan.range_streams");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db8da725::C0 => {
x_6 = k_strata_kernel_query_plan_operand_value_8b39809b_u(t_2.f_1, a1.clone(), a2.clone());
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
t_7 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98();
r_119 = Tstd_Tuple4_c72d3cc9 { f_0: t_7, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_8 = __f0;
{ let __nm_s = v_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_9 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_118 = Tstd_Tuple4_c72d3cc9 { f_0: t_9, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0.clone();
t_11 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_118 = Tstd_Tuple4_c72d3cc9 { f_0: t_11, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_12 = __f0.clone();
{ let __nm_s = t_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
t_13 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_14 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_13, f_1: t_14, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_15 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_16 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_15, f_1: t_16, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_17 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_18 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_19 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_20 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_19);
t_21 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_20)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_17, f_1: t_18, f_2: t_1.f_2, f_3: t_21 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_22 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_23 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_24 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_25 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_24);
t_26 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_25)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_22, f_1: t_23, f_2: t_1.f_2, f_3: t_26 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_27 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_28 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_29 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_30 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_29);
t_31 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_30)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_27, f_1: t_28, f_2: t_31, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_32 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_33 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_34 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_35 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_34);
t_36 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_35)) };
r_37 = Tstd_Tuple4_c72d3cc9 { f_0: t_32, f_1: t_33, f_2: t_36, f_3: t_1.f_3 };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_37;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_38 = __f0.clone();
t_39 = (((v_38) == (0u8)) as u8);
if (t_39) != 0 {
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
t_40 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_40, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_41 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_41, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_42 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_43 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_44 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_43);
t_45 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_44)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_42, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_45 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_46 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_47 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_48 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_47);
t_49 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_48)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_46, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_49 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_50 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_51 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_52 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_51);
t_53 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_52)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_50, f_1: t_1.f_1, f_2: t_53, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_54 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_55 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_56 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_55);
t_57 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_56)) };
r_58 = Tstd_Tuple4_c72d3cc9 { f_0: t_54, f_1: t_1.f_1, f_2: t_57, f_3: t_1.f_3 };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
} else {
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
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d();
r_118 = Tstd_Tuple4_c72d3cc9 { f_0: t_63, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_64 = __f0.clone();
{ let __nm_s = t_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
t_65 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_66 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_65, f_1: t_66, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_67 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_68 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_67, f_1: t_68, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_69 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_70 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_71 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_72 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_71);
t_73 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_72)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_69, f_1: t_70, f_2: t_1.f_2, f_3: t_73 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_74 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_75 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_76 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_77 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_76);
t_78 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_77)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_74, f_1: t_75, f_2: t_1.f_2, f_3: t_78 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_79 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_80 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_81 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_82 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_81);
t_83 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_82)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_79, f_1: t_80, f_2: t_83, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_84 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_85 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_86 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_87 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_86);
t_88 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_87)) };
r_89 = Tstd_Tuple4_c72d3cc9 { f_0: t_84, f_1: t_85, f_2: t_88, f_3: t_1.f_3 };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_89;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_90 = __f0.clone();
t_91 = (((v_90) == (1u8)) as u8);
if (t_91) != 0 {
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
t_92 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_92, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_93 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_93, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_94 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_95 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_96 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_95);
t_97 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_96)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_94, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_97 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_98 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_99 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_100 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_1.f_3, t_99);
t_101 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_100)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_98, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_101 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_102 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_103 = Tstrata_types_IndexBound { f_0: v_8, f_1: 0u8 };
t_104 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_103);
t_105 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_104)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_102, f_1: t_1.f_1, f_2: t_105, f_3: t_1.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_106 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kde4e778d();
t_107 = Tstrata_types_IndexBound { f_0: v_8, f_1: 1u8 };
t_108 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_1.f_2, t_107);
t_109 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_108)) };
r_110 = Tstd_Tuple4_c72d3cc9 { f_0: t_106, f_1: t_1.f_1, f_2: t_109, f_3: t_1.f_3 };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
} else {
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
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_114 = __f0.clone();
t_115 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_118 = Tstd_Tuple4_c72d3cc9 { f_0: t_115, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_116 = __f0.clone();
t_117 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_118 = Tstd_Tuple4_c72d3cc9 { f_0: t_117, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3 };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_118;
}
_ => {
__nm_trap();
}
}
}
r_121 = r_119;
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
v_120 = __f0.clone();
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
{ let __nm_s = x_122.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db8da725::C0 => {
{ let __nm_s = x_122.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_135 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k26d36421();
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_123 = __f0;
{ let __nm_s = x_122.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
if (v_123) != 0 {
r_124 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee();
} else {
r_124 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00();
}
r_126 = Tstrata_types_IndexBound { f_0: r_124, f_1: 1u8 };
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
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
if (v_123) != 0 {
r_128 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b();
} else {
r_128 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b();
}
r_130 = Tstrata_types_IndexBound { f_0: r_128, f_1: 1u8 };
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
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
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
v_136 = __f0;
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
let mut t_0: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_1: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_2: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_3: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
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
let mut t_0: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
t_0 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C0) };
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98() -> Tstd_Option_db8da725 { __nm_konst(4550283096223118945u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4__nm_init() -> Tstd_Option_db8da725 {
let mut t_0: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
t_0 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4() -> Tstd_Option_db8da725 { __nm_konst(3358988078810993962u64, "k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4", k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4__nm_init) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00__nm_init() -> Tstrata_types_Value {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: i64 = 0i64;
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
let mut t_0: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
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
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: i64 = 0i64;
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

pub fn k_strata_kernel_query_plan_rangeable_fa804c60(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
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
return r_6;
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut x_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_5: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_6: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_7: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_8: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_9: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_12: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_14: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut x_15: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_16: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_17: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_18: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_19: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut v_20: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut r_21: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut x_22: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut v_23: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut v_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_25: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_29: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_30: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_31: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_32: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_33: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_35: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_36: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_46: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_47: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_48: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_49: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut t_50: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut t_51: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut t_55: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_56: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_57: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_58: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_59: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_60: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_61: u8 = 0u8;
let mut v_62: u8 = 0u8;
let mut t_63: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_64: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_65: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_66: u8 = 0u8;
let mut v_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut t_70: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_71: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut r_72: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut r_73: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut v_74: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_75: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_76: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_77: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_78: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_80: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_81: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_82: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_83: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_84: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_84 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_types_TenantId_eq_dc38ce95_u(v_0.f_0.clone(), a2.f_0.clone());
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, a2.f_0.clone());
t_3 = ((t_1) & (t_2));
if (t_3) != 0 {
x_4 = v_0.f_5.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
v_8 = __f3;
x_9 = x_4.f_8.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_44a7418e_u(t_10, x_9, v_5.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_36 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_rules_roles_of_b70b3808_u(v_0.clone(), a2.f_1.clone());
x_14 = k_strata_kernel_query_plan_Collector_new_006d22ae_u(x_4.clone(), v_12.f_1.clone(), a2.f_1.clone(), t_13, v_12.f_2.clone());
x_15 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_4, v_12, a3);
t_16 = Tstrata_kernel_rules_Lookup { f_0: v_0, f_1: a0.f_2 };
t_17 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C1(x_14.clone())) };
t_18 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(x_15)) };
t_19 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(t_16, v_5, v_6, v_7, v_8, a2, t_17, t_18);
{ let __nm_s = t_19.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_21 = x_14;
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_20 = __f0;
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = t_19.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_65680078::C0(__f0) => {
v_23 = __f0;
r_32 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
v_24 = __f0;
{ let __nm_s = v_24.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_31 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84();
t_27 = k_strata_types_ErrorKind_eq_2f326402_u(v_24.f_0, t_26);
if (t_27) != 0 {
t_28 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_29 = k_std_set_empty_e303dcfe();
r_30 = k_std_set_insert_cc1161f9_u(t_28, t_29, v_25);
} else {
r_30 = k_std_set_empty_e303dcfe();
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
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
t_34 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_35 = k_std_set_union_14dbc0a2_u(t_34, x_33, x_22.f_1);
r_36 = k_std_set_elements_51b64cf8(t_35);
}
_ => {
__nm_trap();
}
}
}
r_82 = r_36;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
t_39 = Big::S(0i64);
t_40 = __nm_bofu((((v_38.len() as u64)) as u128));
t_41 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_42 = k_std_int_min_dc475d91_u(t_40, t_41);
t_43 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), t_39.clone())) | (__nm_blt(__nm_bsub(t_43.clone(), t_39.clone()), t_42.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.read_missing_with_stats", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_44 = __nm_arr_slice("strata.kernel.query_plan.read_missing_with_stats", v_38, ((__nm_btos(t_39)) as u64), ((__nm_btos(t_42)) as u64));
t_45 = k_std_set_empty_e303dcfe();
t_46 = k_strata_kernel_rules_roles_of_b70b3808_u(v_0.clone(), a2.f_1.clone());
t_47 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54();
t_48 = k_strata_kernel_query_plan_Collector_new_006d22ae_u(x_4, v_37.clone(), a2.f_1.clone(), t_46, t_47);
t_49 = Tstd_Tuple2_cb0ad4a2 { f_0: t_45, f_1: t_48 };
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_44.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.query_plan.read_missing_with_stats");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_44[__nm_ix(t_52)].clone();
t_55 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_56 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_55, v_37.clone(), t_51);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_57 = __f0;
{ let __nm_s = v_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_73 = Tstd_Tuple2_cb0ad4a2 { f_0: t_50.f_0, f_1: t_50.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_58 = __f0;
t_59 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
x_60 = k_strata_kernel_read_visible_in_a16c2a52_u(t_59, a2.f_1.clone(), v_58.clone(), a2.f_3.clone());
t_61 = k_strata_kernel_query_plan_lacks_3150abfd(x_60.clone());
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_62 = __f0;
if (v_62) != 0 {
t_63 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_64 = k_strata_kernel_rules_roles_of_b70b3808_u(v_0.clone(), a2.f_1.clone());
t_65 = k_strata_kernel_read_redact_690b229f_u(t_63, a2.f_1.clone(), t_64, a2.f_3.clone(), v_58.clone());
r_66 = k_strata_kernel_query_plan_lacks_62abb673(t_65);
} else {
r_66 = 0u8;
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_67 = __f0;
r_68 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_69 = ((t_61) | (r_68));
if (t_69) != 0 {
t_70 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
t_71 = k_strata_kernel_query_plan_Collector_note_83fba374_u(t_50.f_1, t_70, v_58);
r_72 = Tstd_Tuple2_cb0ad4a2 { f_0: t_50.f_0, f_1: t_71 };
} else {
r_72 = Tstd_Tuple2_cb0ad4a2 { f_0: t_50.f_0, f_1: t_50.f_1 };
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
r_78 = r_73;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_74 = __f0;
{ let __nm_s = v_74.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_77 = t_50.f_0;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_75 = __f0;
t_76 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_77 = k_std_set_insert_cc1161f9_u(t_76, t_50.f_0, v_75);
}
_ => {
__nm_trap();
}
}
}
r_78 = Tstd_Tuple2_cb0ad4a2 { f_0: r_77, f_1: t_50.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_50 = r_78;
t_52 = (t_52).wrapping_add(1u64);
}
t_79 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_80 = t_50.f_1.f_1;
t_81 = k_std_set_union_14dbc0a2_u(t_79, t_50.f_0, t_80);
r_82 = k_std_set_elements_51b64cf8(t_81);
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
} else {
r_83 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d();
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
return r_84;
}

fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54() -> Tstd_Option_28e54c83 { __nm_konst(2119705810515842483u64, "k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54", k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k0523fc54__nm_init) }

fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84() -> Tstrata_types_ErrorKind { __nm_konst(4104810220933569004u64, "k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84", k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k20da7d84__nm_init) }

fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(4890726856198488233u64, "k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d", k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d__nm_init) }

pub fn k_strata_kernel_query_plan_read_named_7b252a27_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_3: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_4: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_5: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut x_6: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_7: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_8: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
x_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_44a7418e_u(t_1, x_0.f_8.clone(), a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_5 = k_strata_kernel_query_plan_read_named_7b252a27_u_k5364d852();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_0, v_3, a6);
r_5 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = k_strata_kernel_query_plan_read_named_7b252a27_u_ke4f54099();
t_8 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(a0, a1, a2, a3, a4, a5, t_7, x_6);
return t_8.f_0;
}

fn k_strata_kernel_query_plan_read_named_7b252a27_u_k5364d852__nm_init() -> Tstd_Option_4d2b4fbd {
return Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
}

pub fn k_strata_kernel_query_plan_read_named_7b252a27_u_k5364d852() -> Tstd_Option_4d2b4fbd { __nm_konst(9934860589217859980u64, "k_strata_kernel_query_plan_read_named_7b252a27_u_k5364d852", k_strata_kernel_query_plan_read_named_7b252a27_u_k5364d852__nm_init) }

fn k_strata_kernel_query_plan_read_named_7b252a27_u_ke4f54099__nm_init() -> Tstd_Option_ff2f1b3a {
return Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) };
}

pub fn k_strata_kernel_query_plan_read_named_7b252a27_u_ke4f54099() -> Tstd_Option_ff2f1b3a { __nm_konst(28492115846314610u64, "k_strata_kernel_query_plan_read_named_7b252a27_u_ke4f54099", k_strata_kernel_query_plan_read_named_7b252a27_u_ke4f54099__nm_init) }

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd) -> Tstd_Tuple2_ffa61582 {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_2: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_7: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_8: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut r_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_23: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_24: u32 = 0u32;
let mut x_25: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_26: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_27: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_28: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_29: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut x_30: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_31: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_32: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_34: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_35: u32 = 0u32;
let mut t_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_37: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_38: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_41: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_42: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_43: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_44: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_45: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_46: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_47: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_48: Big = Big::default();
let mut v_49: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_51: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_52: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_53: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_54: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut t_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_56: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_57: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_58: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_59: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_60: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_61: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_62: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_63: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_64: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_65: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_66: Big = Big::default();
let mut v_67: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_69: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_70: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_71: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_72: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut t_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_74: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_75: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_76: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_77: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_78: u32 = 0u32;
let mut t_79: Big = Big::default();
let mut v_80: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_81: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_82: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_83: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_84: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_85: Big = Big::default();
let mut v_86: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_88: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_89: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_90: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_91: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut t_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_93: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_94: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_95: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_96: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_97: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_98: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_99: Arc<String> = Arc::new(String::new());
let mut t_100: Big = Big::default();
let mut v_101: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_102: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_104: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_105: u32 = 0u32;
let mut t_106: Big = Big::default();
let mut v_107: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_109: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_110: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_111: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_112: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut x_113: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_114: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_115: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_116: Tstd_Option_bef930c9 = Tstd_Option_bef930c9::__nm_zero();
let mut t_117: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut t_118: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_119: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_121: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_122: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut r_123: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut v_124: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut x_125: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_126: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_127: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_128: Tstd_Option_bef930c9 = Tstd_Option_bef930c9::__nm_zero();
let mut t_129: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut t_130: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_131: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_132: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_133: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_134: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut r_135: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut r_136: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut v_137: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_138: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_139: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut v_140: Arc<String> = Arc::new(String::new());
let mut t_141: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_148: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_149: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut r_150: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
x_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_44a7418e_u(t_1, x_0.f_8.clone(), a1.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_3 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kb235f317();
t_4 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k11254a5e();
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_5);
t_7 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_6)) };
r_150 = Tstd_Tuple2_ffa61582 { f_0: t_7, f_1: a6 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_8 = __f0;
t_9 = k_std_map_keys_28cb092c(a2.clone());
t_10 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.query_plan.read_named_with");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_std_set_has_d3ea80de_u(t_16, v_8.f_3.clone(), t_12.clone());
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
r_19 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e();
}
r_21 = r_19;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
r_21 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_21;
t_13 = (t_13).wrapping_add(1u64);
}
x_22 = t_11;
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
x_23 = k_strata_kernel_query_plan_page_size_57a74bdd_u(v_8.clone(), a3);
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_24 = __f0;
x_25 = a5.f_1.clone();
x_26 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), x_25.clone());
x_27 = Tstrata_kernel_query_plan_Reader { f_0: a0.clone(), f_1: a5, f_2: x_26, f_3: a2.clone(), f_4: a6 };
{ let __nm_s = v_8.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
r_29 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_0.clone(), v_8.clone());
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_28 = __f0;
r_29 = v_28;
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
t_31 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k22e1f364();
r_42 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_27, v_8, t_31, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_32 = __f0;
{ let __nm_s = v_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_33 = __f0;
t_34 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_33)) };
r_41 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_27, v_8, t_34, v_24);
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_37 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_36)) };
r_41 = Tstd_Tuple2_00b809ce { f_0: t_37, f_1: x_27 };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_38 = __f0;
t_39 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_40 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_39)) };
r_41 = Tstd_Tuple2_00b809ce { f_0: t_40, f_1: x_27 };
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
r_112 = r_42;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_43 = __f0;
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_44 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_25)) };
t_45 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_43.clone(), a2, t_44);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
t_46 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_59 = Tstd_Tuple2_00b809ce { f_0: t_46, f_1: x_27 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
t_47 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_59 = Tstd_Tuple2_00b809ce { f_0: t_47, f_1: x_27 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
t_48 = Big::S(0i64);
r_52 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_48, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_51 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_50)) };
r_52 = Tstd_Tuple2_00b809ce { f_0: t_51, f_1: x_27 };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_52;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_43.f_2.clone(), a4);
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
t_55 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_56 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_55)) };
r_58 = Tstd_Tuple2_00b809ce { f_0: t_56, f_1: x_27 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_57 = __f0;
r_58 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_27, v_8, a1, v_43, v_53, v_57, v_24);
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
r_98 = r_59;
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_60 = __f0.clone();
{ let __nm_s = v_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_61 = __f0;
t_62 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_25)) };
t_63 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_43.clone(), a2, t_62);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
t_64 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_77 = Tstd_Tuple2_00b809ce { f_0: t_64, f_1: x_27 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
t_65 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_77 = Tstd_Tuple2_00b809ce { f_0: t_65, f_1: x_27 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
t_66 = Big::S(0i64);
r_70 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_66, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_67 = __f0;
t_68 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_69 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_68)) };
r_70 = Tstd_Tuple2_00b809ce { f_0: t_69, f_1: x_27 };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_70;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_43.f_2.clone(), a4);
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
t_73 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_74 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_73)) };
r_76 = Tstd_Tuple2_00b809ce { f_0: t_74, f_1: x_27 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_75 = __f0;
r_76 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_27, v_8, a1, v_43, v_71, v_75, v_24);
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
r_97 = r_77;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_78 = __f0;
t_79 = __nm_bofu(((v_78) as u128));
r_97 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_79, v_24);
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_80 = __f0;
t_81 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_25)) };
t_82 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_43.clone(), a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
t_83 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_96 = Tstd_Tuple2_00b809ce { f_0: t_83, f_1: x_27 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
t_84 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_96 = Tstd_Tuple2_00b809ce { f_0: t_84, f_1: x_27 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
t_85 = Big::S(0i64);
r_89 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_85, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_86 = __f0;
t_87 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_88 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_87)) };
r_89 = Tstd_Tuple2_00b809ce { f_0: t_88, f_1: x_27 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_89;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_90 = __f0;
t_91 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_43.f_2.clone(), a4);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
t_92 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_93 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_92)) };
r_95 = Tstd_Tuple2_00b809ce { f_0: t_93, f_1: x_27 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_94 = __f0;
r_95 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_27, v_8, a1, v_43, v_90, v_94, v_24);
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
r_97 = r_96;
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
r_112 = r_98;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_99 = __f0;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
t_100 = Big::S(0i64);
r_111 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_100, v_24);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_101 = __f0;
{ let __nm_s = v_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_102 = __f0;
t_103 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_104 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_103)) };
r_110 = Tstd_Tuple2_00b809ce { f_0: t_104, f_1: x_27 };
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_105 = __f0;
t_106 = __nm_bofu(((v_105) as u128));
r_110 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_27, v_8, a1, t_106, v_24);
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_107 = __f0;
t_108 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_109 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_108)) };
r_110 = Tstd_Tuple2_00b809ce { f_0: t_109, f_1: x_27 };
}
_ => {
__nm_trap();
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
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
{ let __nm_s = x_113.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b82adcc2::C0(__f0) => {
v_114 = __f0;
t_115 = a0.f_0.f_2;
t_116 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k3c193acf();
t_117 = Tstrata_types_ReadResult { f_0: v_114.f_0, f_1: t_115, f_2: x_0.f_0, f_3: v_114.f_1, f_4: t_116 };
t_118 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_117)) };
t_119 = x_113.f_1.f_4;
r_123 = Tstd_Tuple2_ffa61582 { f_0: t_118, f_1: t_119 };
}
__nm_Tstrata_types_Result_b82adcc2::C1(__f0) => {
v_120 = __f0;
t_121 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_120)) };
t_122 = x_113.f_1.f_4;
r_123 = Tstd_Tuple2_ffa61582 { f_0: t_121, f_1: t_122 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_123;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_124 = __f0.clone();
x_125 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(x_27, v_8, v_124, a4, v_24);
{ let __nm_s = x_125.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a9ac21::C0(__f0) => {
v_126 = __f0;
t_127 = a0.f_0.f_2;
t_128 = Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C1(v_126.f_1)) };
t_129 = Tstrata_types_ReadResult { f_0: v_126.f_0, f_1: t_127, f_2: x_0.f_0, f_3: v_126.f_2, f_4: t_128 };
t_130 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_129)) };
t_131 = x_125.f_1.f_4;
r_135 = Tstd_Tuple2_ffa61582 { f_0: t_130, f_1: t_131 };
}
__nm_Tstrata_types_Result_05a9ac21::C1(__f0) => {
v_132 = __f0;
t_133 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_132)) };
t_134 = x_125.f_1.f_4;
r_135 = Tstd_Tuple2_ffa61582 { f_0: t_133, f_1: t_134 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_136;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_137 = __f0;
t_138 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_137)) };
r_139 = Tstd_Tuple2_ffa61582 { f_0: t_138, f_1: a6 };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_139;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_140 = __f0;
t_141 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_ka762714e();
t_142 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k526e4950();
t_143 = __nm_cat(t_142, &*{a1.f_0});
t_144 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k2c70236a();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = __nm_cat(t_145, &*{v_140});
t_147 = k_strata_kernel_intent_DomainError_new_996df661_u(t_141, t_146);
t_148 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_147)) };
r_149 = Tstd_Tuple2_ffa61582 { f_0: t_148, f_1: a6 };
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
return r_150;
}

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e() -> Tstd_Option_ac72a09a { __nm_konst(9303300348086831253u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k0a4b380e__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k11254a5e__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k11254a5e() -> Arc<String> { __nm_konst(14516404085707898154u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k11254a5e", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k11254a5e__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k22e1f364__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k22e1f364() -> Tstd_Option_9c2dd50d { __nm_konst(9410073528196372041u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k22e1f364", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k22e1f364__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k2c70236a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no parameter "));
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k2c70236a() -> Arc<String> { __nm_konst(13334087474150485222u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k2c70236a", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k2c70236a__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k3c193acf__nm_init() -> Tstd_Option_bef930c9 {
return Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C0) };
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k3c193acf() -> Tstd_Option_bef930c9 { __nm_konst(12113989593149211892u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k3c193acf", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k3c193acf__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k526e4950__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k526e4950() -> Arc<String> { __nm_konst(7372589901544482284u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k526e4950", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_k526e4950__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_ka762714e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_ka762714e() -> Tstrata_types_ErrorKind { __nm_konst(2621851945189495987u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_ka762714e", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_ka762714e__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kb235f317__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kb235f317() -> Tstrata_types_ErrorKind { __nm_konst(8508843493611981219u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kb235f317", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kb235f317__nm_init) }

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe__nm_init() -> Tstrata_types_Result_b82adcc2 {
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_2: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_2 = Tstd_Tuple2_40a9dfb6 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_2)) };
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe() -> Tstrata_types_Result_b82adcc2 { __nm_konst(9034327608802113926u64, "k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe", k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe__nm_init) }

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_Resolved {
let mut v_0: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut x_1: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_8: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_9: i64 = 0i64;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_13: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_14: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: u8 = 0u8;
let mut t_17: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_19: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_20: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_21: i64 = 0i64;
let mut t_22: u8 = 0u8;
let mut t_23: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_24: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_25: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_26: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_27: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_30: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_31: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_32: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_33: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_34: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_35: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_40: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_41: u8 = 0u8;
let mut v_42: i64 = 0i64;
let mut v_43: Arc<String> = Arc::new(String::new());
let mut v_44: i64 = 0i64;
let mut v_45: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_47: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_48: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_49: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_50: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_0 = __f0;
x_1 = k_strata_kernel_query_plan_operand_value_8b39809b_u(v_0, a1, a2);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_35 = k_strata_kernel_query_plan_resolve_1acd0202_u_kd92c7098();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_34 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_query_plan_keyable_0352fa7a(v_2.clone());
if (t_4) != 0 {
t_5 = k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510();
t_6 = k_strata_kernel_query_plan_exactly_bd4f468e(v_2);
t_7 = { let mut __t = t_5; let __v = t_6; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_8 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_7)) };
} else {
r_8 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
}
r_34 = r_8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_query_plan_keyable_0352fa7a(v_2.clone());
if (t_10) != 0 {
t_11 = k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510();
t_12 = k_strata_kernel_query_plan_exactly_bd4f468e(v_2);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_14 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_13)) };
} else {
r_14 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
}
r_34 = r_14;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_query_plan_keyable_0352fa7a(v_2.clone());
if (t_16) != 0 {
t_17 = k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510();
t_18 = k_strata_kernel_query_plan_exactly_bd4f468e(v_2);
t_19 = { let mut __t = t_17; let __v = t_18; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_20 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_19)) };
} else {
r_20 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
}
r_34 = r_20;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_query_plan_keyable_0352fa7a(v_2.clone());
if (t_22) != 0 {
t_23 = k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510();
t_24 = k_strata_kernel_query_plan_exactly_bd4f468e(v_2);
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_26 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_25)) };
} else {
r_26 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
}
r_34 = r_26;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_27 = __f0.clone();
t_28 = k_strata_kernel_query_plan_keyable_0352fa7a(v_2.clone());
if (t_28) != 0 {
t_29 = k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510();
t_30 = k_strata_kernel_query_plan_exactly_bd4f468e(v_2);
t_31 = { let mut __t = t_29; let __v = t_30; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_32 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_31)) };
} else {
r_32 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
}
r_34 = r_32;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_33 = __f0.clone();
r_34 = k_strata_kernel_query_plan_resolve_1acd0202_u_k99903013();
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
r_50 = r_35;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_36 = __f0;
r_50 = k_strata_kernel_query_plan_list_streams_b3851882(v_36);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_std_map_get_ede6dc89_u(t_38, a1, v_37);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_48 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_40 = __f0;
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_47 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_41 = __f0;
r_47 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_42 = __f0;
r_47 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_43 = __f0;
r_47 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_44 = __f0;
r_47 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_45 = __f0;
r_47 = k_strata_kernel_query_plan_resolve_1acd0202_u_k55477fb6();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_46 = __f0;
r_47 = k_strata_kernel_query_plan_list_streams_b3851882(v_46);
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
r_50 = r_48;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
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

pub fn k_strata_kernel_query_plan_scalar_669f4979(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> {
let mut x_0: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_19: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_29: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut v_30: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_31: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_32: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_33: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_34: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_35: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut x_36: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8> = (Arc::new(|_p0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>);
let mut t_40: u8 = 0u8;
let mut r_41: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_42: Arc<String> = Arc::new(String::new());
let mut r_43: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_44: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_45: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_46: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_47: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_48: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut x_49: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8> = (Arc::new(|_p0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>);
let mut t_53: u8 = 0u8;
let mut r_54: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_55: Arc<String> = Arc::new(String::new());
let mut r_56: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_57: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_58: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_59: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_60: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_61: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_62: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_63: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_64: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut r_65: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959();
x_2 = { let mut __t = t_1; let __v = x_0; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
t_3 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_16 = 1u8;
} else {
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_7 = Big::S(1i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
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
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_62 = x_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_72d7be2b_u(t_18, a0.f_1, a1.f_1.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_61 = x_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95();
t_22 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_17, t_21);
t_23 = x_2;
t_25 = 0u64;
t_26 = (t_22.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.query_plan.sound_plans");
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
v_29 = __f0;
{ let __nm_s = v_29.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_30 = __f0;
t_31 = k_strata_kernel_query_plan_indexable_e8945287_u(v_20.clone(), v_29.f_0);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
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
v_42 = __f0;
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
v_44 = __f0;
t_45 = k_strata_kernel_query_plan_indexable_e8945287_u(v_20.clone(), v_29.f_0);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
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
v_55 = __f0;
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
v_57 = __f0;
v_58 = __f1;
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
v_64 = __f0.clone();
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
let mut v_0: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut v_3: u8 = 0u8;
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: u8 = 0u8;
let mut r_6: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut v_7: u32 = 0u32;
let mut v_8: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_14: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut r_15: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut r_16: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
r_16 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6();
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_1 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_2 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C1(v_1)) };
r_6 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_2)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_3 = __f0;
r_6 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf();
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_6 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf();
}
_ => {
__nm_trap();
}
}
}
r_15 = r_6;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_7 = __f0;
r_15 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf();
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_8 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_14 = k_strata_kernel_query_plan_start_of_a78a3ee4_u_k1d12e7cf();
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_9 = __f0;
t_10 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C2(v_8)) };
r_14 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_10)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
t_13 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C2(v_8)) };
r_14 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_13)) };
}
_ => {
__nm_trap();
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
let mut t_0: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
t_0 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C0) };
return Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6() -> Tstd_Option_9f82d4c6 { __nm_konst(11843450306278493525u64, "k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6", k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6__nm_init) }

pub fn k_strata_kernel_query_plan_stream_start_bd5cca96_u(mut a0: Tstrata_kernel_query_plan_Start, mut a1: Tstrata_types_IndexBound) -> Tstd_Option_7793767e {
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut v_2: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_3: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Start::C0 => {
r_3 = k_strata_kernel_query_plan_stream_start_bd5cca96_u_k7a7179eb();
}
__nm_Tstrata_kernel_query_plan_Start::C1(__f0) => {
v_0 = __f0;
t_1 = Tstrata_types_IndexPosition { f_0: a1.f_0, f_1: v_0 };
r_3 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_1)) };
}
__nm_Tstrata_kernel_query_plan_Start::C2(__f0) => {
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
let mut v_0: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut x_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_4: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
r_4 = a1;
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
v_0 = __f0;
x_1 = k_strata_types_Value_cmp_bb1e0072_u(a1.f_0.clone(), v_0.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = v_0;
}
__nm_Tstd_Ordering::C1 => {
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
let mut v_0: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut x_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_4: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
r_4 = a1;
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
v_0 = __f0;
x_1 = k_strata_types_Value_cmp_bb1e0072_u(a1.f_0.clone(), v_0.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_3 = a1;
}
__nm_Tstd_Ordering::C1 => {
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

pub fn k_strata_kernel_query_plan_within_a5d8d58c_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_IndexBound, mut a2: Tstrata_types_IndexBound) -> u8 {
let mut t_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_1: u8 = 0u8;
let mut x_2: u8 = 0u8;
let mut t_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_4: u8 = 0u8;
let mut x_5: u8 = 0u8;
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

pub fn k_strata_kernel_query_plan_wrong_cursor_001d6ac0(mut a0: u8) -> Tstrata_types_DomainError {
return k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107();
}

fn k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107__nm_init() -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
return Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("the cursor is not one this query issued")), f_2: t_1, f_3: t_2 };
}

pub fn k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107() -> Tstrata_types_DomainError { __nm_konst(6805373044326062382u64, "k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107", k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107__nm_init) }

pub fn k_strata_kernel_read_read_with_stats_08389071_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: u8 = 0u8;
let mut x_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut v_11: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_12: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_13: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_14: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Big = Big::default();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Big = Big::default();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_30: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_33: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut v_38: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_40: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_41: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_42: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_43: u8 = 0u8;
let mut t_44: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_45: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_48: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_54: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_55: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut v_60: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_61: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_62: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_63: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_68: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_70: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_71: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_72: Tstd_Option_bef930c9 = Tstd_Option_bef930c9::__nm_zero();
let mut t_73: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut v_74: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_75: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_77: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_78: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_82: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_83: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_84: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_85: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_88: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_89: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_90: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = k_strata_kernel_read_read_with_stats_08389071_u_kde13cf04();
t_3 = k_strata_kernel_read_read_with_stats_08389071_u_k95f069d4();
t_4 = k_strata_kernel_intent_DomainError_new_996df661_u(t_2, t_3);
r_90 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_4)) };
} else {
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
t_5 = k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb();
t_6 = k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_6);
r_89 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_8 = __f0;
t_9 = k_strata_types_TenantId_eq_dc38ce95_u(v_8.f_0.clone(), a2.f_0.clone());
if (t_9) != 0 {
x_10 = Tstrata_kernel_rules_Lookup { f_0: v_8.clone(), f_1: a0.f_2 };
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
r_84 = k_strata_kernel_query_plan_read_named_7b252a27_u(x_10, v_11, v_12, v_13, v_14, a2, a3);
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
t_17 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_18 = __nm_bofu((((v_16.len() as u64)) as u128));
t_19 = __nm_blt(t_17, t_18);
if (t_19) != 0 {
t_20 = k_strata_kernel_read_read_with_stats_08389071_u_k5b6d90f1();
t_21 = __nm_bofu(((({v_16}.len() as u64)) as u128));
t_22 = __nm_bdec(t_21);
t_23 = k_strata_kernel_read_read_with_stats_08389071_u_k0d3dd1fb();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_intent_DomainError_new_996df661_u(t_20, t_27);
r_83 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_28)) };
} else {
t_29 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_30 = v_8.f_5.f_1.clone();
t_31 = k_std_map_has_603daa88_u(t_29, t_30, v_15.clone());
if (t_31) != 0 {
t_32 = k_strata_kernel_read_read_with_stats_08389071_u_k99425f82();
t_33 = t_32;
t_35 = 0u64;
t_36 = (v_16.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.read.read_with_stats");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = v_16[__nm_ix(t_35)].clone();
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_38 = __f0;
t_39 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_10.clone(), v_15.clone(), t_34);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_40 = __f0;
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_48 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_38)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_read_visible_in_a16c2a52_u(x_10.clone(), a2.f_1.clone(), v_41.clone(), a2.f_3.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_43 = __f0;
if (v_43) != 0 {
t_44 = { let mut __t = v_38; let __v = v_41; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_45 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_44)) };
} else {
r_45 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_38)) };
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_46 = __f0;
r_47 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_46)) };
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
r_50 = r_48;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_49 = __f0;
r_50 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_49)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_51 = __f0;
r_52 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
t_33 = r_52;
t_35 = (t_35).wrapping_add(1u64);
}
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_read_read_with_stats_08389071_u_k99425f82();
t_55 = t_54;
t_57 = 0u64;
t_58 = (v_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.read.read_with_stats");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = v_53[__nm_ix(t_57)].clone();
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_60 = __f0;
t_61 = k_strata_kernel_rules_roles_of_b70b3808_u(v_8.clone(), a2.f_1.clone());
t_62 = k_strata_kernel_read_redact_690b229f_u(x_10.clone(), a2.f_1.clone(), t_61, a2.f_3.clone(), t_56);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_63 = __f0;
t_64 = { let mut __t = v_60; let __v = v_63; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_66 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_64)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_65 = __f0;
r_66 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_67 = __f0;
r_68 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
t_55 = r_68;
t_57 = (t_57).wrapping_add(1u64);
}
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_69 = __f0;
t_70 = v_8.f_5.f_0;
t_71 = k_strata_kernel_read_read_with_stats_08389071_u_k91cbff99();
t_72 = k_strata_kernel_read_read_with_stats_08389071_u_kb43971c7();
t_73 = Tstrata_types_ReadResult { f_0: v_69, f_1: v_8.f_2, f_2: t_70, f_3: t_71, f_4: t_72 };
r_75 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_73)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_74 = __f0;
r_75 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_74)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_75;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_76 = __f0;
r_77 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_76)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_77;
} else {
t_78 = k_strata_kernel_read_read_with_stats_08389071_u_k3ad5d812();
t_79 = k_strata_kernel_read_read_with_stats_08389071_u_k555db9d9();
t_80 = __nm_cat(t_79, &*{v_15.f_0});
t_81 = k_strata_kernel_intent_DomainError_new_996df661_u(t_78, t_80);
r_82 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_81)) };
}
r_83 = r_82;
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
r_88 = r_84;
} else {
t_85 = k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb();
t_86 = k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b();
t_87 = k_strata_kernel_intent_DomainError_new_996df661_u(t_85, t_86);
r_88 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_87)) };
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
return r_90;
}

fn k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb() -> Tstrata_types_ErrorKind { __nm_konst(6588780844074308341u64, "k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb", k_strata_kernel_read_read_with_stats_08389071_u_k0bb53ecb__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_k0d3dd1fb__nm_init() -> Arc<String> {
return Arc::new(String::from(" ids in one read is more than the maximum of "));
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k0d3dd1fb() -> Arc<String> { __nm_konst(2707655103921872225u64, "k_strata_kernel_read_read_with_stats_08389071_u_k0d3dd1fb", k_strata_kernel_read_read_with_stats_08389071_u_k0d3dd1fb__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_k3ad5d812__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k3ad5d812() -> Tstrata_types_ErrorKind { __nm_konst(8501970165148770139u64, "k_strata_kernel_read_read_with_stats_08389071_u_k3ad5d812", k_strata_kernel_read_read_with_stats_08389071_u_k3ad5d812__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_k555db9d9__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k555db9d9() -> Arc<String> { __nm_konst(15515903994064968988u64, "k_strata_kernel_read_read_with_stats_08389071_u_k555db9d9", k_strata_kernel_read_read_with_stats_08389071_u_k555db9d9__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_k5b6d90f1__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k5b6d90f1() -> Tstrata_types_ErrorKind { __nm_konst(9326866815881062733u64, "k_strata_kernel_read_read_with_stats_08389071_u_k5b6d90f1", k_strata_kernel_read_read_with_stats_08389071_u_k5b6d90f1__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_k91cbff99__nm_init() -> Tstd_Option_05b8896e {
return Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k91cbff99() -> Tstd_Option_05b8896e { __nm_konst(4511107045892235724u64, "k_strata_kernel_read_read_with_stats_08389071_u_k91cbff99", k_strata_kernel_read_read_with_stats_08389071_u_k91cbff99__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_k95f069d4__nm_init() -> Arc<String> {
return Arc::new(String::from("snapshot is of another tenant"));
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k95f069d4() -> Arc<String> { __nm_konst(6547910353499737425u64, "k_strata_kernel_read_read_with_stats_08389071_u_k95f069d4", k_strata_kernel_read_read_with_stats_08389071_u_k95f069d4__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_k99425f82__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k99425f82() -> Tstrata_types_Result_ead41353 { __nm_konst(18220103450445558809u64, "k_strata_kernel_read_read_with_stats_08389071_u_k99425f82", k_strata_kernel_read_read_with_stats_08389071_u_k99425f82__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_kb43971c7__nm_init() -> Tstd_Option_bef930c9 {
return Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C0) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_kb43971c7() -> Tstd_Option_bef930c9 { __nm_konst(12753658226162097967u64, "k_strata_kernel_read_read_with_stats_08389071_u_kb43971c7", k_strata_kernel_read_read_with_stats_08389071_u_kb43971c7__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b() -> Arc<String> { __nm_konst(14834224424006633955u64, "k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b", k_strata_kernel_read_read_with_stats_08389071_u_kc1d2c87b__nm_init) }

fn k_strata_kernel_read_read_with_stats_08389071_u_kde13cf04__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_kde13cf04() -> Tstrata_types_ErrorKind { __nm_konst(11139582336727401837u64, "k_strata_kernel_read_read_with_stats_08389071_u_kde13cf04", k_strata_kernel_read_read_with_stats_08389071_u_kde13cf04__nm_init) }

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

pub fn k_strata_kernel_read_visible_in_a16c2a52_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_2: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_3: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_4: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_5: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_6: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_9: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = a0.f_0.f_5.clone();
t_1 = k_strata_kernel_read_visible_in_a16c2a52_u_k0786e64a();
t_2 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.f_1.clone())) };
t_3 = k_strata_kernel_rules_Subject_stored_2b30de6e(a2);
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0.clone())) };
t_5 = k_strata_kernel_rules_authorize_needing_68404312_u(a0.f_0, t_0, a1, a3, t_1, t_2, t_3, t_4);
{ let __nm_s = t_5.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_9 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_5.f_0)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_6 = __f0;
if (t_5.f_0.clone()) != 0 {
r_8 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_5.f_0)) };
} else {
t_7 = k_strata_kernel_rules_insufficient_f1fa08ec(v_6);
r_8 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_7)) };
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

fn k_strata_kernel_read_visible_in_a16c2a52_u_k0786e64a__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_read_visible_in_a16c2a52_u_k0786e64a() -> Tstrata_types_Action { __nm_konst(11829805150214466095u64, "k_strata_kernel_read_visible_in_a16c2a52_u_k0786e64a", k_strata_kernel_read_visible_in_a16c2a52_u_k0786e64a__nm_init) }

