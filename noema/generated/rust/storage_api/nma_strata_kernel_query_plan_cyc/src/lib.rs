#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_char_cyc_1::*;
use nma_std_char_cyc_2::*;
use nma_std_char_cyc_3::*;
use nma_std_char_cyc_4::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_f64::*;
use nma_std_int::*;
use nma_std_json::*;
use nma_std_set::*;
use nma_std_utf8::*;
use nma_strata_kernel_automation::*;
use nma_strata_kernel_debug::*;
use nma_strata_kernel_expr_cyc::*;
use nma_strata_kernel_intent::*;
use nma_strata_kernel_json::*;
use nma_strata_kernel_json_str::*;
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_00b809ce { f_0: Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(Tstd_Tuple2_40a9dfb6 { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_059acdc9 {
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_query_plan_Atom,
}

impl Tstd_Tuple2_059acdc9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_059acdc9 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0c6e025a {
pub f_0: Tstrata_types_Result_9e232d0a,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_0c6e025a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0c6e025a { f_0: Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(Tstd_Tuple3_1269ca4c { f_0: Tstd_Set_bfa29576 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_16e3b55b {
pub f_0: Tstrata_types_Result_ead41353,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_16e3b55b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_16e3b55b { f_0: Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_17d1bb08 {
pub f_0: Tstrata_types_Result_05a9ac21,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_17d1bb08 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_17d1bb08 { f_0: Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(Tstd_Tuple3_e033cffc { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_59943b88 { f_0: Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_c9bbe0e9 {
pub f_0: Tstrata_types_FieldId,
pub f_1: Tstrata_kernel_query_plan_FieldStats,
}

impl Tstd_Tuple2_c9bbe0e9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_c9bbe0e9 { f_0: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_query_plan_FieldStats { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Arc::new(Vec::new()) } } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_ce3ae208 { f_0: Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_db21e8b9 {
pub f_0: Tstrata_types_Result_b4953279,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_db21e8b9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_db21e8b9 { f_0: Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e26fc650 {
pub f_0: Tstrata_types_Result_819c7092,
pub f_1: Tstrata_kernel_query_plan_Reader,
}

impl Tstd_Tuple2_e26fc650 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e26fc650 { f_0: Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(Tstd_Tuple2_5333032e { f_0: Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) }, f_1: Tstd_Tuple6_f3d756e4 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: 0u32, f_3: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_4: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_5: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) } } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_f9962bfe { f_0: Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Operand {
C0(Tstrata_types_Value),
C1(Arc<str>),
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
C2(Arc<str>, u8),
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
C2(Arc<str>),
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
C2(Arc<str>),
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
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Reader { f_0: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) } } }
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
C1(Arc<str>),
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
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e4ffcd7d { pub v: Arc<__nm_Tstrata_types_Result_e4ffcd7d> }

impl Tstrata_types_Result_e4ffcd7d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } })) } }
}

pub fn k_std_Tuple2_eq_4a1ef9e1(mut a0: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>| -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>> { k_std_Tuple2_eq_4a1ef9e1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_0(mut cp_16: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_3e60253a| -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> { k_std_Tuple2_eq_4a1ef9e1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_1(mut cp_14: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut cp_15: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>, mut a0: Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> {
return { let __c0 = a0; let __c1 = cp_14; let __c2 = cp_15; (Arc::new(move |_a0: Tstd_Tuple2_3e60253a| -> u8 { k_std_Tuple2_eq_4a1ef9e1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_2(mut cp_3: Tstd_Tuple2_3e60253a, mut cp_4: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut cp_9: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>, mut a0: Tstd_Tuple2_3e60253a) -> u8 {
let mut t_5: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_CmpOp) -> u8> = (Arc::new(|_p0: Tstrata_types_CmpOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>);
let mut t_7: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_10: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> = (Arc::new(|_p0: Tstrata_kernel_query_plan_Operand| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>);
let mut t_12: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_13: u8 = 0u8;
t_5 = cp_3.f_0.clone();
t_6 = (&*(cp_4))(t_5);
t_7 = a0.f_0.clone();
t_8 = (&*(t_6))(t_7);
if (t_8) != 0 {
t_10 = cp_3.f_1.clone();
t_11 = (&*(cp_9))(t_10);
t_12 = a0.f_1.clone();
r_13 = (&*(t_11))(t_12);
} else {
r_13 = 0u8;
}
return r_13;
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
t_0 = Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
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
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_3e60253a| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>);
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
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
t_10 = t_5.f_0.clone();
if (t_10) != 0 {
t_11 = (&*(a0.clone()))(t_6);
t_12 = t_5.f_1.clone();
t_13 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.eq.array", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_14 = a2[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = (&*(t_11))(t_14);
} else {
r_15 = 0u8;
}
t_16 = t_5.f_1.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
t_5 = Tstd_Tuple2_1cc43dc5 { f_0: r_15, f_1: t_18 };
t_7 = (t_7).wrapping_add(1u64);
}
r_19 = t_5.f_0.clone();
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_std_fst_f0eba4ae(mut a0: Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId {
return a0.f_0.clone();
}

fn k_std_map_empty_c746780d__nm_init() -> Tstd_Map_1853843c {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
return Tstd_Map_1853843c { f_0: t_0 };
}

pub fn k_std_map_empty_c746780d() -> Tstd_Map_1853843c {
thread_local! { static __NM_C: Tstd_Map_1853843c = k_std_map_empty_c746780d__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_192c32de(mut a0: Tstd_Map_1853843c) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_beae0477_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId) -> Tstd_Option_c7491922 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_c9bbe0e9 = Tstd_Tuple2_c9bbe0e9::__nm_zero();
let mut t_6: Tstrata_kernel_query_plan_FieldStats = Tstrata_kernel_query_plan_FieldStats::__nm_zero();
let mut r_7: Tstd_Option_c7491922 = Tstd_Option_c7491922::__nm_zero();
x_0 = k_std_map_search_39e94165_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_192c32de(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_c7491922 { v: Arc::new(__nm_Tstd_Option_c7491922::C1(t_6)) };
} else {
r_7 = Tstd_Option_c7491922 { v: Arc::new(__nm_Tstd_Option_c7491922::C0) };
}
return r_7;
}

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
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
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
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Tstrata_kernel_query_plan_FieldStats = Tstrata_kernel_query_plan_FieldStats::__nm_zero();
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
t_6 = t_2.f_0.clone();
t_7 = t_2.f_1.clone();
t_1 = k_std_map_insert_d3059cad_u(a0.clone(), t_1, t_6, t_7);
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
let mut t_4: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_7: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_19: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_20: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_26: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_27: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_28: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_34: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_37: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_42: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_43: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_46: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_50: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_53: u8 = 0u8;
let mut t_54: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_55: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_58: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_59: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_65: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_67: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_68: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_69: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_70: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_71: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_73: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_74: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_75: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_76: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut t_80: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_82: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_83: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_84: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_85: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_2 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_std_set_empty_f00da84b();
r_2 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_0, t_1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = a0.f_6.clone();
t_5 = k_std_map_values_8f64977d(t_4);
t_6 = x_3;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = t_7.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_12 = __f0.clone();
r_14 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_12, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_14 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_13 = __f0.clone();
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_16 = t_7.f_1.clone();
t_17 = k_std_set_has_4580e789_u(t_15, a3.clone(), t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_19 = t_7.f_3.clone();
t_20 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_21 = k_std_set_has_996aac9e_u(t_18, t_19, t_20);
t_22 = ((t_17) & (t_21));
t_23 = ((r_14) & (t_22));
if (t_23) != 0 {
t_24 = t_7.f_4.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_26 = t_6;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_25 = __f0.clone();
r_26 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_25, t_6);
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
} else {
r_27 = t_6;
}
t_6 = r_27;
t_8 = (t_8).wrapping_add(1u64);
}
x_28 = t_6;
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_67 = x_28;
}
__nm_Tstrata_types_Principal::C1 => {
r_67 = x_28;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_29 = __f0.clone();
t_33 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_34 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_29);
t_35 = k_std_array_filter_718768e5_u(t_33, t_34);
t_36 = x_28;
t_38 = 0u64;
t_39 = (t_35.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_35[__nm_ix(t_38)].clone();
t_41 = t_37.f_3.clone();
x_42 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_41, t_36);
t_43 = a0.f_6.clone();
t_44 = k_std_map_values_8f64977d(t_43);
t_45 = x_42;
t_47 = 0u64;
t_48 = (t_44.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_44[__nm_ix(t_47)].clone();
t_50 = t_46.f_2.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_51 = __f0.clone();
r_53 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_51, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_53 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_53 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_53 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_52 = __f0.clone();
r_53 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_54 = t_46.f_1.clone();
t_55 = t_37.f_1.clone();
t_56 = k_strata_types_RoleId_eq_72a603d0_u(t_54, t_55);
t_57 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_58 = t_46.f_3.clone();
t_59 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_60 = k_std_set_has_996aac9e_u(t_57, t_58, t_59);
t_61 = ((t_56) & (t_60));
t_62 = ((r_53) & (t_61));
if (t_62) != 0 {
t_63 = t_46.f_4.clone();
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_65 = t_45;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_64 = __f0.clone();
r_65 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_64, t_45);
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
} else {
r_66 = t_45;
}
t_45 = r_66;
t_47 = (t_47).wrapping_add(1u64);
}
t_36 = t_45;
t_38 = (t_38).wrapping_add(1u64);
}
r_67 = t_36;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
t_69 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_70 = a0.f_1.clone();
t_71 = k_std_map_get_72d7be2b_u(t_69, t_70, a1);
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_83 = x_68;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_72.f_2.clone();
t_74 = k_std_map_values_e3472a93(t_73);
t_75 = x_68;
t_77 = 0u64;
t_78 = (t_74.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = t_74[__nm_ix(t_77)].clone();
t_80 = t_76.f_6.clone();
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_82 = t_75;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_81 = __f0.clone();
r_82 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_81, t_75);
}
_ => {
__nm_trap();
}
}
}
t_75 = r_82;
t_77 = (t_77).wrapping_add(1u64);
}
r_83 = t_75;
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
t_85 = k_std_set_empty_e303dcfe();
return Tstrata_kernel_query_plan_Collector { f_0: x_84, f_1: t_85 };
}

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_30(mut cp_32: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_31 = a0.f_2.clone();
return k_strata_types_ObjectTypeId_eq_ee014195_u(t_31, cp_32);
}

pub fn k_strata_kernel_query_plan_Collector_note_83fba374_u(mut a0: Tstrata_kernel_query_plan_Collector, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Record) -> Tstrata_kernel_query_plan_Collector {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_11: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_19: u8 = 0u8;
let mut v_20: i64 = 0i64;
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut v_22: i64 = 0i64;
let mut v_23: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_26: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_27: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_28: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_29: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_30: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_33: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_34: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_37: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_38: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_39: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_40: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_42: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_43: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_44: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_45: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = t_0.f_5.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = t_1.f_1.clone();
t_4 = a2.f_1.clone();
t_5 = k_std_map_get_72d7be2b_u(t_2, t_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_45 = a0;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0.clone();
t_7 = a0.f_0.clone();
t_8 = a0.f_0.clone();
t_9 = k_std_set_elements_d9bfcab4(t_8);
t_10 = a0.f_1.clone();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.query_plan.Collector.note");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_12);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_state_Record_get_4ef205d7_u(a2.clone(), v_17.clone());
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_42 = t_11;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_19 = __f0.clone();
r_42 = t_11;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_20 = __f0.clone();
r_42 = t_11;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_21 = __f0.clone();
r_42 = t_11;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_22 = __f0.clone();
r_42 = t_11;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_25 = v_6.f_2.clone();
t_26 = k_std_map_get_57f6cd71_u(t_24, t_25, v_17);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_40 = t_11;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_27 = __f0.clone();
t_28 = v_27.f_2.clone();
t_29 = k_strata_kernel_types_FieldType_ref_target_01044950(t_28);
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_39 = t_11;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_30 = __f0.clone();
t_31 = v_30.f_2.clone();
if (t_31) != 0 {
r_38 = t_11;
} else {
t_32 = v_30.f_0.clone();
x_33 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_32, v_23)) };
t_34 = a1.f_1.clone();
t_35 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_34, x_33.clone());
if (t_35) != 0 {
r_37 = t_11;
} else {
t_36 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_37 = k_std_set_insert_cc1161f9_u(t_36, t_11, x_33);
}
r_38 = r_37;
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
r_42 = r_40;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_41 = __f0.clone();
r_42 = t_11;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_43 = __f0.clone();
r_44 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_44;
t_13 = (t_13).wrapping_add(1u64);
}
r_45 = Tstrata_kernel_query_plan_Collector { f_0: t_7, f_1: t_11 };
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(mut a0: u8) -> Big {
return Big::S(240i64);
}

pub fn k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(mut a0: u8) -> u32 {
return k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
}

pub fn k_strata_kernel_query_plan_IndexPlan_eq_ee8d5553_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_kernel_query_plan_IndexPlan) -> u8 {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_4: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_7: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_FieldId_eq_929a38f5_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_strata_kernel_query_plan_Probe_eq_34d73f31_u(t_3, t_4);
if (t_5) != 0 {
t_6 = a0.f_2.clone();
t_7 = a1.f_2.clone();
r_8 = k_strata_kernel_query_plan_PlanOrder_eq_31d669d9_u(t_6, t_7);
} else {
r_8 = 0u8;
}
r_9 = r_8;
} else {
r_9 = 0u8;
}
return r_9;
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
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut v_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: u8 = 0u8;
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_11 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_12 = __f0.clone();
r_14 = k_strata_types_Value_eq_f48447d0_u(v_11, v_12);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_13 = __f0.clone();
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
v_15 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_16 = __f0.clone();
r_18 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_17 = __f0.clone();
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
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: u8 = 0u8;
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_10 = __f0.clone();
r_12 = k_strata_types_Value_eq_f48447d0_u(v_9, v_10);
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_11 = __f0.clone();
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
v_13 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_14 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_15 = __f0.clone();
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
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_3 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_0 = __f0.clone();
r_3 = v_0;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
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
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: u8 = 0u8;
let mut r_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut v_5: u8 = 0u8;
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: u8 = 0u8;
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut v_11: u8 = 0u8;
let mut v_12: u8 = 0u8;
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut v_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: u8 = 0u8;
let mut v_18: u8 = 0u8;
let mut v_19: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_24 = 1u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_11 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_15 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_12 = __f0.clone();
r_15 = k_std_eq_bool_1051e979_u(v_11, v_12);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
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
v_16 = __f0.clone();
v_17 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_23 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_18 = __f0.clone();
r_23 = 0u8;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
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
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut v_6: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut v_13: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_14: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_18: u8 = 0u8;
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_20: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_25: u8 = 0u8;
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_28: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut v_32: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut v_33: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_34: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_35: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_13 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_14 = __f0.clone();
r_18 = k_strata_kernel_query_plan_Operand_eq_96c2e664_u(v_13, v_14);
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_15 = __f0.clone();
r_18 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_16 = __f0.clone();
r_18 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_17 = __f0.clone();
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
v_19 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_20 = __f0.clone();
r_25 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
r_25 = k_std_eq_array_03706d5a_u(t_22, v_19, v_21);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_23 = __f0.clone();
r_25 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_24 = __f0.clone();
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
v_26 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_27 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_28 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_29 = __f0.clone();
r_31 = k_std_eq_str_3d2bf7a2_u(v_26, v_29);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_30 = __f0.clone();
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
v_32 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_33 = __f0.clone();
r_41 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_34 = __f0.clone();
r_41 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_35 = __f0.clone();
r_41 = 0u8;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_36 = __f0.clone();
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
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut v_4: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_10: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: u8 = 0u8;
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut v_14: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_17 = 1u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_12 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_10 = __f0.clone();
r_12 = k_strata_kernel_query_plan_IndexPlan_eq_ee8d5553_u(v_9, v_10);
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_11 = __f0.clone();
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
v_13 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_16 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_14 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_15 = __f0.clone();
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
let mut t_0: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_1: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut v_2: u8 = 0u8;
let mut v_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_8: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: u32 = 0u32;
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_20: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_23: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_25: u8 = 0u8;
let mut v_26: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_27: u32 = 0u32;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: u8 = 0u8;
let mut v_33: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_34: u32 = 0u32;
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_41: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_42: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_43: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_44: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_45: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_46: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_47: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_48: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_49: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut r_50: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut r_51: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_51 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_2 = __f0.clone();
r_50 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_6 = k_strata_types_ErrorKind_eq_2f326402_u(t_4, t_5);
t_7 = v_3.f_3.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_37 = 0u8;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = v_8;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_36 = 1u8;
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_14 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_20 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
v_24 = __f3.clone();
v_25 = __f4.clone();
v_26 = __f5.clone();
v_27 = __f6.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
v_31 = __f3.clone();
v_32 = __f4.clone();
v_33 = __f5.clone();
v_34 = __f6.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_35 = __f0.clone();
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
t_38 = ((t_6) & (r_37));
if (t_38) != 0 {
t_39 = (&*(a3))(0u8);
t_40 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_39)) };
t_41 = a0.f_0.clone();
t_42 = a0.f_1.clone();
t_43 = a0.f_2.clone();
t_44 = a0.f_3.clone();
t_45 = a0.f_0.clone();
t_46 = k_strata_kernel_query_plan_Collector_note_83fba374_u(v_1, t_45, a1);
t_47 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C1(t_46)) };
t_48 = Tstrata_kernel_query_plan_Reader { f_0: t_41, f_1: t_42, f_2: t_43, f_3: t_44, f_4: t_47 };
r_49 = Tstd_Tuple2_ce3ae208 { f_0: t_40, f_1: t_48 };
} else {
r_49 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
r_50 = r_49;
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
return r_51;
}

pub fn k_strata_kernel_query_plan_Reader_absorb_ce2a3ec9_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Result_41d419d2, mut a3: Arc<dyn Fn(u8) -> Tstrata_types_Record>) -> Tstd_Tuple2_f9962bfe {
let mut t_0: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_1: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut v_2: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_8: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: u32 = 0u32;
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_20: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_23: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_25: u8 = 0u8;
let mut v_26: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_27: u32 = 0u32;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: u8 = 0u8;
let mut v_33: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_34: u32 = 0u32;
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut t_41: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_42: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_43: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_44: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_45: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_46: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_47: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_48: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_49: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut r_50: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut r_51: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_51 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_2 = __f0.clone();
r_50 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_6 = k_strata_types_ErrorKind_eq_2f326402_u(t_4, t_5);
t_7 = v_3.f_3.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_37 = 0u8;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = v_8;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_36 = 1u8;
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_14 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_20 = __f0.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
v_24 = __f3.clone();
v_25 = __f4.clone();
v_26 = __f5.clone();
v_27 = __f6.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
v_31 = __f3.clone();
v_32 = __f4.clone();
v_33 = __f5.clone();
v_34 = __f6.clone();
r_36 = 0u8;
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_35 = __f0.clone();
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
t_38 = ((t_6) & (r_37));
if (t_38) != 0 {
t_39 = (&*(a3))(0u8);
t_40 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(t_39)) };
t_41 = a0.f_0.clone();
t_42 = a0.f_1.clone();
t_43 = a0.f_2.clone();
t_44 = a0.f_3.clone();
t_45 = a0.f_0.clone();
t_46 = k_strata_kernel_query_plan_Collector_note_83fba374_u(v_1, t_45, a1);
t_47 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C1(t_46)) };
t_48 = Tstrata_kernel_query_plan_Reader { f_0: t_41, f_1: t_42, f_2: t_43, f_3: t_44, f_4: t_47 };
r_49 = Tstd_Tuple2_f9962bfe { f_0: t_40, f_1: t_48 };
} else {
r_49 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
r_50 = r_49;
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
return r_51;
}

pub fn k_strata_kernel_query_plan_Reader_children_5096d487_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_RecordId, mut a4: Arc<str>) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
let mut t_13: u32 = 0u32;
let mut t_14: Big = Big::default();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_20: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_22: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a3)) };
t_2 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_3 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_4 = (t_3).wrapping_add(1u32);
t_5 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C7(a1, a2, t_1, Arc::<str>::from("$created_at"), 0u8, t_2, t_4)) };
t_6 = k_strata_kernel_query_plan_fetch_c93eca5f_u(t_0, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_9 = __nm_bofu(((t_8) as u128));
t_10 = __nm_bofu((((v_7.len() as u64)) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_14 = __nm_bofu(((t_13) as u128));
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(&*(Arc::<str>::from("descendants: a record has more than ")), &*(t_15));
t_17 = __nm_cat(&*(Arc::<str>::from(" children through ")), &*(a4));
t_18 = __nm_cat(&*(t_16), &*(t_17));
t_19 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_18);
r_20 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_19)) };
} else {
r_20 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_7)) };
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_21 = __f0.clone();
r_22 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_TreeDef, mut a3: Tstd_Option_05b8896e, mut a4: u32) -> Tstd_Tuple2_17d1bb08 {
let mut t_0: Big = Big::default();
let mut v_1: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_4: u32 = 0u32;
let mut t_5: Big = Big::default();
let mut v_6: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: Tstrata_types_Result_48a6c641 = Tstrata_types_Result_48a6c641::__nm_zero();
let mut r_9: Tstrata_types_Result_48a6c641 = Tstrata_types_Result_48a6c641::__nm_zero();
let mut v_10: Big = Big::default();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_17: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_18: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_19: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_24: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_25: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_26: u8 = 0u8;
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_35: i64 = 0i64;
let mut t_36: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_43: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_53: i64 = 0i64;
let mut t_54: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_61: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_65: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_66: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_68: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_69: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_71: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_72: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_73: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_74: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_75: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_76: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_77: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_78: u8 = 0u8;
let mut t_79: u32 = 0u32;
let mut t_80: u8 = 0u8;
let mut t_81: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_83: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_84: u32 = 0u32;
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_90: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_91: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_92: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_93: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_94: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_95: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut t_96: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut v_97: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut x_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut x_101: Big = Big::default();
let mut x_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut x_105: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_107: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_94ed71ff| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>);
let mut t_108: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_109: u64 = 0u64;
let mut t_110: u64 = 0u64;
let mut x_112: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_114: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32> = (Arc::new(|_p0: Tstd_Tuple2_94ed71ff| -> u32 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>);
let mut t_115: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_116: u64 = 0u64;
let mut t_117: u64 = 0u64;
let mut x_119: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_120: u8 = 0u8;
let mut t_121: u32 = 0u32;
let mut t_122: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_123: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_124: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_125: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_126: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut t_127: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_128: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_129: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut t_130: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_131: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_134: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_135: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_136: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut t_137: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_138: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_140: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut t_141: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_142: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut r_143: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_144: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_145: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_146: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_147: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_148: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_151: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_152: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_153: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_154: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_161: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_162: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut r_163: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut v_164: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_165: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut r_166: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_0 = Big::S(0i64);
r_9 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C0(t_0)) };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
r_8 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C1(t_3)) };
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_bofu(((v_4) as u128));
r_8 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C0(t_5)) };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
r_8 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C1(t_7)) };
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
{ let __nm_s = r_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_48a6c641::C0(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = a0.f_3.clone();
t_13 = a2.f_1.clone();
t_14 = k_std_map_get_ede6dc89_u(t_11, t_12, t_13);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_15 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_16 = Arc::new(Vec::<u32>::new());
t_17 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_18 = Tstd_Tuple3_e033cffc { f_0: t_15, f_1: t_16, f_2: t_17 };
t_19 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_18)) };
r_163 = Tstd_Tuple2_17d1bb08 { f_0: t_19, f_1: a0 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_20 = __f0.clone();
{ let __nm_s = v_20.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_21 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_22 = Arc::new(Vec::<u32>::new());
t_23 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_24 = Tstd_Tuple3_e033cffc { f_0: t_21, f_1: t_22, f_2: t_23 };
t_25 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_24)) };
r_162 = Tstd_Tuple2_17d1bb08 { f_0: t_25, f_1: a0 };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_26 = __f0.clone();
t_27 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_28 = a2.f_1.clone();
t_29 = k_strata_kernel_debug_types_Value_e585e563(v_20);
t_30 = __nm_cat(&*(Arc::<str>::from(" must be a record reference, not ")), &*(t_29));
t_31 = __nm_cat(&*(t_28), &*(t_30));
t_32 = __nm_cat(&*(Arc::<str>::from("the root parameter ")), &*(t_31));
t_33 = k_strata_kernel_intent_DomainError_new_996df661_u(t_27, t_32);
t_34 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_33)) };
r_162 = Tstd_Tuple2_17d1bb08 { f_0: t_34, f_1: a0 };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_35 = __f0.clone();
t_36 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_37 = a2.f_1.clone();
t_38 = k_strata_kernel_debug_types_Value_e585e563(v_20);
t_39 = __nm_cat(&*(Arc::<str>::from(" must be a record reference, not ")), &*(t_38));
t_40 = __nm_cat(&*(t_37), &*(t_39));
t_41 = __nm_cat(&*(Arc::<str>::from("the root parameter ")), &*(t_40));
t_42 = k_strata_kernel_intent_DomainError_new_996df661_u(t_36, t_41);
t_43 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_42)) };
r_162 = Tstd_Tuple2_17d1bb08 { f_0: t_43, f_1: a0 };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_46 = a2.f_1.clone();
t_47 = k_strata_kernel_debug_types_Value_e585e563(v_20);
t_48 = __nm_cat(&*(Arc::<str>::from(" must be a record reference, not ")), &*(t_47));
t_49 = __nm_cat(&*(t_46), &*(t_48));
t_50 = __nm_cat(&*(Arc::<str>::from("the root parameter ")), &*(t_49));
t_51 = k_strata_kernel_intent_DomainError_new_996df661_u(t_45, t_50);
t_52 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_51)) };
r_162 = Tstd_Tuple2_17d1bb08 { f_0: t_52, f_1: a0 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_55 = a2.f_1.clone();
t_56 = k_strata_kernel_debug_types_Value_e585e563(v_20);
t_57 = __nm_cat(&*(Arc::<str>::from(" must be a record reference, not ")), &*(t_56));
t_58 = __nm_cat(&*(t_55), &*(t_57));
t_59 = __nm_cat(&*(Arc::<str>::from("the root parameter ")), &*(t_58));
t_60 = k_strata_kernel_intent_DomainError_new_996df661_u(t_54, t_59);
t_61 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_60)) };
r_162 = Tstd_Tuple2_17d1bb08 { f_0: t_61, f_1: a0 };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_62 = __f0.clone();
t_63 = a2.f_0.clone();
t_64 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_63);
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_65 = __f0.clone();
t_66 = a0.f_0.clone();
t_67 = a1.f_1.clone();
t_68 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_66, t_67, v_62.clone());
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_69 = __f0.clone();
{ let __nm_s = v_69;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_70 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_71 = Arc::new(Vec::<u32>::new());
t_72 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_73 = Tstd_Tuple3_e033cffc { f_0: t_70, f_1: t_71, f_2: t_72 };
t_74 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_73)) };
r_143 = Tstd_Tuple2_17d1bb08 { f_0: t_74, f_1: a0 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(a0, v_75);
t_77 = t_76.f_0.clone();
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_78 = __f0.clone();
if (v_78) != 0 {
t_79 = a2.f_2.clone();
t_80 = (((t_79) == (0u32)) as u8);
if (t_80) != 0 {
t_81 = Arc::new(Vec::<Tstd_Tuple2_94ed71ff>::new());
t_82 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(t_81)) };
t_83 = t_76.f_1.clone();
r_95 = Tstd_Tuple2_59943b88 { f_0: t_82, f_1: t_83 };
} else {
t_84 = a2.f_2.clone();
t_85 = a2.f_0.clone();
t_86 = a1.f_2.clone();
t_87 = a1.f_1.clone();
t_88 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_89 = { let mut __t = t_88; let __v = v_62.clone(); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut __t, __v); __t };
t_90 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_91 = k_std_set_empty_dda9c184();
t_92 = k_std_set_insert_52a42234_u(t_90, t_91, v_62);
t_93 = Arc::new(Vec::<Tstd_Tuple2_94ed71ff>::new());
t_94 = t_76.f_1.clone();
r_95 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(v_65, t_84, t_85, t_86, t_87, 1u32, t_89, t_92, t_93, t_94);
}
t_96 = r_95.f_0.clone();
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7c8f0d18::C0(__f0) => {
v_97 = __f0.clone();
x_98 = __nm_bofu((((v_97.len() as u64)) as u128));
t_99 = __nm_bofu(((a4) as u128));
t_100 = __nm_badd(v_10.clone(), t_99);
x_101 = k_std_int_min_dc475d91_u(x_98.clone(), t_100);
x_102 = k_std_int_min_dc475d91_u(v_10, x_98.clone());
t_103 = __nm_bsub(x_101.clone(), x_102.clone());
t_104 = __nm_bofu((((v_97.len() as u64)) as u128));
if (((__nm_blt(x_102.clone(), Big::S(0i64))) | (((__nm_blt(t_103.clone(), Big::S(0i64))) | (((__nm_blt(t_104.clone(), x_102.clone())) | (__nm_blt(__nm_bsub(t_104.clone(), x_102.clone()), t_103.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_105 = __nm_arr_slice("strata.kernel.query_plan.Reader.descendants", v_97, ((__nm_btos(x_102)) as u64), ((__nm_btos(t_103)) as u64));
t_107 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_106(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>) };
t_108 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_109 = 0u64;
t_110 = (x_105.len() as u64);
'l_L_111: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_109) >= (t_110)) as u8)) != 0 {
break 'l_L_111;
} else {
}
{ let __v = (&*(t_107.clone()))(x_105[__nm_ix(t_109)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_108, __v); }
t_109 = (t_109).wrapping_add(1u64);
}
x_112 = t_108;
t_114 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> u32 { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_113(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>) };
t_115 = Arc::new(Vec::<u32>::new());
t_116 = 0u64;
t_117 = (x_105.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
{ let __v = (&*(t_114.clone()))(x_105[__nm_ix(t_116)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_115, __v); }
t_116 = (t_116).wrapping_add(1u64);
}
x_119 = t_115;
t_120 = __nm_blt(x_101.clone(), x_98);
if (t_120) != 0 {
if (((__nm_blt(x_101.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_101.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_121 = ((__nm_btos(x_101)) as u32);
t_122 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_121)) };
r_123 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_122)) };
} else {
r_123 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
x_124 = r_123;
t_125 = Tstd_Tuple3_e033cffc { f_0: x_112, f_1: x_119, f_2: x_124 };
t_126 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_125)) };
t_127 = r_95.f_1.clone();
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_126, f_1: t_127 };
}
__nm_Tstrata_types_Result_7c8f0d18::C1(__f0) => {
v_128 = __f0.clone();
t_129 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_128)) };
t_130 = r_95.f_1.clone();
r_131 = Tstd_Tuple2_17d1bb08 { f_0: t_129, f_1: t_130 };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_131;
} else {
t_132 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_133 = Arc::new(Vec::<u32>::new());
t_134 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_135 = Tstd_Tuple3_e033cffc { f_0: t_132, f_1: t_133, f_2: t_134 };
t_136 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_135)) };
t_137 = t_76.f_1.clone();
r_138 = Tstd_Tuple2_17d1bb08 { f_0: t_136, f_1: t_137 };
}
r_142 = r_138;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_139 = __f0.clone();
t_140 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_139)) };
t_141 = t_76.f_1.clone();
r_142 = Tstd_Tuple2_17d1bb08 { f_0: t_140, f_1: t_141 };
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
r_146 = r_143;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_144 = __f0.clone();
t_145 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_144)) };
r_146 = Tstd_Tuple2_17d1bb08 { f_0: t_145, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_146;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_147 = __f0.clone();
t_148 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_149 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_147);
t_150 = k_strata_kernel_intent_DomainError_new_996df661_u(t_148, t_149);
t_151 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_150)) };
r_152 = Tstd_Tuple2_17d1bb08 { f_0: t_151, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_152;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_153 = __f0.clone();
t_154 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_155 = a2.f_1.clone();
t_156 = k_strata_kernel_debug_types_Value_e585e563(v_20);
t_157 = __nm_cat(&*(Arc::<str>::from(" must be a record reference, not ")), &*(t_156));
t_158 = __nm_cat(&*(t_155), &*(t_157));
t_159 = __nm_cat(&*(Arc::<str>::from("the root parameter ")), &*(t_158));
t_160 = k_strata_kernel_intent_DomainError_new_996df661_u(t_154, t_159);
t_161 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_160)) };
r_162 = Tstd_Tuple2_17d1bb08 { f_0: t_161, f_1: a0 };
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
r_166 = r_163;
}
__nm_Tstrata_types_Result_48a6c641::C1(__f0) => {
v_164 = __f0.clone();
t_165 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_164)) };
r_166 = Tstd_Tuple2_17d1bb08 { f_0: t_165, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_166;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_106(mut a0: Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record {
return a0.f_0.clone();
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_113(mut a0: Tstd_Tuple2_94ed71ff) -> u32 {
return a0.f_1.clone();
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(mut a0: Tstrata_types_FieldId, mut a1: u32, mut a2: Arc<str>, mut a3: Tstd_Option_28e54c83, mut a4: Tstrata_types_ObjectTypeId, mut a5: u32, mut a6: Arc<Vec<Tstrata_types_RecordId>>, mut a7: Tstd_Set_bfa29576, mut a8: Arc<Vec<Tstd_Tuple2_94ed71ff>>, mut a9: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_59943b88 {
let mut t_0: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_2: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_3: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_4: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut v_10: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_11: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_12: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_14: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut v_20: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_23: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_30: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_34: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_35: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_36: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_37: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_38: u8 = 0u8;
let mut t_39: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_40: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_41: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_42: u8 = 0u8;
let mut t_43: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_44: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut t_45: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_46: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_47: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_48: Tstd_Tuple2_94ed71ff = Tstd_Tuple2_94ed71ff::__nm_zero();
let mut t_49: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_53: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_54: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_55: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_57: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_58: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_59: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_60: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_63: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_64: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_65: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_66: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_67: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_69: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_70: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_71: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_72: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_74: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_75: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_76: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_77: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_79: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_80: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_81: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut r_82: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_83: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_84: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_86: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_87: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_88: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_91: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut v_92: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_93: Big = Big::default();
let mut t_94: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_95: Big = Big::default();
let mut t_96: u8 = 0u8;
let mut t_97: Big = Big::default();
let mut t_98: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_99: Big = Big::default();
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_103: Big = Big::default();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_108: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_109: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_110: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u8 = 0u8;
let mut t_114: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_115: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_116: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_119: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_120: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_121: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_122: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_123: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_124: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_125: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_126: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_127: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_131: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut v_132: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_133: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_134: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_135: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: u8 = 0u8;
let mut t_139: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_140: Big = Big::default();
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_147: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_148: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_149: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_150: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_151: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut t_152: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_153: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut v_154: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_155: Tstd_Tuple2_0c6e025a = Tstd_Tuple2_0c6e025a::__nm_zero();
let mut t_156: Tstrata_types_Result_9e232d0a = Tstrata_types_Result_9e232d0a::__nm_zero();
let mut v_157: Tstd_Tuple3_1269ca4c = Tstd_Tuple3_1269ca4c::__nm_zero();
let mut t_158: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_159: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_160: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_162: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_163: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_164: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut t_165: u32 = 0u32;
let mut t_166: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_167: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_168: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut t_169: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_170: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut r_171: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut r_172: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut v_173: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_174: Tstrata_types_Result_7c8f0d18 = Tstrata_types_Result_7c8f0d18::__nm_zero();
let mut t_175: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_176: Tstd_Tuple2_59943b88 = Tstd_Tuple2_59943b88::__nm_zero();
let mut tcp_a0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut tcp_a1: u32 = 0u32;
let mut tcp_a2: Arc<str> = Arc::<str>::from("");
let mut tcp_a3: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut tcp_a4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut tcp_a5: u32 = 0u32;
let mut tcp_a6: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut tcp_a7: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut tcp_a8: Arc<Vec<Tstd_Tuple2_94ed71ff>> = Arc::new(Vec::new());
let mut tcp_a9: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
t_0 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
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
t_9 = t_4.f_0.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_10 = __f0.clone();
t_11 = t_4.f_1.clone();
t_12 = k_strata_kernel_query_plan_Reader_children_5096d487_u(t_11, a4.clone(), a0.clone(), t_5, a2.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_13 = __f0.clone();
t_14 = t_4;
t_16 = 0u64;
t_17 = (v_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = v_13[__nm_ix(t_16)].clone();
t_19 = t_14.f_0.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_22 = v_20.f_0.clone();
t_23 = t_15.f_0.clone();
t_24 = k_std_set_has_4921f2be_u(t_21, t_22, t_23);
if (t_24) != 0 {
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_26 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(" form a cycle")));
t_27 = __nm_cat(&*(Arc::<str>::from("descendants: the references through ")), &*(t_26));
t_28 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_27);
t_29 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(t_28)) };
t_30 = t_14.f_1.clone();
r_82 = Tstd_Tuple2_0c6e025a { f_0: t_29, f_1: t_30 };
} else {
t_31 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_32 = v_20.f_0.clone();
t_33 = t_15.f_0.clone();
x_34 = k_std_set_insert_52a42234_u(t_31, t_32, t_33);
t_35 = t_14.f_1.clone();
t_36 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_35, t_15.clone());
t_37 = t_36.f_0.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_38 = __f0.clone();
if (v_38) != 0 {
t_39 = t_36.f_1.clone();
t_40 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(t_39, a3.clone(), t_15.clone());
t_41 = t_40.f_0.clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_42 = __f0.clone();
if (v_42) != 0 {
t_43 = t_40.f_1.clone();
t_44 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_43, t_15.clone());
t_45 = t_44.f_0.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_46 = __f0.clone();
t_47 = v_20.f_1.clone();
t_48 = Tstd_Tuple2_94ed71ff { f_0: v_46, f_1: a5 };
t_49 = { let mut __t = t_47; let __v = t_48; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_50 = v_20.f_2.clone();
t_51 = t_15.f_0.clone();
t_52 = { let mut __t = t_50; let __v = t_51; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_53 = Tstd_Tuple3_1269ca4c { f_0: x_34, f_1: t_49, f_2: t_52 };
t_54 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_53)) };
t_55 = t_44.f_1.clone();
r_59 = Tstd_Tuple2_0c6e025a { f_0: t_54, f_1: t_55 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_56)) };
t_58 = t_44.f_1.clone();
r_59 = Tstd_Tuple2_0c6e025a { f_0: t_57, f_1: t_58 };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_59;
} else {
t_60 = v_20.f_1.clone();
t_61 = v_20.f_2.clone();
t_62 = t_15.f_0.clone();
t_63 = { let mut __t = t_61; let __v = t_62; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_64 = Tstd_Tuple3_1269ca4c { f_0: x_34, f_1: t_60, f_2: t_63 };
t_65 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_64)) };
t_66 = t_40.f_1.clone();
r_67 = Tstd_Tuple2_0c6e025a { f_0: t_65, f_1: t_66 };
}
r_71 = r_67;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_68 = __f0.clone();
t_69 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_68)) };
t_70 = t_40.f_1.clone();
r_71 = Tstd_Tuple2_0c6e025a { f_0: t_69, f_1: t_70 };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_71;
} else {
t_72 = v_20.f_1.clone();
t_73 = v_20.f_2.clone();
t_74 = Tstd_Tuple3_1269ca4c { f_0: x_34, f_1: t_72, f_2: t_73 };
t_75 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_74)) };
t_76 = t_36.f_1.clone();
r_77 = Tstd_Tuple2_0c6e025a { f_0: t_75, f_1: t_76 };
}
r_81 = r_77;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_78 = __f0.clone();
t_79 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_78)) };
t_80 = t_36.f_1.clone();
r_81 = Tstd_Tuple2_0c6e025a { f_0: t_79, f_1: t_80 };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
r_84 = r_82;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_83 = __f0.clone();
r_84 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_14 = r_84;
t_16 = (t_16).wrapping_add(1u64);
}
r_88 = t_14;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_85 = __f0.clone();
t_86 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_85)) };
t_87 = t_4.f_1.clone();
r_88 = Tstd_Tuple2_0c6e025a { f_0: t_86, f_1: t_87 };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_89 = __f0.clone();
r_90 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_90;
t_6 = (t_6).wrapping_add(1u64);
}
t_91 = t_4.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_92 = __f0.clone();
t_93 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_94 = v_92.f_1.clone();
t_95 = __nm_bofu((((t_94.len() as u64)) as u128));
t_96 = __nm_blt(t_93, t_95);
t_97 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_98 = v_92.f_0.clone();
t_99 = k_std_set_size_df07b284(t_98);
t_100 = __nm_blt(t_97, t_99);
t_101 = ((t_96) | (t_100));
if (t_101) != 0 {
t_102 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_103 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_104 = __nm_bdec(t_103);
t_105 = __nm_cat(&*(t_104), &*(Arc::<str>::from(" records")));
t_106 = __nm_cat(&*(Arc::<str>::from("descendants: the tree has more than ")), &*(t_105));
t_107 = k_strata_kernel_intent_DomainError_new_996df661_u(t_102, t_106);
t_108 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(t_107)) };
t_109 = t_4.f_1.clone();
r_172 = Tstd_Tuple2_59943b88 { f_0: t_108, f_1: t_109 };
} else {
t_110 = v_92.f_2.clone();
t_111 = __nm_bofu((((t_110.len() as u64)) as u128));
t_112 = Big::S(0i64);
t_113 = __nm_beq(t_111, t_112);
if (t_113) != 0 {
t_114 = v_92.f_1.clone();
t_115 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(t_114)) };
t_116 = t_4.f_1.clone();
r_171 = Tstd_Tuple2_59943b88 { f_0: t_115, f_1: t_116 };
} else {
t_117 = (((a5) == (a1)) as u8);
if (t_117) != 0 {
t_118 = v_92.f_2.clone();
t_119 = v_92.f_0.clone();
t_120 = v_92.f_1.clone();
t_121 = v_92.f_2.clone();
t_122 = Tstd_Tuple3_1269ca4c { f_0: t_119, f_1: t_120, f_2: t_121 };
t_123 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_122)) };
t_124 = t_4.f_1.clone();
t_125 = Tstd_Tuple2_0c6e025a { f_0: t_123, f_1: t_124 };
t_126 = t_125;
t_128 = 0u64;
t_129 = (t_118.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = t_118[__nm_ix(t_128)].clone();
t_131 = t_126.f_0.clone();
{ let __nm_s = t_131;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_132 = __f0.clone();
t_133 = t_126.f_1.clone();
t_134 = k_strata_kernel_query_plan_Reader_children_5096d487_u(t_133, a4.clone(), a0.clone(), t_127, a2.clone());
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_135 = __f0.clone();
t_136 = __nm_bofu((((v_135.len() as u64)) as u128));
t_137 = Big::S(0i64);
t_138 = __nm_beq(t_136, t_137);
if (t_138) != 0 {
r_149 = t_126;
} else {
t_139 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_140 = __nm_bofu(((a1) as u128));
t_141 = __nm_bdec(t_140);
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" levels")));
t_143 = __nm_cat(&*(Arc::<str>::from(" is deeper than ")), &*(t_142));
t_144 = __nm_cat(&*(a2.clone()), &*(t_143));
t_145 = __nm_cat(&*(Arc::<str>::from("descendants: the tree through ")), &*(t_144));
t_146 = k_strata_kernel_intent_DomainError_new_996df661_u(t_139, t_145);
t_147 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(t_146)) };
t_148 = t_126.f_1.clone();
r_149 = Tstd_Tuple2_0c6e025a { f_0: t_147, f_1: t_148 };
}
r_153 = r_149;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_150 = __f0.clone();
t_151 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_150)) };
t_152 = t_126.f_1.clone();
r_153 = Tstd_Tuple2_0c6e025a { f_0: t_151, f_1: t_152 };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_153;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_154 = __f0.clone();
r_155 = t_126;
}
_ => {
__nm_trap();
}
}
}
t_126 = r_155;
t_128 = (t_128).wrapping_add(1u64);
}
t_156 = t_126.f_0.clone();
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
v_157 = __f0.clone();
t_158 = v_92.f_1.clone();
t_159 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(t_158)) };
t_160 = t_126.f_1.clone();
r_164 = Tstd_Tuple2_59943b88 { f_0: t_159, f_1: t_160 };
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_161 = __f0.clone();
t_162 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_161)) };
t_163 = t_126.f_1.clone();
r_164 = Tstd_Tuple2_59943b88 { f_0: t_162, f_1: t_163 };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_164;
} else {
t_165 = (a5).wrapping_add(1u32);
t_166 = v_92.f_2.clone();
t_167 = v_92.f_0.clone();
t_168 = v_92.f_1.clone();
t_169 = t_4.f_1.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_165;
tcp_a6 = t_166;
tcp_a7 = t_167;
tcp_a8 = t_168;
tcp_a9 = t_169;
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
r_171 = r_170;
}
r_172 = r_171;
}
r_176 = r_172;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
v_173 = __f0.clone();
t_174 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_173)) };
t_175 = t_4.f_1.clone();
r_176 = Tstd_Tuple2_59943b88 { f_0: t_174, f_1: t_175 };
}
_ => {
__nm_trap();
}
}
}
return r_176;
}
}

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstd_Option_28e54c83, mut a2: Tstrata_types_Record) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_7: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_11: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_12: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_13: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_16: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_23: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_25: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_26: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_27: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = a0.f_1.clone();
x_1 = t_0.f_3.clone();
t_2 = a0.f_1.clone();
x_3 = t_2.f_1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_27 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_6 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_7 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_8 = a0.f_3.clone();
t_9 = a0.f_2.clone();
t_10 = a0.f_0.clone();
t_11 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_10)) };
x_12 = Tstrata_kernel_expr_Env { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: x_1, f_5: x_3, f_6: t_9, f_7: t_11 };
t_13 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_4.clone(), x_12.clone());
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_14 = __f0.clone();
r_26 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_14)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_4, x_12);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_17 = v_15.f_0.clone();
t_18 = k_strata_kernel_expr_ANCESTOR_REFUSAL_9c3f75b1(0u8);
t_19 = k_std_str_starts_with_27c40306_u(t_17, t_18);
if (t_19) != 0 {
t_20 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_21 = v_15.f_0.clone();
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_20, t_21);
r_23 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_22)) };
} else {
r_23 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
r_25 = r_23;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_24 = __f0.clone();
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
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a4: Arc<Vec<Tstd_Tuple2_eb5678cb>>, mut a5: Tstrata_kernel_query_plan_Start, mut a6: u32) -> Tstd_Tuple2_00b809ce {
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream> = (Arc::new(|_p0: Tstd_Tuple2_eb5678cb| -> Tstrata_kernel_query_plan_Stream { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream>);
let mut t_8: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_14: u32 = 0u32;
let mut t_15: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_16: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_17: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_18: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_19: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut t_20: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut v_21: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_22: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_23: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_26: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_27: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_28: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut t_36: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_42: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_43: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_44: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_45: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_46: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_48: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_49: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_50: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_51: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_52: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_62: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_63: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_64: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_65: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_66: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_67: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_68: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_69: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_76: u8 = 0u8;
let mut t_77: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_83: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_84: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_85: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_86: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_87: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_88: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_90: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_91: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_92: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_93: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_94: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_104: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_105: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_106: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_107: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_108: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_109: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_110: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_111: u8 = 0u8;
let mut t_112: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_113: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_114: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_115: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_116: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_118: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_119: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_120: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_121: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_122: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_123: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_133: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_134: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_135: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_136: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_137: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_138: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_139: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut v_141: u8 = 0u8;
let mut t_142: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_143: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_144: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_145: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_146: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_147: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_148: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_149: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_150: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_151: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_152: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_153: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_163: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor> = (Arc::new(|_p0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>);
let mut t_164: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_165: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_166: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_167: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_168: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_169: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_170: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_171: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_172: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_173: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_174: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_175: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_176: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_7 = { let __c0 = a5.clone(); (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_kernel_query_plan_Stream { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream>) };
t_8 = Arc::new(Vec::<Tstrata_kernel_query_plan_Stream>::new());
t_9 = 0u64;
t_10 = (a4.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(a4[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.query_plan.Reader.index", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
t_12 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_13 = Big::S(0i64);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_14 = ((__nm_btos(t_13)) as u32);
t_15 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_16 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_17 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_18 = Tstd_Tuple6_f3d756e4 { f_0: t_8, f_1: t_12, f_2: t_14, f_3: t_15, f_4: t_16, f_5: t_17 };
t_19 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u(a6, a3.clone(), a1.clone(), t_18, a0);
t_20 = t_19.f_0.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_819c7092::C0(__f0) => {
v_21 = __f0.clone();
t_22 = v_21.f_1.clone();
t_23 = v_21.f_0.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_End::C0 => {
t_24 = t_22.f_1.clone();
t_25 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_26 = Tstd_Tuple2_40a9dfb6 { f_0: t_24, f_1: t_25 };
t_27 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_26)) };
t_28 = t_19.f_1.clone();
r_172 = Tstd_Tuple2_00b809ce { f_0: t_27, f_1: t_28 };
}
__nm_Tstrata_kernel_query_plan_End::C1 => {
t_29 = t_22.f_0.clone();
t_30 = 1u8;
t_32 = 0u64;
t_33 = (t_29.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_29[__nm_ix(t_32)].clone();
t_35 = t_31.f_4.clone();
t_36 = t_31.f_3.clone();
t_37 = __nm_bofu((((t_36.len() as u64)) as u128));
t_38 = Big::S(0i64);
t_39 = __nm_beq(t_37, t_38);
t_40 = ((t_35) & (t_39));
t_30 = ((t_30) & (t_40));
t_32 = (t_32).wrapping_add(1u64);
}
if (t_30) != 0 {
t_41 = t_22.f_1.clone();
t_42 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_43 = Tstd_Tuple2_40a9dfb6 { f_0: t_41, f_1: t_42 };
t_44 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_43)) };
t_45 = t_19.f_1.clone();
r_69 = Tstd_Tuple2_00b809ce { f_0: t_44, f_1: t_45 };
} else {
t_46 = t_22.f_5.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
t_47 = t_22.f_1.clone();
t_48 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_49 = Tstd_Tuple2_40a9dfb6 { f_0: t_47, f_1: t_48 };
t_50 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_49)) };
t_51 = t_19.f_1.clone();
r_68 = Tstd_Tuple2_00b809ce { f_0: t_50, f_1: t_51 };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_52 = __f0.clone();
t_53 = t_22.f_1.clone();
t_62 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_54(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_63 = (&*(t_62))(v_52);
t_64 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_63)) };
t_65 = Tstd_Tuple2_40a9dfb6 { f_0: t_53, f_1: t_64 };
t_66 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_65)) };
t_67 = t_19.f_1.clone();
r_68 = Tstd_Tuple2_00b809ce { f_0: t_66, f_1: t_67 };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
r_172 = r_69;
}
__nm_Tstrata_kernel_query_plan_End::C2 => {
t_70 = t_22.f_0.clone();
t_71 = 1u8;
t_73 = 0u64;
t_74 = (t_70.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_70[__nm_ix(t_73)].clone();
t_76 = t_72.f_4.clone();
t_77 = t_72.f_3.clone();
t_78 = __nm_bofu((((t_77.len() as u64)) as u128));
t_79 = Big::S(0i64);
t_80 = __nm_beq(t_78, t_79);
t_81 = ((t_76) & (t_80));
t_71 = ((t_71) & (t_81));
t_73 = (t_73).wrapping_add(1u64);
}
if (t_71) != 0 {
t_82 = t_22.f_1.clone();
t_83 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_84 = Tstd_Tuple2_40a9dfb6 { f_0: t_82, f_1: t_83 };
t_85 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_84)) };
t_86 = t_19.f_1.clone();
r_171 = Tstd_Tuple2_00b809ce { f_0: t_85, f_1: t_86 };
} else {
t_87 = a3.f_2.clone();
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_88 = t_22.f_3.clone();
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
t_89 = t_22.f_1.clone();
t_90 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_91 = Tstd_Tuple2_40a9dfb6 { f_0: t_89, f_1: t_90 };
t_92 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_91)) };
t_93 = t_19.f_1.clone();
r_110 = Tstd_Tuple2_00b809ce { f_0: t_92, f_1: t_93 };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_94 = __f0.clone();
t_95 = t_22.f_1.clone();
t_104 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_96(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_105 = (&*(t_104))(v_94);
t_106 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_105)) };
t_107 = Tstd_Tuple2_40a9dfb6 { f_0: t_95, f_1: t_106 };
t_108 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_107)) };
t_109 = t_19.f_1.clone();
r_110 = Tstd_Tuple2_00b809ce { f_0: t_108, f_1: t_109 };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_110;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_111 = __f0.clone();
t_112 = t_22.f_4.clone();
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
t_113 = t_19.f_1.clone();
t_114 = t_113.f_4.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
t_115 = t_19.f_1.clone();
r_122 = k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(t_115, a1, a2, a3, a5, a6);
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_116 = __f0.clone();
t_117 = t_22.f_1.clone();
t_118 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_119 = Tstd_Tuple2_40a9dfb6 { f_0: t_117, f_1: t_118 };
t_120 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_119)) };
t_121 = t_19.f_1.clone();
r_122 = Tstd_Tuple2_00b809ce { f_0: t_120, f_1: t_121 };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_122;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_123 = __f0.clone();
t_124 = t_22.f_1.clone();
t_133 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_125(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_134 = (&*(t_133))(v_123);
t_135 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_134)) };
t_136 = Tstd_Tuple2_40a9dfb6 { f_0: t_124, f_1: t_135 };
t_137 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_136)) };
t_138 = t_19.f_1.clone();
r_139 = Tstd_Tuple2_00b809ce { f_0: t_137, f_1: t_138 };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_139;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
t_142 = t_22.f_4.clone();
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
t_143 = t_19.f_1.clone();
t_144 = t_143.f_4.clone();
{ let __nm_s = t_144;
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
t_145 = t_19.f_1.clone();
r_152 = k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(t_145, a1, a2, a3, a5, a6);
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_146 = __f0.clone();
t_147 = t_22.f_1.clone();
t_148 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_149 = Tstd_Tuple2_40a9dfb6 { f_0: t_147, f_1: t_148 };
t_150 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_149)) };
t_151 = t_19.f_1.clone();
r_152 = Tstd_Tuple2_00b809ce { f_0: t_150, f_1: t_151 };
}
_ => {
__nm_trap();
}
}
}
r_169 = r_152;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_153 = __f0.clone();
t_154 = t_22.f_1.clone();
t_163 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_155(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_164 = (&*(t_163))(v_153);
t_165 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_164)) };
t_166 = Tstd_Tuple2_40a9dfb6 { f_0: t_154, f_1: t_165 };
t_167 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_166)) };
t_168 = t_19.f_1.clone();
r_169 = Tstd_Tuple2_00b809ce { f_0: t_167, f_1: t_168 };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
}
_ => {
__nm_trap();
}
}
}
r_171 = r_170;
}
r_172 = r_171;
}
_ => {
__nm_trap();
}
}
}
r_176 = r_172;
}
__nm_Tstrata_types_Result_819c7092::C1(__f0) => {
v_173 = __f0.clone();
t_174 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_173)) };
t_175 = t_19.f_1.clone();
r_176 = Tstd_Tuple2_00b809ce { f_0: t_174, f_1: t_175 };
}
_ => {
__nm_trap();
}
}
}
return r_176;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_0(mut cp_3: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream {
let mut t_1: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_2: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_4: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_5: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
t_1 = a0.f_0.clone();
t_2 = a0.f_1.clone();
t_4 = a0.f_0.clone();
t_5 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_3, t_4);
t_6 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_kernel_query_plan_Stream { f_0: t_1, f_1: t_2, f_2: t_5, f_3: t_6, f_4: 0u8 };
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_125(mut cp_126: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut t_127: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_128: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_129: u8 = 0u8;
let mut v_130: Arc<str> = Arc::<str>::from("");
let mut v_131: u8 = 0u8;
let mut r_132: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
t_127 = cp_126.f_2.clone();
{ let __nm_s = t_127;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_128 = a0.f_1.clone();
r_132 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_128)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_129 = __f0.clone();
r_132 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
r_132 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_132;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_155(mut cp_156: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut t_157: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_158: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_159: u8 = 0u8;
let mut v_160: Arc<str> = Arc::<str>::from("");
let mut v_161: u8 = 0u8;
let mut r_162: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
t_157 = cp_156.f_2.clone();
{ let __nm_s = t_157;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_158 = a0.f_1.clone();
r_162 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_158)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_159 = __f0.clone();
r_162 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_160 = __f0.clone();
v_161 = __f1.clone();
r_162 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_162;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_54(mut cp_55: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut t_56: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_57: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_58: u8 = 0u8;
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut v_60: u8 = 0u8;
let mut r_61: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
t_56 = cp_55.f_2.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_57 = a0.f_1.clone();
r_61 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_57)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_58 = __f0.clone();
r_61 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_61 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_61;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_96(mut cp_97: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut t_98: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_99: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_100: u8 = 0u8;
let mut v_101: Arc<str> = Arc::<str>::from("");
let mut v_102: u8 = 0u8;
let mut r_103: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
t_98 = cp_97.f_2.clone();
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_99 = a0.f_1.clone();
r_103 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_99)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_100 = __f0.clone();
r_103 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
r_103 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
_ => {
__nm_trap();
}
}
}
return r_103;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u(mut a0: u32, mut a1: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstrata_types_QueryDef, mut a3: Tstd_Tuple6_f3d756e4, mut a4: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_e26fc650 {
let mut t_0: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut t_3: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut t_4: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_17: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_18: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_19: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_20: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_21: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_33: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_34: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: u32 = 0u32;
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut r_44: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut v_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_46: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut x_47: Tstrata_types_Result_475e6759 = Tstrata_types_Result_475e6759::__nm_zero();
let mut v_48: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut t_49: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut t_52: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut t_53: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut x_59: Big = Big::default();
let mut t_60: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_65: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_66: Big = Big::default();
let mut t_67: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut v_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_71: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut x_74: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut x_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_80: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_83: u64 = 0u64;
let mut v_84: u8 = 0u8;
let mut t_85: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_86: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_87: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_88: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_89: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_90: u8 = 0u8;
let mut t_91: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_92: u8 = 0u8;
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: u8 = 0u8;
let mut t_95: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_96: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_97: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_98: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_99: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_102: u8 = 0u8;
let mut r_103: u8 = 0u8;
let mut t_104: Big = Big::default();
let mut t_105: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_106: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_107: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut r_108: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut r_109: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut x_110: Tstd_Tuple2_acd9b332 = Tstd_Tuple2_acd9b332::__nm_zero();
let mut t_111: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_112: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_114: u32 = 0u32;
let mut t_115: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_116: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_117: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_118: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_119: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_120: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut v_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_125: Big = Big::default();
let mut t_126: Big = Big::default();
let mut x_127: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_128: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_129: Big = Big::default();
let mut t_130: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_131: Big = Big::default();
let mut t_132: Big = Big::default();
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut x_135: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_136: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_137: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_138: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_139: u8 = 0u8;
let mut t_140: Tstrata_kernel_query_plan_Stream = Tstrata_kernel_query_plan_Stream::__nm_zero();
let mut t_141: Big = Big::default();
let mut x_142: Arc<Vec<Tstrata_kernel_query_plan_Stream>> = Arc::new(Vec::new());
let mut x_143: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_144: u32 = 0u32;
let mut t_145: Big = Big::default();
let mut t_146: u32 = 0u32;
let mut x_147: u32 = 0u32;
let mut x_148: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_149: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_150: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_151: u8 = 0u8;
let mut x_152: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_153: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_154: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut t_155: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_156: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_157: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_158: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_159: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_160: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_161: u8 = 0u8;
let mut t_162: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_163: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_164: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_165: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: u8 = 0u8;
let mut t_169: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_170: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_171: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_172: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_173: u32 = 0u32;
let mut t_174: u8 = 0u8;
let mut t_175: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_176: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_177: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_178: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_179: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_180: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_181: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut t_182: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_183: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_184: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_185: u32 = 0u32;
let mut t_186: u8 = 0u8;
let mut t_187: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_188: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_189: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_190: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_191: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_192: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_193: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_194: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_195: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_196: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_197: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_198: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_199: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_200: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_201: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut t_202: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_203: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_204: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_205: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut t_206: u32 = 0u32;
let mut t_207: u8 = 0u8;
let mut t_208: Tstrata_kernel_query_plan_End = Tstrata_kernel_query_plan_End::__nm_zero();
let mut t_209: Tstd_Tuple2_5333032e = Tstd_Tuple2_5333032e::__nm_zero();
let mut t_210: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_211: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_212: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_213: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_214: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_215: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_216: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut t_217: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_218: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut r_219: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut v_220: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_221: Tstrata_types_Result_819c7092 = Tstrata_types_Result_819c7092::__nm_zero();
let mut r_222: Tstd_Tuple2_e26fc650 = Tstd_Tuple2_e26fc650::__nm_zero();
let mut tcp_a0: u32 = 0u32;
let mut tcp_a1: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut tcp_a2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut tcp_a3: Tstd_Tuple6_f3d756e4 = Tstd_Tuple6_f3d756e4::__nm_zero();
let mut tcp_a4: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
t_0 = a3.f_0.clone();
t_1 = Arc::new(Vec::<Tstrata_kernel_query_plan_Stream>::new());
t_2 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_475e6759::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_4.f_3.clone();
t_10 = __nm_bofu((((t_9.len() as u64)) as u128));
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
t_13 = t_4.f_4.clone();
t_14 = ((t_13) ^ (1u8));
t_15 = ((t_12) & (t_14));
if (t_15) != 0 {
t_16 = a4.f_0.clone();
t_17 = t_4.f_0.clone();
t_18 = t_4.f_1.clone();
t_19 = t_4.f_2.clone();
t_20 = k_strata_kernel_query_plan_index_need_2cca5f07_u(a2.clone(), a1.clone(), t_17, t_18, t_19);
t_21 = k_strata_kernel_query_plan_fetch_c93eca5f_u(t_16, t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_22 = __f0.clone();
t_23 = t_4.f_0.clone();
t_24 = t_4.f_1.clone();
t_25 = Big::S(0i64);
t_26 = __nm_bofu((((v_22.len() as u64)) as u128));
t_27 = __nm_blt(t_25, t_26);
if (t_27) != 0 {
t_28 = __nm_bofu((((v_22.len() as u64)) as u128));
t_29 = Big::S(1i64);
t_30 = __nm_bsub(t_28, t_29);
t_31 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_32 = v_22[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = k_strata_kernel_query_plan_position_9d25ac82_u(a1.clone(), t_32);
r_34 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_33)) };
} else {
r_34 = t_4.f_2.clone();
}
t_35 = __nm_bofu((((v_22.len() as u64)) as u128));
t_36 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
t_37 = __nm_bofu(((t_36) as u128));
t_38 = __nm_blt(t_35, t_37);
t_39 = Tstrata_kernel_query_plan_Stream { f_0: t_23, f_1: t_24, f_2: r_34, f_3: v_22, f_4: t_38 };
t_40 = { let mut __t = v_8; let __v = t_39; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
r_42 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_40)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_41 = __f0.clone();
r_42 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_42;
} else {
t_43 = { let mut __t = v_8; let __v = t_4; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
r_44 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_43)) };
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_475e6759::C1(__f0) => {
v_45 = __f0.clone();
r_46 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_46;
t_5 = (t_5).wrapping_add(1u64);
}
x_47 = t_3;
{ let __nm_s = x_47;
match &*__nm_s.v {
__nm_Tstrata_types_Result_475e6759::C0(__f0) => {
v_48 = __f0.clone();
t_49 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
t_50 = Big::S(0i64);
t_51 = Tstd_Tuple2_acd9b332 { f_0: t_49, f_1: t_50 };
t_52 = t_51;
t_54 = 0u64;
t_55 = (v_48.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = v_48[__nm_ix(t_54)].clone();
t_57 = t_52.f_1.clone();
t_58 = Big::S(1i64);
x_59 = __nm_badd(t_57, t_58);
t_60 = t_53.f_3.clone();
t_61 = __nm_bofu((((t_60.len() as u64)) as u128));
t_62 = Big::S(0i64);
t_63 = __nm_beq(t_61, t_62);
if (t_63) != 0 {
t_64 = t_52.f_0.clone();
r_109 = Tstd_Tuple2_acd9b332 { f_0: t_64, f_1: x_59 };
} else {
t_65 = t_52.f_0.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
t_66 = t_52.f_1.clone();
t_67 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_66)) };
r_108 = Tstd_Tuple2_acd9b332 { f_0: t_67, f_1: x_59 };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_68 = __f0.clone();
t_69 = __nm_bofu((((v_48.len() as u64)) as u128));
if (((__nm_blt(v_68.clone(), Big::S(0i64))) | (__nm_ble(t_69, v_68.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_70 = v_48[__nm_ix(((__nm_btos(v_68)) as u64))].clone();
t_71 = t_70.f_3.clone();
t_72 = Big::S(0i64);
t_73 = __nm_bofu((((t_71.len() as u64)) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (__nm_ble(t_73, t_72.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_74 = t_71[__nm_ix(((__nm_btos(t_72)) as u64))].clone();
t_75 = t_53.f_3.clone();
t_76 = Big::S(0i64);
t_77 = __nm_bofu((((t_75.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (__nm_ble(t_77, t_76.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_78 = t_75[__nm_ix(((__nm_btos(t_76)) as u64))].clone();
t_79 = a1.f_2.clone();
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_80 = x_78.f_0.clone();
t_81 = t_80.f_0.clone();
t_82 = x_74.f_0.clone();
t_83 = t_82.f_0.clone();
r_103 = (((t_81) < (t_83)) as u8);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_84 = __f0.clone();
t_85 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_74.clone());
t_86 = x_74.f_0.clone();
t_87 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_78.clone());
t_88 = x_78.f_0.clone();
t_89 = a1.f_2.clone();
t_90 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(t_89);
t_91 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_85, t_86, t_87, t_88, t_90);
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_92 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_92 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_92 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_103 = r_92;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
t_95 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_74.clone());
t_96 = x_74.f_0.clone();
t_97 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_78.clone());
t_98 = x_78.f_0.clone();
t_99 = a1.f_2.clone();
t_100 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(t_99);
t_101 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_95, t_96, t_97, t_98, t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_102 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_102 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_102 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_103 = r_102;
}
_ => {
__nm_trap();
}
}
}
if (r_103) != 0 {
t_104 = t_52.f_1.clone();
t_105 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_104)) };
r_107 = Tstd_Tuple2_acd9b332 { f_0: t_105, f_1: x_59 };
} else {
t_106 = t_52.f_0.clone();
r_107 = Tstd_Tuple2_acd9b332 { f_0: t_106, f_1: x_59 };
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
r_109 = r_108;
}
t_52 = r_109;
t_54 = (t_54).wrapping_add(1u64);
}
x_110 = t_52;
t_111 = x_110.f_0.clone();
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
t_112 = Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) };
t_113 = a3.f_1.clone();
t_114 = a3.f_2.clone();
t_115 = a3.f_3.clone();
t_116 = a3.f_4.clone();
t_117 = a3.f_5.clone();
t_118 = Tstd_Tuple6_f3d756e4 { f_0: v_48, f_1: t_113, f_2: t_114, f_3: t_115, f_4: t_116, f_5: t_117 };
t_119 = Tstd_Tuple2_5333032e { f_0: t_112, f_1: t_118 };
t_120 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_119)) };
r_219 = Tstd_Tuple2_e26fc650 { f_0: t_120, f_1: a4 };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_121 = __f0.clone();
t_122 = __nm_bofu((((v_48.len() as u64)) as u128));
if (((__nm_blt(v_121.clone(), Big::S(0i64))) | (__nm_ble(t_122, v_121.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_123 = v_48[__nm_ix(((__nm_btos(v_121.clone())) as u64))].clone();
t_124 = t_123.f_3.clone();
t_125 = Big::S(0i64);
t_126 = __nm_bofu((((t_124.len() as u64)) as u128));
if (((__nm_blt(t_125.clone(), Big::S(0i64))) | (__nm_ble(t_126, t_125.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_127 = t_124[__nm_ix(((__nm_btos(t_125)) as u64))].clone();
t_128 = t_123.f_3.clone();
t_129 = Big::S(1i64);
t_130 = t_123.f_3.clone();
t_131 = __nm_bofu((((t_130.len() as u64)) as u128));
t_132 = Big::S(1i64);
t_133 = __nm_bsub(t_131, t_132);
t_134 = __nm_bofu((((t_128.len() as u64)) as u128));
if (((__nm_blt(t_129.clone(), Big::S(0i64))) | (((__nm_blt(t_133.clone(), Big::S(0i64))) | (((__nm_blt(t_134.clone(), t_129.clone())) | (__nm_blt(__nm_bsub(t_134.clone(), t_129.clone()), t_133.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_135 = __nm_arr_slice("strata.kernel.query_plan.Reader.index/loop0", t_128, ((__nm_btos(t_129)) as u64), ((__nm_btos(t_133)) as u64));
t_136 = t_123.f_0.clone();
t_137 = t_123.f_1.clone();
t_138 = t_123.f_2.clone();
t_139 = t_123.f_4.clone();
t_140 = Tstrata_kernel_query_plan_Stream { f_0: t_136, f_1: t_137, f_2: t_138, f_3: x_135, f_4: t_139 };
t_141 = __nm_bofu((((v_48.len() as u64)) as u128));
if (((__nm_blt(v_121.clone(), Big::S(0i64))) | (__nm_ble(t_141, v_121.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_142 = { let mut __t = v_48; let __i = __nm_ix(((__nm_btos(v_121)) as u64)); let __v = t_140; __nm_set("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __i, __v); __t };
x_143 = k_strata_kernel_query_plan_position_9d25ac82_u(a1.clone(), x_127.clone());
t_144 = a3.f_2.clone();
t_145 = Big::S(1i64);
if (((__nm_blt(t_145.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_145.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_146 = ((__nm_btos(t_145)) as u32);
x_147 = (t_144).wrapping_add(t_146);
x_148 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_143.clone())) };
t_149 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(a4, x_127.clone());
t_150 = t_149.f_0.clone();
{ let __nm_s = t_150;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_151 = __f0.clone();
if (v_151) != 0 {
x_152 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_143.clone())) };
t_153 = t_149.f_1.clone();
t_154 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_153, x_127);
t_155 = t_154.f_0.clone();
{ let __nm_s = t_155;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_156 = __f0.clone();
t_157 = t_154.f_1.clone();
t_158 = a2.f_2.clone();
t_159 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(t_157, t_158, v_156.clone());
t_160 = t_159.f_0.clone();
{ let __nm_s = t_160;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_161 = __f0.clone();
if (v_161) != 0 {
t_162 = a3.f_1.clone();
x_163 = { let mut __t = t_162; let __v = v_156; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
t_164 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_143)) };
x_165 = Tstd_Tuple6_f3d756e4 { f_0: x_142, f_1: x_163.clone(), f_2: x_147, f_3: x_148, f_4: x_152, f_5: t_164 };
t_166 = __nm_bofu((((x_163.len() as u64)) as u128));
t_167 = __nm_bofu(((a0) as u128));
t_168 = __nm_beq(t_166, t_167);
if (t_168) != 0 {
t_169 = Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C1) };
t_170 = Tstd_Tuple2_5333032e { f_0: t_169, f_1: x_165 };
t_171 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_170)) };
t_172 = t_159.f_1.clone();
r_181 = Tstd_Tuple2_e26fc650 { f_0: t_171, f_1: t_172 };
} else {
t_173 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_174 = (((x_147) >= (t_173)) as u8);
if (t_174) != 0 {
t_175 = Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C2) };
t_176 = Tstd_Tuple2_5333032e { f_0: t_175, f_1: x_165 };
t_177 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_176)) };
t_178 = t_159.f_1.clone();
r_180 = Tstd_Tuple2_e26fc650 { f_0: t_177, f_1: t_178 };
} else {
t_179 = t_159.f_1.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_165;
tcp_a4 = t_179;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_181 = r_180;
}
r_193 = r_181;
} else {
t_182 = a3.f_1.clone();
t_183 = a3.f_5.clone();
x_184 = Tstd_Tuple6_f3d756e4 { f_0: x_142, f_1: t_182, f_2: x_147, f_3: x_148, f_4: x_152, f_5: t_183 };
t_185 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_186 = (((x_147) >= (t_185)) as u8);
if (t_186) != 0 {
t_187 = Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C2) };
t_188 = Tstd_Tuple2_5333032e { f_0: t_187, f_1: x_184 };
t_189 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_188)) };
t_190 = t_159.f_1.clone();
r_192 = Tstd_Tuple2_e26fc650 { f_0: t_189, f_1: t_190 };
} else {
t_191 = t_159.f_1.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_184;
tcp_a4 = t_191;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_193 = r_192;
}
r_197 = r_193;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_194 = __f0.clone();
t_195 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_194)) };
t_196 = t_159.f_1.clone();
r_197 = Tstd_Tuple2_e26fc650 { f_0: t_195, f_1: t_196 };
}
_ => {
__nm_trap();
}
}
}
r_201 = r_197;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_198 = __f0.clone();
t_199 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_198)) };
t_200 = t_154.f_1.clone();
r_201 = Tstd_Tuple2_e26fc650 { f_0: t_199, f_1: t_200 };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_201;
} else {
t_202 = a3.f_1.clone();
t_203 = a3.f_4.clone();
t_204 = a3.f_5.clone();
x_205 = Tstd_Tuple6_f3d756e4 { f_0: x_142, f_1: t_202, f_2: x_147, f_3: x_148, f_4: t_203, f_5: t_204 };
t_206 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_207 = (((x_147) >= (t_206)) as u8);
if (t_207) != 0 {
t_208 = Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C2) };
t_209 = Tstd_Tuple2_5333032e { f_0: t_208, f_1: x_205 };
t_210 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_209)) };
t_211 = t_149.f_1.clone();
r_213 = Tstd_Tuple2_e26fc650 { f_0: t_210, f_1: t_211 };
} else {
t_212 = t_149.f_1.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_205;
tcp_a4 = t_212;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_214 = r_213;
}
r_218 = r_214;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_215 = __f0.clone();
t_216 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_215)) };
t_217 = t_149.f_1.clone();
r_218 = Tstd_Tuple2_e26fc650 { f_0: t_216, f_1: t_217 };
}
_ => {
__nm_trap();
}
}
}
r_219 = r_218;
}
_ => {
__nm_trap();
}
}
}
r_222 = r_219;
}
__nm_Tstrata_types_Result_475e6759::C1(__f0) => {
v_220 = __f0.clone();
t_221 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_220)) };
r_222 = Tstd_Tuple2_e26fc650 { f_0: t_221, f_1: a4 };
}
_ => {
__nm_trap();
}
}
}
return r_222;
}
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId) -> Tstd_Tuple2_db21e8b9 {
let mut t_0: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_3: u32 = 0u32;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_10: u32 = 0u32;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: u32 = 0u32;
let mut t_23: Big = Big::default();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_33: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_34: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_36: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_37: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_38: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut v_43: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_44: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut x_45: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_46: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_47: u8 = 0u8;
let mut t_48: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut x_49: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut t_50: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_51: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_52: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_53: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_54: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_55: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_56: u8 = 0u8;
let mut t_57: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_59: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut t_60: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut t_61: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut v_65: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_66: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_72: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut r_73: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut t_74: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_75: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_77: Tstd_Tuple2_02b9dd6b = Tstd_Tuple2_02b9dd6b::__nm_zero();
let mut t_78: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_80: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_81: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_82: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_83: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_84: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_86: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_87: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_88: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_90: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_91: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_92: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_93: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_94: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_95: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_97: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_98: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_99: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut x_102: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_103: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut v_104: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_137: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_02b9dd6b| -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>>);
let mut t_138: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut t_140: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_141: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_142: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut r_143: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut v_144: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_145: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut r_146: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_3 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_4 = __nm_bofu(((t_3) as u128));
t_5 = Big::S(1i64);
t_6 = __nm_badd(t_4, t_5);
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_7 = ((__nm_btos(t_6)) as u32);
t_8 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(t_0, t_1, t_2, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_11 = __nm_bofu(((t_10) as u128));
t_12 = __nm_bofu((((v_9.len() as u64)) as u128));
t_13 = __nm_blt(t_11, t_12);
if (t_13) != 0 {
t_14 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_15 = a2.f_0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" orders ")));
t_18 = a1.f_1.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(t_17), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" records, more than the scan bound of ")));
t_22 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_23 = __nm_bofu(((t_22) as u128));
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(&*(t_21), &*(t_24));
t_26 = k_strata_kernel_intent_DomainError_new_996df661_u(t_14, t_25);
t_27 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_28 = a2.f_0.clone();
t_29 = __nm_cat(&*(Arc::<str>::from("scan-bound:")), &*(t_28));
t_30 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_29, Arc::<str>::from("the query is not served by a window of the object type"));
t_31 = { let mut __t = t_27; let __v = t_30; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
t_32 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_26, t_31);
t_33 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(t_32)) };
r_143 = Tstd_Tuple2_db21e8b9 { f_0: t_33, f_1: a0 };
} else {
t_34 = Arc::new(Vec::<Tstd_Tuple2_02b9dd6b>::new());
t_35 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_34)) };
t_36 = Tstd_Tuple2_db21e8b9 { f_0: t_35, f_1: a0 };
t_37 = t_36;
t_39 = 0u64;
t_40 = (v_9.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = v_9[__nm_ix(t_39)].clone();
t_42 = t_37.f_0.clone();
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_43 = __f0.clone();
t_44 = t_37.f_1.clone();
x_45 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_44, t_38.clone());
t_46 = x_45.f_0.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_47 = __f0.clone();
if (v_47) != 0 {
t_48 = x_45.f_1.clone();
x_49 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_48, t_38);
t_50 = x_49.f_0.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_51 = __f0.clone();
t_52 = x_49.f_1.clone();
t_53 = a1.f_2.clone();
x_54 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(t_52, t_53, v_51.clone());
t_55 = x_54.f_0.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_56 = __f0.clone();
if (v_56) != 0 {
t_57 = a1.f_4.clone();
t_58 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_59 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_58)) };
t_60 = t_59;
t_62 = 0u64;
t_63 = (t_57.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_57[__nm_ix(t_62)].clone();
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_1153bb03::C0 => {
r_73 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
v_65 = __f0.clone();
t_66 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_51.clone())) };
t_67 = t_61.f_0.clone();
t_68 = k_strata_kernel_expr_attribute_c35d369f_u(t_66, t_67);
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_69 = __f0.clone();
t_70 = { let mut __t = v_65; let __v = v_69; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
r_72 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_70)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_71 = __f0.clone();
r_72 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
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
t_60 = r_73;
t_62 = (t_62).wrapping_add(1u64);
}
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_1153bb03::C0 => {
t_74 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_43)) };
t_75 = x_54.f_1.clone();
r_81 = Tstd_Tuple2_db21e8b9 { f_0: t_74, f_1: t_75 };
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
v_76 = __f0.clone();
t_77 = Tstd_Tuple2_02b9dd6b { f_0: v_76, f_1: v_51 };
t_78 = { let mut __t = v_43; let __v = t_77; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
t_79 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_78)) };
t_80 = x_54.f_1.clone();
r_81 = Tstd_Tuple2_db21e8b9 { f_0: t_79, f_1: t_80 };
}
_ => {
__nm_trap();
}
}
}
r_84 = r_81;
} else {
t_82 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_43)) };
t_83 = x_54.f_1.clone();
r_84 = Tstd_Tuple2_db21e8b9 { f_0: t_82, f_1: t_83 };
}
r_88 = r_84;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_85 = __f0.clone();
t_86 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_85)) };
t_87 = x_54.f_1.clone();
r_88 = Tstd_Tuple2_db21e8b9 { f_0: t_86, f_1: t_87 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_88;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_89 = __f0.clone();
t_90 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_89)) };
t_91 = x_49.f_1.clone();
r_92 = Tstd_Tuple2_db21e8b9 { f_0: t_90, f_1: t_91 };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_92;
} else {
t_93 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_43)) };
t_94 = x_45.f_1.clone();
r_95 = Tstd_Tuple2_db21e8b9 { f_0: t_93, f_1: t_94 };
}
r_99 = r_95;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_96 = __f0.clone();
t_97 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_96)) };
t_98 = x_45.f_1.clone();
r_99 = Tstd_Tuple2_db21e8b9 { f_0: t_97, f_1: t_98 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_100 = __f0.clone();
r_101 = t_37;
}
_ => {
__nm_trap();
}
}
}
t_37 = r_101;
t_39 = (t_39).wrapping_add(1u64);
}
x_102 = t_37;
t_103 = x_102.f_0.clone();
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_104 = __f0.clone();
t_137 = { let __c0 = a1.f_4.clone(); (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> { k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_105(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>>) };
t_138 = k_std_array_sort_6c3c2939_u(t_137, v_104);
t_139 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_138)) };
t_140 = x_102.f_1.clone();
r_142 = Tstd_Tuple2_db21e8b9 { f_0: t_139, f_1: t_140 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_141 = __f0.clone();
r_142 = x_102;
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
}
r_146 = r_143;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_144 = __f0.clone();
t_145 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_144)) };
r_146 = Tstd_Tuple2_db21e8b9 { f_0: t_145, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_146;
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_105(mut cp_136: Arc<Vec<Tstrata_types_OrderKey>>, mut a0: Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_136; (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Tstd_Ordering { k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_106(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_106(mut cp_107: Tstd_Tuple2_02b9dd6b, mut cp_126: Arc<Vec<Tstrata_types_OrderKey>>, mut a0: Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering {
let mut x_108: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_110: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_115: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_116: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_117: Big = Big::default();
let mut t_118: u64 = 0u64;
let mut t_119: u64 = 0u64;
let mut t_121: Big = Big::default();
let mut t_122: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_123: Big = Big::default();
let mut t_124: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_125: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_127: Big = Big::default();
let mut t_128: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut x_129: u8 = 0u8;
let mut r_130: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_131: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_132: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_133: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_134: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_135: Tstd_Ordering = Tstd_Ordering::__nm_zero();
x_108 = cp_107.f_0.clone();
x_109 = a0.f_0.clone();
x_110 = cp_107.f_1.clone();
x_111 = a0.f_1.clone();
t_112 = Big::S(0i64);
t_113 = __nm_bofu((((x_108.len() as u64)) as u128));
t_114 = k_std_array_range_b5e8a0dd_u(t_112, t_113);
t_115 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
t_116 = t_115;
t_118 = 0u64;
t_119 = (t_114.len() as u64);
'l_L_120: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
if ((((t_118) >= (t_119)) as u8)) != 0 {
break 'l_L_120;
} else {
}
t_117 = t_114[__nm_ix(t_118)].clone();
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_132 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_121 = __nm_bofu((((x_108.len() as u64)) as u128));
if (((__nm_blt(t_117.clone(), Big::S(0i64))) | (__nm_ble(t_121, t_117.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_122 = x_108[__nm_ix(((__nm_btos(t_117.clone())) as u64))].clone();
t_123 = __nm_bofu((((x_109.len() as u64)) as u128));
if (((__nm_blt(t_117.clone(), Big::S(0i64))) | (__nm_ble(t_123, t_117.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_124 = x_109[__nm_ix(((__nm_btos(t_117.clone())) as u64))].clone();
x_125 = k_strata_types_Value_cmp_bb1e0072_u(t_122, t_124);
t_127 = __nm_bofu((((cp_126.len() as u64)) as u128));
if (((__nm_blt(t_117.clone(), Big::S(0i64))) | (__nm_ble(t_127, t_117.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_128 = cp_126[__nm_ix(((__nm_btos(t_117)) as u64))].clone();
x_129 = t_128.f_1.clone();
if (x_129) != 0 {
{ let __nm_s = x_125;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_130 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
__nm_Tstd_Ordering::C1 => {
r_130 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_130 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
} else {
r_131 = x_125;
}
r_132 = r_131;
}
__nm_Tstd_Ordering::C2 => {
r_132 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
t_116 = r_132;
t_118 = (t_118).wrapping_add(1u64);
}
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_135 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_133 = x_110.f_0.clone();
t_134 = x_111.f_0.clone();
r_135 = k_strata_types_RecordId_cmp_56318dd7_u(t_133, t_134);
}
__nm_Tstd_Ordering::C2 => {
r_135 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_135;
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
let mut t_1: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut v_2: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>);
let mut t_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u32 = 0u32;
let mut t_26: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_27: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_28: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_29: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_30: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_32: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_33: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_34: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_0 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(a0, a1, a2);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_bofu((((v_2.len() as u64)) as u128));
t_4 = k_std_int_min_dc475d91_u(a3.clone(), t_3);
t_5 = __nm_bofu(((a4) as u128));
t_6 = __nm_bofu((((v_2.len() as u64)) as u128));
t_7 = __nm_bofu((((v_2.len() as u64)) as u128));
t_8 = k_std_int_min_dc475d91_u(a3.clone(), t_7);
t_9 = __nm_bsub(t_6, t_8);
t_10 = k_std_int_min_dc475d91_u(t_5, t_9);
t_11 = __nm_bofu((((v_2.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_11.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_11.clone(), t_4.clone()), t_10.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_12 = __nm_arr_slice("strata.kernel.query_plan.Reader.scan", v_2.clone(), ((__nm_btos(t_4)) as u64), ((__nm_btos(t_10)) as u64));
t_14 = { (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_l_13(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>) };
t_15 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_16 = 0u64;
t_17 = (t_12.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.query_plan.Reader.scan");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
{ let __v = (&*(t_14.clone()))(t_12[__nm_ix(t_16)].clone()); __nm_push("strata.kernel.query_plan.Reader.scan", &mut t_15, __v); }
t_16 = (t_16).wrapping_add(1u64);
}
t_19 = __nm_bofu(((a4) as u128));
t_20 = __nm_badd(a3.clone(), t_19);
t_21 = __nm_bofu((((v_2.len() as u64)) as u128));
t_22 = __nm_blt(t_20, t_21);
if (t_22) != 0 {
t_23 = __nm_bofu(((a4) as u128));
t_24 = __nm_badd(a3, t_23);
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_24.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_25 = ((__nm_btos(t_24)) as u32);
t_26 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_25)) };
r_27 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_26)) };
} else {
r_27 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
t_28 = Tstd_Tuple2_40a9dfb6 { f_0: t_15, f_1: r_27 };
t_29 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_28)) };
t_30 = t_0.f_1.clone();
r_34 = Tstd_Tuple2_00b809ce { f_0: t_29, f_1: t_30 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_31 = __f0.clone();
t_32 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_31)) };
t_33 = t_0.f_1.clone();
r_34 = Tstd_Tuple2_00b809ce { f_0: t_32, f_1: t_33 };
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_l_13(mut a0: Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record {
return a0.f_1.clone();
}

pub fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a4: Tstrata_kernel_query_plan_Start, mut a5: u32) -> Tstd_Tuple2_00b809ce {
let mut t_0: Tstd_Tuple2_db21e8b9 = Tstd_Tuple2_db21e8b9::__nm_zero();
let mut t_1: Tstrata_types_Result_b4953279 = Tstrata_types_Result_b4953279::__nm_zero();
let mut v_2: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_5: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_6: Tstd_Tuple2_02b9dd6b = Tstd_Tuple2_02b9dd6b::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_15: u64 = 0u64;
let mut v_16: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_17: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut r_30: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut x_31: Big = Big::default();
let mut x_32: Big = Big::default();
let mut x_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: u32 = 0u32;
let mut t_38: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_39: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_40: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Arc<Vec<Tstd_Tuple2_02b9dd6b>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>);
let mut t_47: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut x_51: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_52: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_53: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_54: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_56: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_57: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_58: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_0 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(a0, a1, a2);
t_1 = t_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
v_2 = __f0.clone();
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple2_13075b9b { f_0: t_3, f_1: 1u8 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Reader.scan_from");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_2[__nm_ix(t_7)].clone();
t_10 = t_5.f_1.clone();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Start::C0 => {
r_23 = 1u8;
}
__nm_Tstrata_kernel_query_plan_Start::C1(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_0.clone();
t_13 = t_6.f_1.clone();
t_14 = t_13.f_0.clone();
t_15 = t_14.f_0.clone();
r_23 = (((t_12) < (t_15)) as u8);
}
__nm_Tstrata_kernel_query_plan_Start::C2(__f0) => {
v_16 = __f0.clone();
t_17 = t_6.f_1.clone();
t_18 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a3.clone(), t_17);
t_19 = t_6.f_1.clone();
t_20 = t_19.f_0.clone();
t_21 = a3.f_2.clone();
t_22 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(t_21);
r_23 = k_strata_kernel_query_plan_is_after_e127fd68_u(t_18, t_20, v_16, t_22);
}
_ => {
__nm_trap();
}
}
}
t_24 = ((r_23) ^ (1u8));
t_25 = ((t_10) & (t_24));
if (t_25) != 0 {
t_26 = t_5.f_0.clone();
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_26, t_27);
r_30 = Tstd_Tuple2_13075b9b { f_0: t_28, f_1: 1u8 };
} else {
t_29 = t_5.f_0.clone();
r_30 = Tstd_Tuple2_13075b9b { f_0: t_29, f_1: 0u8 };
}
t_5 = r_30;
t_7 = (t_7).wrapping_add(1u64);
}
x_31 = t_5.f_0.clone();
x_32 = __nm_bofu(((a5) as u128));
x_33 = __nm_bofu((((v_2.len() as u64)) as u128));
t_34 = __nm_badd(x_31.clone(), x_32.clone());
t_35 = __nm_blt(t_34, x_33.clone());
if (t_35) != 0 {
t_36 = __nm_badd(x_31.clone(), x_32.clone());
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_36.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan_from", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_37 = ((__nm_btos(t_36)) as u32);
t_38 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_37)) };
r_39 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_38)) };
} else {
r_39 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
x_40 = r_39;
t_41 = __nm_bsub(x_33, x_31.clone());
t_42 = k_std_int_min_dc475d91_u(x_32, t_41);
t_43 = __nm_bofu((((v_2.len() as u64)) as u128));
if (((__nm_blt(x_31.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), x_31.clone())) | (__nm_blt(__nm_bsub(t_43.clone(), x_31.clone()), t_42.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan_from", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_44 = __nm_arr_slice("strata.kernel.query_plan.Reader.scan_from", v_2, ((__nm_btos(x_31)) as u64), ((__nm_btos(t_42)) as u64));
t_46 = { (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_l_45(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>) };
t_47 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_48 = 0u64;
t_49 = (t_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.query_plan.Reader.scan_from");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
{ let __v = (&*(t_46.clone()))(t_44[__nm_ix(t_48)].clone()); __nm_push("strata.kernel.query_plan.Reader.scan_from", &mut t_47, __v); }
t_48 = (t_48).wrapping_add(1u64);
}
x_51 = t_47;
t_52 = Tstd_Tuple2_40a9dfb6 { f_0: x_51, f_1: x_40 };
t_53 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_52)) };
t_54 = t_0.f_1.clone();
r_58 = Tstd_Tuple2_00b809ce { f_0: t_53, f_1: t_54 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
v_55 = __f0.clone();
t_56 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_55)) };
t_57 = t_0.f_1.clone();
r_58 = Tstd_Tuple2_00b809ce { f_0: t_56, f_1: t_57 };
}
_ => {
__nm_trap();
}
}
}
return r_58;
}

pub fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_l_45(mut a0: Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record {
return a0.f_1.clone();
}

pub fn k_strata_kernel_query_plan_Reader_shown_46474f87_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record) -> Tstd_Tuple2_f9962bfe {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_5: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut t_8: Arc<dyn Fn(u8) -> Tstrata_types_Record> = (Arc::new(|_p0: u8| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstrata_types_Record>);
t_0 = a0.f_1.clone();
t_1 = a0.f_0.clone();
t_2 = t_0.f_1.clone();
t_3 = a0.f_2.clone();
t_4 = t_0.f_3.clone();
t_5 = k_strata_kernel_read_redact_690b229f_u(t_1, t_2, t_3, t_4, a1.clone());
t_8 = { let __c0 = a1.clone(); (Arc::new(move |_a0: u8| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_shown_46474f87_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Record>) };
return k_strata_kernel_query_plan_Reader_absorb_ce2a3ec9_u(a0, a1, t_5, t_8);
}

pub fn k_strata_kernel_query_plan_Reader_shown_46474f87_u_l_6(mut cp_7: Tstrata_types_Record, mut a0: u8) -> Tstrata_types_Record {
return cp_7;
}

pub fn k_strata_kernel_query_plan_Reader_visible_84210cb8_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record) -> Tstd_Tuple2_ce3ae208 {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_4: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_6: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
t_0 = a0.f_1.clone();
t_1 = a0.f_0.clone();
t_2 = t_0.f_1.clone();
t_3 = t_0.f_3.clone();
t_4 = k_strata_kernel_read_visible_in_a16c2a52_u(t_1, t_2, a1.clone(), t_3);
t_6 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_kernel_query_plan_Reader_visible_84210cb8_u_l_5(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
return k_strata_kernel_query_plan_Reader_absorb_72f586a4_u(a0, a1, t_4, t_6);
}

pub fn k_strata_kernel_query_plan_Reader_visible_84210cb8_u_l_5(mut a0: u8) -> u8 {
return 0u8;
}

pub fn k_strata_kernel_query_plan_Reader_window_084c6731_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Option_9c2dd50d, mut a3: u32) -> Tstd_Tuple2_00b809ce {
let mut t_0: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: u32 = 0u32;
let mut t_3: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_7: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_8: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_15: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_16: Tstd_Tuple2_ce3ae208 = Tstd_Tuple2_ce3ae208::__nm_zero();
let mut t_17: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_18: u8 = 0u8;
let mut t_19: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_21: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_22: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_23: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_24: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_27: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_28: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_30: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_31: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_33: Big = Big::default();
let mut x_34: Big = Big::default();
let mut t_35: u32 = 0u32;
let mut x_36: Big = Big::default();
let mut x_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_43: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_44: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_45: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_54: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_55: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_56: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_57: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_58: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut r_59: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_60: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut x_64: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_66: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_67: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_68: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_69: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_70: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_74: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_76: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_77: Tstd_Tuple2_f9962bfe = Tstd_Tuple2_f9962bfe::__nm_zero();
let mut t_78: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_79: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_82: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_83: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_84: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_85: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_86: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut v_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_88: Tstd_Tuple2_16e3b55b = Tstd_Tuple2_16e3b55b::__nm_zero();
let mut t_89: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_91: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_92: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_93: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_95: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_96: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_97: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_99: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_100: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut r_101: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_102: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_103: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_104: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_3 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(t_0, t_1, a2, t_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_4 = __f0.clone();
t_5 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_6 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_5)) };
t_7 = Tstd_Tuple2_16e3b55b { f_0: t_6, f_1: a0 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (v_4.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.query_plan.Reader.window");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_4[__nm_ix(t_10)].clone();
t_13 = t_8.f_0.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_14 = __f0.clone();
t_15 = t_8.f_1.clone();
t_16 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_15, t_9.clone());
t_17 = t_16.f_0.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_18 = __f0.clone();
if (v_18) != 0 {
t_19 = { let mut __t = v_14; let __v = t_9; __nm_push("strata.kernel.query_plan.Reader.window", &mut __t, __v); __t };
t_20 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_19)) };
t_21 = t_16.f_1.clone();
r_24 = Tstd_Tuple2_16e3b55b { f_0: t_20, f_1: t_21 };
} else {
t_22 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_14)) };
t_23 = t_16.f_1.clone();
r_24 = Tstd_Tuple2_16e3b55b { f_0: t_22, f_1: t_23 };
}
r_28 = r_24;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_25 = __f0.clone();
t_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_25)) };
t_27 = t_16.f_1.clone();
r_28 = Tstd_Tuple2_16e3b55b { f_0: t_26, f_1: t_27 };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_28;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_29 = __f0.clone();
r_30 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_30;
t_10 = (t_10).wrapping_add(1u64);
}
t_31 = t_8.f_0.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_32 = __f0.clone();
x_33 = __nm_bofu(((a3) as u128));
x_34 = __nm_bofu((((v_4.len() as u64)) as u128));
t_35 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
x_36 = __nm_bofu(((t_35) as u128));
x_37 = __nm_bofu((((v_32.len() as u64)) as u128));
t_38 = __nm_beq(x_34.clone(), x_36);
if (t_38) != 0 {
t_39 = Big::S(1i64);
t_40 = __nm_bsub(x_34, t_39);
t_41 = __nm_bofu((((v_4.len() as u64)) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (__nm_ble(t_41, t_40.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_42 = v_4[__nm_ix(((__nm_btos(t_40)) as u64))].clone();
t_43 = t_42.f_0.clone();
r_44 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_43)) };
} else {
r_44 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
x_45 = r_44;
t_46 = Big::S(0i64);
t_47 = __nm_blt(t_46, x_33.clone());
t_48 = __nm_blt(x_33.clone(), x_37.clone());
t_49 = ((t_47) & (t_48));
if (t_49) != 0 {
t_50 = Big::S(1i64);
t_51 = __nm_bsub(x_33.clone(), t_50);
t_52 = __nm_bofu((((v_32.len() as u64)) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (__nm_ble(t_52, t_51.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_53 = v_32[__nm_ix(((__nm_btos(t_51)) as u64))].clone();
t_54 = t_53.f_0.clone();
t_55 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_54)) };
r_59 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_55)) };
} else {
{ let __nm_s = x_45;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_58 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(v_56)) };
r_58 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_57)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
x_60 = r_59;
t_61 = Big::S(0i64);
t_62 = k_std_int_min_dc475d91_u(x_33, x_37);
t_63 = __nm_bofu((((v_32.len() as u64)) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (((__nm_blt(t_62.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), t_61.clone())) | (__nm_blt(__nm_bsub(t_63.clone(), t_61.clone()), t_62.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_64 = __nm_arr_slice("strata.kernel.query_plan.Reader.window", v_32, ((__nm_btos(t_61)) as u64), ((__nm_btos(t_62)) as u64));
t_65 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_66 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_65)) };
t_67 = t_8.f_1.clone();
t_68 = Tstd_Tuple2_16e3b55b { f_0: t_66, f_1: t_67 };
t_69 = t_68;
t_71 = 0u64;
t_72 = (x_64.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.query_plan.Reader.window");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = x_64[__nm_ix(t_71)].clone();
t_74 = t_69.f_0.clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_75 = __f0.clone();
t_76 = t_69.f_1.clone();
t_77 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_76, t_70);
t_78 = t_77.f_0.clone();
{ let __nm_s = t_78;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_79 = __f0.clone();
t_80 = { let mut __t = v_75; let __v = v_79; __nm_push("strata.kernel.query_plan.Reader.window", &mut __t, __v); __t };
t_81 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_80)) };
t_82 = t_77.f_1.clone();
r_86 = Tstd_Tuple2_16e3b55b { f_0: t_81, f_1: t_82 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_83 = __f0.clone();
t_84 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_83)) };
t_85 = t_77.f_1.clone();
r_86 = Tstd_Tuple2_16e3b55b { f_0: t_84, f_1: t_85 };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_86;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_87 = __f0.clone();
r_88 = t_69;
}
_ => {
__nm_trap();
}
}
}
t_69 = r_88;
t_71 = (t_71).wrapping_add(1u64);
}
t_89 = t_69.f_0.clone();
{ let __nm_s = t_89;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_90 = __f0.clone();
t_91 = Tstd_Tuple2_40a9dfb6 { f_0: v_90, f_1: x_60 };
t_92 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_91)) };
t_93 = t_69.f_1.clone();
r_97 = Tstd_Tuple2_00b809ce { f_0: t_92, f_1: t_93 };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_94 = __f0.clone();
t_95 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_94)) };
t_96 = t_69.f_1.clone();
r_97 = Tstd_Tuple2_00b809ce { f_0: t_95, f_1: t_96 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_97;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_98 = __f0.clone();
t_99 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_98)) };
t_100 = t_8.f_1.clone();
r_101 = Tstd_Tuple2_00b809ce { f_0: t_99, f_1: t_100 };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_101;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_102 = __f0.clone();
t_103 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_102)) };
r_104 = Tstd_Tuple2_00b809ce { f_0: t_103, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_104;
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_51a4190c {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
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
let mut v_33: Arc<str> = Arc::<str>::from("");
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
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_51: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_57: u8 = 0u8;
let mut v_58: i64 = 0i64;
let mut v_59: Arc<str> = Arc::<str>::from("");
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
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_85: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_88: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_89: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_90: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_91: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_94: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_95: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_117: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_127: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_128: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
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
let mut v_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_146: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_147: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_156: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C4 => {
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
x_14 = k_strata_kernel_query_plan_field_of_55b3a04b(v_12.clone());
x_15 = k_strata_kernel_query_plan_field_of_55b3a04b(v_13.clone());
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_12, a1);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
r_31 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_18 = __f0.clone();
x_19 = k_strata_kernel_query_plan_flip_d1a56db3(v_11);
{ let __nm_s = x_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_20 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_18)) };
t_21 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_20 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_21)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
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
v_33 = __f0.clone();
{ let __nm_s = x_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_34 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_13, a1);
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
r_48 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_35 = __f0.clone();
x_36 = v_11;
{ let __nm_s = x_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_37 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_35)) };
t_38 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_37 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_38)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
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
v_49 = __f0.clone();
r_50 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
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
r_156 = r_51;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
x_54 = k_strata_kernel_query_plan_field_of_55b3a04b(v_52);
{ let __nm_s = x_54;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_128 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0.clone();
{ let __nm_s = v_53;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_56 = __f0.clone();
{ let __nm_s = v_56;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_57 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_58 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_59 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_60 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_61 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_62 = __f0.clone();
t_71 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_72 = k_std_array_all_5c74c297_u(t_71, v_62.clone());
if (x_72) != 0 {
t_73 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C1(v_62)) };
t_74 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_73)) };
t_75 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_74 };
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_75)) };
} else {
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_127 = r_77;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_83 = __f0.clone();
t_84 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_85 = a1.f_3.clone();
t_86 = k_std_set_has_d3ea80de_u(t_84, t_85, v_83.clone());
if (t_86) != 0 {
t_87 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C2(v_83)) };
t_88 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_87)) };
t_89 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_88 };
r_90 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_89)) };
} else {
r_90 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
r_127 = r_90;
}
__nm_Tstrata_types_Expr::C4 => {
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_91 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_92 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_93 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_94 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_100 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_101 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_102 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_107 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_108 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_109 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
v_112 = __f2.clone();
v_113 = __f3.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
v_116 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
v_119 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_126 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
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
r_156 = r_128;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_129 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_130 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_131 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_136 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_137 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_138 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
v_141 = __f2.clone();
v_142 = __f3.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
v_145 = __f2.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_146 = __f0.clone();
v_147 = __f1.clone();
v_148 = __f2.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_155 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_156;
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(mut a0: Tstrata_types_Value) -> u8 {
let mut v_64: u8 = 0u8;
let mut v_65: i64 = 0i64;
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut v_67: i64 = 0i64;
let mut v_68: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_70: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_64 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_65 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_66 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_67 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_68 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_69 = __f0.clone();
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
let mut t_2: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut t_3: u64 = 0u64;
let mut r_4: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_bb81b09c::C0 => {
r_4 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0, a1);
}
__nm_Tstd_Option_bb81b09c::C1(__f0) => {
v_0 = __f0.clone();
x_1 = k_strata_kernel_query_plan_for_query_ada696e4_u(a0.clone(), a1.clone(), v_0);
t_2 = x_1.f_1.clone();
t_3 = x_1.f_0.clone();
r_4 = k_strata_kernel_query_plan_plan_with_stats_642ca0de_u(a0, a1, t_2, t_3);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u(mut a0: Tstrata_types_Expr, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<Vec<Tstrata_types_Expr>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(v_0)) };
r_74 = { let mut __t = a1; let __v = t_1; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_74 = { let mut __t = a1; let __v = t_4; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_5, v_6, v_7)) };
r_74 = { let mut __t = a1; let __v = t_8; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_9)) };
r_74 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
r_74 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C5 => {
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
r_74 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_13 = __f0.clone();
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_13)) };
r_74 = { let mut __t = a1; let __v = t_14; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0.clone();
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_15)) };
r_74 = { let mut __t = a1; let __v = t_16; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_17 = __f0.clone();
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
v_23 = __f0.clone();
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_23)) };
r_74 = { let mut __t = a1; let __v = t_24; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
t_28 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_25, v_26, v_27)) };
r_74 = { let mut __t = a1; let __v = t_28; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_29, v_30)) };
r_74 = { let mut __t = a1; let __v = t_31; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_32)) };
r_74 = { let mut __t = a1; let __v = t_33; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_34 = __f0.clone();
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_34)) };
r_74 = { let mut __t = a1; let __v = t_35; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_36)) };
r_74 = { let mut __t = a1; let __v = t_37; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_38, v_39)) };
r_74 = { let mut __t = a1; let __v = t_40; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_41, v_42)) };
r_74 = { let mut __t = a1; let __v = t_43; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_44)) };
r_74 = { let mut __t = a1; let __v = t_45; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_46 = __f0.clone();
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_46)) };
r_74 = { let mut __t = a1; let __v = t_47; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_48 = __f0.clone();
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_48)) };
r_74 = { let mut __t = a1; let __v = t_49; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
v_53 = __f3.clone();
t_54 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_50, v_51, v_52, v_53)) };
r_74 = { let mut __t = a1; let __v = t_54; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
v_57 = __f2.clone();
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_55, v_56, v_57)) };
r_74 = { let mut __t = a1; let __v = t_58; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_59, v_60, v_61)) };
r_74 = { let mut __t = a1; let __v = t_62; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_63, v_64)) };
r_74 = { let mut __t = a1; let __v = t_65; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_66, v_67)) };
r_74 = { let mut __t = a1; let __v = t_68; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_69, v_70)) };
r_74 = { let mut __t = a1; let __v = t_71; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_72 = __f0.clone();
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

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u(mut a0: Tstrata_kernel_query_plan_QueryPlan, mut a1: Tstd_Map_1853843c, mut a2: u64) -> u64 {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstd_Option_c7491922 = Tstd_Option_c7491922::__nm_zero();
let mut v_4: Tstrata_kernel_query_plan_FieldStats = Tstrata_kernel_query_plan_FieldStats::__nm_zero();
let mut x_5: u64 = 0u64;
let mut x_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut r_8: u64 = 0u64;
let mut x_9: u64 = 0u64;
let mut t_10: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut x_17: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut r_19: u64 = 0u64;
let mut x_20: u64 = 0u64;
let mut x_21: u64 = 0u64;
let mut t_22: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut t_23: Big = Big::default();
let mut x_24: u64 = 0u64;
let mut t_25: u8 = 0u8;
let mut r_26: u64 = 0u64;
let mut x_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut r_29: u64 = 0u64;
let mut x_30: u64 = 0u64;
let mut x_31: u64 = 0u64;
let mut x_32: u64 = 0u64;
let mut t_33: u8 = 0u8;
let mut r_34: u64 = 0u64;
let mut x_35: u64 = 0u64;
let mut x_36: u64 = 0u64;
let mut t_37: u8 = 0u8;
let mut r_38: u64 = 0u64;
let mut x_39: u64 = 0u64;
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut x_43: u64 = 0u64;
let mut t_44: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_45: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_46: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_47: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut t_48: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_49: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_50: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_55: u8 = 0u8;
let mut r_56: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut v_57: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_58: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut x_59: u64 = 0u64;
let mut x_60: u64 = 0u64;
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut v_64: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_65: u64 = 0u64;
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut r_67: u64 = 0u64;
let mut v_68: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_69: u64 = 0u64;
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_74: Arc<Vec<Tstd_Tuple2_41d852a0>> = Arc::new(Vec::new());
let mut t_75: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_76: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut t_77: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_81: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_82: u8 = 0u8;
let mut r_83: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut v_84: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_85: Tstd_Option_d8d9c43b = Tstd_Option_d8d9c43b::__nm_zero();
let mut x_86: u64 = 0u64;
let mut x_87: u64 = 0u64;
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut v_91: Tstd_Tuple2_41d852a0 = Tstd_Tuple2_41d852a0::__nm_zero();
let mut r_92: u64 = 0u64;
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut v_101: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_102: u64 = 0u64;
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut r_106: u64 = 0u64;
let mut r_107: u64 = 0u64;
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut r_109: u64 = 0u64;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_109 = a2;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_2 = v_0.f_0.clone();
t_3 = k_std_map_get_beae0477_u(t_1, a1, t_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c7491922::C0 => {
r_107 = a2;
}
__nm_Tstd_Option_c7491922::C1(__f0) => {
v_4 = __f0.clone();
x_5 = v_4.f_0.clone();
x_6 = v_4.f_2.clone();
t_7 = (((x_5) < (x_6)) as u8);
if (t_7) != 0 {
r_8 = 0u64;
} else {
r_8 = (x_5).wrapping_sub(x_6);
}
x_9 = r_8;
t_10 = v_4.f_3.clone();
t_11 = 0u64;
t_13 = 0u64;
t_14 = (t_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.query_plan.estimate");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_10[__nm_ix(t_13)].clone();
t_16 = t_12.f_1.clone();
t_11 = (t_11).wrapping_add(t_16);
t_13 = (t_13).wrapping_add(1u64);
}
x_17 = t_11;
t_18 = (((x_9) < (x_17)) as u8);
if (t_18) != 0 {
r_19 = 0u64;
} else {
r_19 = (x_9).wrapping_sub(x_17);
}
x_20 = r_19;
x_21 = v_4.f_1.clone();
t_22 = v_4.f_3.clone();
t_23 = __nm_bofu((((t_22.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_23.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_24 = ((__nm_btos(t_23)) as u64);
t_25 = (((x_21) < (x_24)) as u8);
if (t_25) != 0 {
r_26 = 0u64;
} else {
r_26 = (x_21).wrapping_sub(x_24);
}
x_27 = r_26;
t_28 = (((x_27) < (1u64)) as u8);
if (t_28) != 0 {
r_29 = 1u64;
} else {
r_29 = x_27;
}
x_30 = r_29;
x_31 = v_4.f_0.clone();
x_32 = v_4.f_2.clone();
t_33 = (((x_31) < (x_32)) as u8);
if (t_33) != 0 {
r_34 = 0u64;
} else {
r_34 = (x_31).wrapping_sub(x_32);
}
x_35 = r_34;
x_36 = v_4.f_1.clone();
t_37 = (((x_36) < (1u64)) as u8);
if (t_37) != 0 {
r_38 = 1u64;
} else {
r_38 = x_36;
}
x_39 = r_38;
t_40 = __nm_bofu(((x_35) as u128));
t_41 = __nm_bofu(((x_39) as u128));
if (__nm_beq(t_41.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("division by zero")));
} else {
}
t_42 = __nm_bediv(t_40, t_41);
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_42.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_43 = ((__nm_btos(t_42)) as u64);
t_44 = v_0.f_1.clone();
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_45 = __f0.clone();
{ let __nm_s = v_45;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_46 = __f0.clone();
t_47 = v_4.f_3.clone();
t_48 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C0) };
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.query_plan.estimate");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
{ let __nm_s = t_49.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
t_54 = t_50.f_0.clone();
x_55 = k_strata_types_Value_eq_f48447d0_u(t_54, v_46.clone());
if (x_55) != 0 {
r_56 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C1(t_50)) };
} else {
r_56 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C0) };
}
r_58 = r_56;
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
v_57 = __f0.clone();
r_58 = t_49;
}
_ => {
__nm_trap();
}
}
}
t_49 = r_58;
t_51 = (t_51).wrapping_add(1u64);
}
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
x_59 = x_20;
x_60 = x_30;
t_61 = __nm_bofu(((x_59) as u128));
t_62 = __nm_bofu(((x_60) as u128));
if (__nm_beq(t_62.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("division by zero")));
} else {
}
t_63 = __nm_bediv(t_61, t_62);
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_63.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_65 = ((__nm_btos(t_63)) as u64);
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
v_64 = __f0.clone();
r_65 = v_64.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_66 = __f0.clone();
r_67 = x_43;
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
r_67 = x_43;
}
_ => {
__nm_trap();
}
}
}
r_106 = r_67;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_68 = __f0.clone();
t_69 = 0u64;
t_71 = 0u64;
t_72 = (v_68.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.query_plan.estimate");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = v_68[__nm_ix(t_71)].clone();
t_74 = v_4.f_3.clone();
t_75 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C0) };
t_76 = t_75;
t_78 = 0u64;
t_79 = (t_74.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.query_plan.estimate");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = t_74[__nm_ix(t_78)].clone();
{ let __nm_s = t_76.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
t_81 = t_77.f_0.clone();
x_82 = k_strata_types_Value_eq_f48447d0_u(t_81, t_70.clone());
if (x_82) != 0 {
r_83 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C1(t_77)) };
} else {
r_83 = Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C0) };
}
r_85 = r_83;
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
v_84 = __f0.clone();
r_85 = t_76;
}
_ => {
__nm_trap();
}
}
}
t_76 = r_85;
t_78 = (t_78).wrapping_add(1u64);
}
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstd_Option_d8d9c43b::C0 => {
x_86 = x_20;
x_87 = x_30;
t_88 = __nm_bofu(((x_86) as u128));
t_89 = __nm_bofu(((x_87) as u128));
if (__nm_beq(t_89.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("division by zero")));
} else {
}
t_90 = __nm_bediv(t_88, t_89);
if (((__nm_blt(t_90.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_90.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_92 = ((__nm_btos(t_90)) as u64);
}
__nm_Tstd_Option_d8d9c43b::C1(__f0) => {
v_91 = __f0.clone();
r_92 = v_91.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
t_69 = (t_69).wrapping_add(r_92);
t_71 = (t_71).wrapping_add(1u64);
}
r_106 = t_69;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_93 = __f0.clone();
t_94 = __nm_bofu(((x_43) as u128));
t_95 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_96 = Big::S(4i64);
if (__nm_beq(t_96.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("division by zero")));
} else {
}
t_97 = __nm_bediv(t_95, t_96);
t_98 = __nm_bmul(t_94, t_97);
t_99 = __nm_blit("18446744073709551615");
t_100 = k_std_int_min_dc475d91_u(t_98, t_99);
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_100.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_106 = ((__nm_btos(t_100)) as u64);
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_101 = __f0.clone();
t_102 = v_4.f_0.clone();
t_103 = __nm_bofu(((t_102) as u128));
t_104 = Big::S(3i64);
if (__nm_beq(t_104.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("division by zero")));
} else {
}
t_105 = __nm_bediv(t_103, t_104);
if (((__nm_blt(t_105.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_105.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_106 = ((__nm_btos(t_105)) as u64);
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
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_108 = __f0.clone();
r_109 = a2;
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

pub fn k_strata_kernel_query_plan_exactly_bd4f468e(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_eb5678cb {
let mut t_0: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_1: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
t_0 = Tstrata_types_IndexBound { f_0: a0.clone(), f_1: 1u8 };
t_1 = Tstrata_types_IndexBound { f_0: a0, f_1: 1u8 };
return Tstd_Tuple2_eb5678cb { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_fetch_c93eca5f_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_StateNeed) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_11: u32 = 0u32;
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_14: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_17: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_18: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_19: u8 = 0u8;
let mut v_20: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_21: u32 = 0u32;
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_24: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_25: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: u8 = 0u8;
let mut v_32: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_33: u32 = 0u32;
let mut t_34: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_36: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_37: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_38: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_0, a1.clone());
if (t_1) != 0 {
t_2 = a0.f_0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
r_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_8 = __f0.clone();
r_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_14 = __f0.clone();
r_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
v_18 = __f3.clone();
v_19 = __f4.clone();
v_20 = __f5.clone();
v_21 = __f6.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = t_2.f_7.clone();
t_24 = k_std_map_get_c0f25c9a_u(t_22, t_23, v_15);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_26 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_25 = __f0.clone();
r_26 = k_std_map_values_f3310c06(v_25);
}
_ => {
__nm_trap();
}
}
}
r_40 = k_strata_kernel_query_plan_index_page_b3ecd293_u(r_26, v_16, v_17, v_18, v_19, v_20, v_21);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
v_30 = __f3.clone();
v_31 = __f4.clone();
v_32 = __f5.clone();
v_33 = __f6.clone();
t_34 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_35 = t_2.f_7.clone();
t_36 = k_std_map_get_c0f25c9a_u(t_34, t_35, v_27);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_38 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_37 = __f0.clone();
r_38 = k_std_map_values_f3310c06(v_37);
}
_ => {
__nm_trap();
}
}
}
r_40 = k_strata_kernel_query_plan_pair_page_4a1187d5_u(r_38, v_28, v_29, v_30, v_31, v_32, v_33);
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_39 = __f0.clone();
r_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
_ => {
__nm_trap();
}
}
}
r_42 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(r_40)) };
} else {
t_41 = k_strata_kernel_rules_insufficient_f1fa08ec(a1);
r_42 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_41)) };
}
return r_42;
}

pub fn k_strata_kernel_query_plan_field_of_55b3a04b(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C4 => {
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_16 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_17 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_18 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_23 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_24 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_25 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_42 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_CmpOp {
let mut r_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) };
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_7: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_66 = a1;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_66 = a1;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_66 = k_std_set_insert_9d1a40e7_u(t_6, a1, v_4);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_7 = __f0.clone();
r_66 = a1;
}
__nm_Tstrata_types_Expr::C4 => {
r_66 = a1;
}
__nm_Tstrata_types_Expr::C5 => {
r_66 = a1;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_8 = __f0.clone();
r_66 = a1;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_9 = __f0.clone();
tcp_a0 = v_9;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_10 = __f0.clone();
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
v_16 = __f0.clone();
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
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
x_25 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_23, a1);
tcp_a0 = v_24;
tcp_a1 = x_25;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
x_28 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_26, a1);
tcp_a0 = v_27;
tcp_a1 = x_28;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_29 = __f0.clone();
tcp_a0 = v_29;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_30 = __f0.clone();
tcp_a0 = v_30;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_31 = __f0.clone();
tcp_a0 = v_31;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
x_34 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_32, a1);
tcp_a0 = v_33;
tcp_a1 = x_34;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
x_37 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_35, a1);
tcp_a0 = v_36;
tcp_a1 = x_37;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_38 = __f0.clone();
tcp_a0 = v_38;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_39 = __f0.clone();
tcp_a0 = v_39;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_40 = __f0.clone();
tcp_a0 = v_40;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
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
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
x_51 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_48, a1);
x_52 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_49, x_51);
tcp_a0 = v_50;
tcp_a1 = x_52;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
x_56 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_54, a1);
tcp_a0 = v_55;
tcp_a1 = x_56;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
x_59 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_57, a1);
tcp_a0 = v_58;
tcp_a1 = x_59;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
tcp_a0 = v_61;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
x_64 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(v_62, a1);
tcp_a0 = v_63;
tcp_a1 = x_64;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_65 = __f0.clone();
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
let mut t_2: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_4: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_c9bbe0e9| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>);
let mut t_17: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut t_18: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
let mut t_20: Tstd_Map_1853843c = Tstd_Map_1853843c::__nm_zero();
let mut r_21: Tstrata_kernel_query_plan_TypeStats = Tstrata_kernel_query_plan_TypeStats::__nm_zero();
x_0 = a1.f_1.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = a0.f_1.clone();
t_3 = k_std_map_get_72d7be2b_u(t_1, t_2, x_0);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_4 = k_std_map_empty_c746780d();
r_21 = Tstrata_kernel_query_plan_TypeStats { f_0: 0u64, f_1: t_4 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
t_6 = a2.f_0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = { let __c0 = v_5; (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> u8 { k_strata_kernel_query_plan_for_query_ada696e4_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> u8>) };
t_17 = a2.f_1.clone();
t_18 = k_std_map_entries_192c32de(t_17);
t_19 = k_std_array_filter_59a5e8fa_u(t_16, t_18);
t_20 = k_std_map_of_entries_b7e26fff_u(t_7, t_19);
r_21 = Tstrata_kernel_query_plan_TypeStats { f_0: t_6, f_1: t_20 };
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_query_plan_for_query_ada696e4_u_l_8(mut cp_9: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Tuple2_c9bbe0e9) -> u8 {
let mut t_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_13: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut r_15: u8 = 0u8;
t_10 = a0.f_0.clone();
t_11 = t_10.f_0.clone();
t_12 = k_strata_kernel_query_plan_indexable_e8945287_u(cp_9, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_13 = __f0.clone();
r_15 = 1u8;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_14 = __f0.clone();
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_15;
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
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_1 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
__nm_Tstd_Ordering::C1 => {
r_1 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_1 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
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

pub fn k_strata_kernel_query_plan_index_need_2cca5f07_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstrata_types_IndexBound, mut a3: Tstrata_types_IndexBound, mut a4: Tstd_Option_7793767e) -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u32 = 0u32;
let mut v_6: u8 = 0u8;
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u32 = 0u32;
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: u8 = 0u8;
let mut t_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: u32 = 0u32;
let mut r_18: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_0 = a1.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_1 = a0.f_1.clone();
t_2 = a1.f_0.clone();
t_3 = a1.f_2.clone();
t_4 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(t_3);
t_5 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_18 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(t_1, t_2, a2, a3, t_4, a4, t_5)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_6 = __f0.clone();
t_7 = a0.f_1.clone();
t_8 = a1.f_0.clone();
t_9 = a1.f_2.clone();
t_10 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(t_9);
t_11 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_18 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(t_7, t_8, a2, a3, t_10, a4, t_11)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = a0.f_1.clone();
t_15 = a1.f_0.clone();
t_16 = a2.f_0.clone();
t_17 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
r_18 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C7(t_14, t_15, t_16, v_12, v_13, a4, t_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId, mut a2: Tstrata_types_IndexBound, mut a3: Tstrata_types_IndexBound, mut a4: u8, mut a5: Tstd_Option_7793767e, mut a6: u32) -> Arc<Vec<Tstrata_types_Record>> {
let mut t_14: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_28: Tstd_Set_c175244e = Tstd_Set_c175244e::__nm_zero();
let mut x_29: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
t_14 = { let __c0 = a1.clone(); let __c1 = a2; let __c2 = a3; let __c3 = a5; let __c4 = a4; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_15 = k_std_array_filter_7cea53a3_u(t_14, a0);
t_27 = { let __c0 = a1; let __c1 = a4; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_16(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_28 = k_std_set_of_array_72b533e0_u(t_27, x_15);
x_29 = k_std_set_elements_fa4cca79(t_28);
t_30 = Big::S(0i64);
t_31 = __nm_bofu(((a6) as u128));
t_32 = __nm_bofu((((x_29.len() as u64)) as u128));
t_33 = k_std_int_min_dc475d91_u(t_31, t_32);
t_34 = __nm_bofu((((x_29.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), t_30.clone())) | (__nm_blt(__nm_bsub(t_34.clone(), t_30.clone()), t_33.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.index_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
return __nm_arr_slice("strata.kernel.query_plan.index_page", x_29, ((__nm_btos(t_30)) as u64), ((__nm_btos(t_33)) as u64));
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(mut cp_1: Tstrata_types_FieldId, mut cp_4: Tstrata_types_IndexBound, mut cp_5: Tstrata_types_IndexBound, mut cp_7: Tstd_Option_7793767e, mut cp_10: u8, mut a0: Tstrata_types_Record) -> u8 {
let mut x_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut v_8: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
x_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), cp_1);
t_3 = k_strata_kernel_query_plan_scalar_669f4979(x_2.clone());
if (t_3) != 0 {
t_6 = k_strata_kernel_query_plan_within_a5d8d58c_u(x_2.clone(), cp_4, cp_5);
if (t_6) != 0 {
{ let __nm_s = cp_7;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_8 = __f0.clone();
t_9 = a0.f_0.clone();
r_11 = k_strata_kernel_query_plan_is_after_e127fd68_u(x_2, t_9, v_8, cp_10);
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
r_13 = r_12;
} else {
r_13 = 0u8;
}
return r_13;
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_16(mut cp_25: Tstrata_types_FieldId, mut cp_26: u8, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_25; let __c2 = cp_26; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_17(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_17(mut cp_18: Tstrata_types_Record, mut cp_19: Tstrata_types_FieldId, mut cp_24: u8, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_23: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_20 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_18.clone(), cp_19.clone());
t_21 = cp_18.f_0.clone();
t_22 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), cp_19);
t_23 = a0.f_0.clone();
return k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_20, t_21, t_22, t_23, cp_24);
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<str>) -> Tstrata_types_Result_567d44e7 {
let mut x_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u32 = 0u32;
let mut t_9: u8 = 0u8;
let mut t_17: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut x_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_36: u64 = 0u64;
let mut v_37: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_38: u8 = 0u8;
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut r_41: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_45: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_48: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
x_0 = k_std_str_starts_with_27c40306_u(a1.clone(), Arc::<str>::from("$"));
if (x_0) != 0 {
t_1 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is a system attribute, which the record index does not hold")));
r_48 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_1)) };
} else {
x_2 = k_std_str_char_len_96e96389(a1.clone());
t_3 = Big::S(1i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_20 = 0u8;
} else {
t_5 = Big::S(64i64);
t_6 = __nm_blt(t_5, x_2);
if (t_6) != 0 {
r_19 = 0u8;
} else {
t_7 = Big::S(0i64);
t_8 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_7);
t_9 = k_std_char_is_ascii_lower_bf9a6c9e(t_8);
if (t_9) != 0 {
t_17 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_query_plan_indexable_e8945287_u_l_10(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_18 = k_std_str_all_chars_2cab6ee1_u(a1.clone(), t_17);
} else {
r_18 = 0u8;
}
r_19 = r_18;
}
r_20 = r_19;
}
if (r_20) != 0 {
x_21 = Tstrata_types_FieldId { f_0: a1.clone() };
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = a0.f_2.clone();
x_24 = k_std_map_get_57f6cd71_u(t_22, t_23, x_21.clone());
{ let __nm_s = x_24;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_25 = a0.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from(" is not a field of ")), &*(t_26));
t_28 = __nm_cat(&*(a1), &*(t_27));
r_45 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_28)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_29 = __f0.clone();
t_30 = v_29.f_6.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_31 = v_29.f_2.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_34 = __f0.clone();
r_38 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_38 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_38) != 0 {
t_39 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is a list field, whose index holds its items, not its value")));
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_39)) };
} else {
t_40 = Tstd_Tuple2_0a298ea2 { f_0: x_21, f_1: v_29 };
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C0(t_40)) };
}
r_44 = r_41;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_42 = __f0.clone();
t_43 = __nm_cat(&*(a1), &*(Arc::<str>::from(" has a read condition, and candidates taken from its index would show through the order and the page boundaries what a reader may not read")));
r_44 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_43)) };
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
r_47 = r_45;
} else {
t_46 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not a field name")));
r_47 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_46)) };
}
r_48 = r_47;
}
return r_48;
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_l_10(mut a0: u32) -> u8 {
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_11) != 0 {
r_16 = 1u8;
} else {
t_12 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_12) != 0 {
r_15 = 1u8;
} else {
t_13 = k_std_char_code_b1b749bb(a0);
t_14 = Big::S(95i64);
r_15 = __nm_beq(t_13, t_14);
}
r_16 = r_15;
}
return r_16;
}

pub fn k_strata_kernel_query_plan_is_after_e127fd68_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_RecordId, mut a2: Tstrata_types_IndexPosition, mut a3: u8) -> u8 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = a2.f_0.clone();
t_1 = a2.f_1.clone();
x_2 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(a0, a1, t_0, t_1, a3);
t_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
return k_std_Ordering_eq_f93106f1_u(x_2, t_3);
}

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
r_35 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
} else {
t_17 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_list_streams_b3851882_l_15(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_18 = k_std_array_filter_f017a75d_u(t_17, a0);
t_19 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_20 = k_std_set_of_array_d383da05_u(t_19, x_18);
x_21 = k_std_set_size_94ca06e5(x_20.clone());
t_22 = Big::S(0i64);
t_23 = __nm_beq(x_21.clone(), t_22);
if (t_23) != 0 {
r_34 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
} else {
t_24 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_25 = __nm_blt(t_24, x_21);
if (t_25) != 0 {
r_33 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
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

pub fn k_strata_kernel_query_plan_list_streams_b3851882_l_0(mut a0: Tstrata_types_Value) -> u8 {
let mut v_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut t_4: u8 = 0u8;
let mut v_5: Arc<str> = Arc::<str>::from("");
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
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_14: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_15: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_20: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_52: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_query_plan_scalar_669f4979(v_0.clone());
if (t_1) != 0 {
t_2 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(v_0)) };
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_2)) };
} else {
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
r_52 = r_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a1.f_3.clone();
t_12 = k_std_set_has_d3ea80de_u(t_10, t_11, v_9.clone());
if (t_12) != 0 {
t_13 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C1(v_9)) };
r_14 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_13)) };
} else {
r_14 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
r_52 = r_14;
}
__nm_Tstrata_types_Expr::C4 => {
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
t_15 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C2) };
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_15)) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_16 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_17 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_18 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_19 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_25 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_26 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_27 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_32 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_33 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_34 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
v_38 = __f3.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_51 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_52;
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u(mut a0: Tstrata_kernel_query_plan_Operand, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_12: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_13: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_14: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_0 = __f0.clone();
r_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_ede6dc89_u(t_2, a1, v_1);
{ let __nm_s = x_3;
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
r_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_5)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_661ee55f::C0 => {
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_661ee55f::C1(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = v_6;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_12 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_12 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_10)) };
r_12 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_11)) };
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
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_query_plan_order_value_711cfc0d_u(mut a0: Tstrata_types_Record, mut a1: Arc<str>) -> Tstrata_types_Value {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_3: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
t_1 = k_strata_kernel_expr_attribute_c35d369f_u(t_0, a1);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_2 = __f0.clone();
r_4 = v_2;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_6: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_18: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_19: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
t_1 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$updated_at")));
t_2 = ((t_0) | (t_1));
if (t_2) != 0 {
r_19 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_3 = k_std_str_starts_with_27c40306_u(a1.clone(), Arc::<str>::from("$"));
if (t_3) != 0 {
t_4 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is a system attribute the pair index does not order by (it orders by $created_at, $updated_at and integer and time fields)")));
r_18 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_4)) };
} else {
t_5 = k_strata_kernel_query_plan_indexable_e8945287_u(a0, a1.clone());
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_1.clone();
t_8 = t_7.f_2.clone();
t_9 = k_strata_kernel_query_plan_rangeable_fa804c60(t_8);
if (t_9) != 0 {
r_15 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_10 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" bytes has no key, and references and truth values have no order)")));
t_13 = __nm_cat(&*(Arc::<str>::from(" is not an integer or time field, and the pair index orders only integers and times (text longer than ")), &*(t_12));
t_14 = __nm_cat(&*(a1), &*(t_13));
r_15 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_14)) };
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstd_Option_e029f5cd) -> Tstrata_types_Result_3de91a2c {
let mut t_0: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_1: u32 = 0u32;
let mut r_2: u32 = 0u32;
let mut v_3: u32 = 0u32;
let mut r_4: u32 = 0u32;
let mut x_5: u32 = 0u32;
let mut x_6: u32 = 0u32;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Big = Big::default();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut r_25: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_0 = a0.f_5.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_2 = k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(0u8);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
r_4 = r_2;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_3 = __f0.clone();
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
x_6 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_7 = (((x_5) == (0u32)) as u8);
if (t_7) != 0 {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_9 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_10 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_11 = Tstrata_types_DomainError { f_0: t_8, f_1: Arc::<str>::from("a page size is at least 1"), f_2: t_9, f_3: t_10 };
r_25 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_11)) };
} else {
t_12 = (((x_5) > (x_6)) as u8);
if (t_12) != 0 {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_14 = __nm_bofu(((x_5) as u128));
t_15 = __nm_bdec(t_14);
t_16 = __nm_bofu(((x_6) as u128));
t_17 = __nm_bdec(t_16);
t_18 = __nm_cat(&*(Arc::<str>::from(" is more than the maximum of ")), &*(t_17));
t_19 = __nm_cat(&*(t_15), &*(t_18));
t_20 = __nm_cat(&*(Arc::<str>::from("a page size of ")), &*(t_19));
t_21 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_22 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_23 = Tstrata_types_DomainError { f_0: t_13, f_1: t_20, f_2: t_21, f_3: t_22 };
r_24 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_23)) };
} else {
r_24 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C0(x_5)) };
}
r_25 = r_24;
}
return r_25;
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId, mut a2: Tstrata_types_Value, mut a3: Arc<str>, mut a4: u8, mut a5: Tstd_Option_7793767e, mut a6: u32) -> Arc<Vec<Tstrata_types_Record>> {
let mut t_0: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_6: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstd_Tuple2_441a7394 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394>);
let mut t_11: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut x_15: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_441a7394| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8>);
let mut x_25: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_37: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_441a7394| -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>>);
let mut t_38: Tstd_Set_e8c88a55 = Tstd_Set_e8c88a55::__nm_zero();
let mut x_39: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Arc<Vec<Tstd_Tuple2_441a7394>> = Arc::new(Vec::new());
let mut t_47: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_441a7394| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>);
let mut t_48: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut r_52: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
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
t_24 = { let __c0 = a5; let __c1 = a4; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> u8 { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_16(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8>) };
x_25 = k_std_array_filter_0e60150a_u(t_24, x_15);
t_37 = { let __c0 = a4; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>>) };
t_38 = k_std_set_of_array_ba78f77f_u(t_37, x_25);
x_39 = k_std_set_elements_44831743(t_38);
t_40 = Big::S(0i64);
t_41 = __nm_bofu(((a6) as u128));
t_42 = __nm_bofu((((x_39.len() as u64)) as u128));
t_43 = k_std_int_min_dc475d91_u(t_41, t_42);
t_44 = __nm_bofu((((x_39.len() as u64)) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_40.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_40.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.pair_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_45 = __nm_arr_slice("strata.kernel.query_plan.pair_page", x_39, ((__nm_btos(t_40)) as u64), ((__nm_btos(t_43)) as u64));
t_47 = { (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Tstrata_types_Record { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_46(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>) };
t_48 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.query_plan.pair_page");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
{ let __v = (&*(t_47.clone()))(t_45[__nm_ix(t_49)].clone()); __nm_push("strata.kernel.query_plan.pair_page", &mut t_48, __v); }
t_49 = (t_49).wrapping_add(1u64);
}
r_52 = t_48;
} else {
r_52 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
return r_52;
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_1(mut cp_2: Tstrata_types_FieldId, mut cp_4: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_2);
return k_strata_types_Value_eq_f48447d0_u(t_3, cp_4);
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_16(mut cp_18: Tstd_Option_7793767e, mut cp_22: u8, mut a0: Tstd_Tuple2_441a7394) -> u8 {
let mut t_17: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_19: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_23: u8 = 0u8;
t_17 = a0.f_1.clone();
{ let __nm_s = cp_18;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_23 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_19 = __f0.clone();
t_20 = a0.f_0.clone();
t_21 = t_17.f_0.clone();
r_23 = k_strata_kernel_query_plan_is_after_e127fd68_u(t_20, t_21, v_19, cp_22);
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_26(mut cp_36: u8, mut a0: Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_36; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Tstd_Ordering { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_27(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_27(mut cp_28: Tstd_Tuple2_441a7394, mut cp_35: u8, mut a0: Tstd_Tuple2_441a7394) -> Tstd_Ordering {
let mut t_29: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_33: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_29 = cp_28.f_1.clone();
t_30 = a0.f_1.clone();
t_31 = cp_28.f_0.clone();
t_32 = t_29.f_0.clone();
t_33 = a0.f_0.clone();
t_34 = t_30.f_0.clone();
return k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_31, t_32, t_33, t_34, cp_35);
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_46(mut a0: Tstd_Tuple2_441a7394) -> Tstrata_types_Record {
return a0.f_1.clone();
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_7(mut cp_8: Arc<str>, mut a0: Tstrata_types_Record) -> Tstd_Tuple2_441a7394 {
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_9 = k_strata_kernel_query_plan_order_value_711cfc0d_u(a0.clone(), cp_8);
return Tstd_Tuple2_441a7394 { f_0: t_9, f_1: a0 };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut a2: Tstrata_types_OrderKey) -> Tstrata_types_Result_e4ffcd7d {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_2: u8 = 0u8;
let mut t_3: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_6: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_7: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_16: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_19: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_25: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_26: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_40: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_41: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_42: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_43: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_44: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_45: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_46: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_47: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_48: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_49: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_50: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_59: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_60: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_63: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_64: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: u8 = 0u8;
let mut t_67: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_68: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_69: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut r_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_83: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_84: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_85: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_86: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_87: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_88: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_89: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_90: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_91: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut r_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_98: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut r_104: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
t_0 = a2.f_0.clone();
t_1 = k_strata_kernel_query_plan_orderable_1ea09936_u(a0.clone(), t_0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_2 = __f0.clone();
t_3 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_5 = Tstd_Tuple2_e4792496 { f_0: t_3, f_1: t_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (a1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = a1[__nm_ix(t_8)].clone();
t_11 = t_6.f_0.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_12 = t_7.f_0.clone();
t_13 = a2.f_0.clone();
t_14 = __nm_seq(&*(t_12), &*(t_13));
if (t_14) != 0 {
r_45 = t_6;
} else {
t_15 = t_7.f_1.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_16 = __f0.clone();
t_17 = t_7.f_0.clone();
t_18 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_0.clone();
t_21 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_16)) };
t_22 = a2.f_0.clone();
t_23 = a2.f_1.clone();
t_24 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(t_22, t_23)) };
t_25 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_20, f_1: t_21, f_2: t_24 };
t_26 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_25)) };
t_27 = t_6.f_1.clone();
r_40 = Tstd_Tuple2_e4792496 { f_0: t_26, f_1: t_27 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_28 = __f0.clone();
t_29 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_30 = t_6.f_1.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_31 = t_7.f_0.clone();
t_32 = a2.f_0.clone();
t_33 = __nm_cat(&*(Arc::<str>::from(") cannot serve it: ")), &*(v_28));
t_34 = __nm_cat(&*(t_32), &*(t_33));
t_35 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_34));
t_36 = __nm_cat(&*(t_31), &*(t_35));
t_37 = __nm_cat(&*(Arc::<str>::from("the pair index (")), &*(t_36));
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_38 = __f0.clone();
r_39 = t_6.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_40 = Tstd_Tuple2_e4792496 { f_0: t_29, f_1: r_39 };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_40;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_41 = __f0.clone();
r_44 = t_6;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_44 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
r_47 = r_45;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_46 = __f0.clone();
r_47 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_47;
t_8 = (t_8).wrapping_add(1u64);
}
x_48 = t_6;
t_49 = x_48;
t_51 = 0u64;
t_52 = (a1.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = a1[__nm_ix(t_51)].clone();
t_54 = t_49.f_0.clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_55 = t_50.f_0.clone();
t_56 = a2.f_0.clone();
t_57 = __nm_seq(&*(t_55), &*(t_56));
if (t_57) != 0 {
r_87 = t_49;
} else {
t_58 = t_50.f_1.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_59 = __f0.clone();
r_86 = t_49;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_60 = __f0.clone();
t_61 = t_50.f_0.clone();
t_62 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_61);
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_63 = __f0.clone();
t_64 = v_63.f_0.clone();
t_65 = a2.f_0.clone();
t_66 = a2.f_1.clone();
t_67 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(t_65, t_66)) };
t_68 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_64, f_1: v_60, f_2: t_67 };
t_69 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_68)) };
t_70 = t_49.f_1.clone();
r_83 = Tstd_Tuple2_e4792496 { f_0: t_69, f_1: t_70 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_71 = __f0.clone();
t_72 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_73 = t_49.f_1.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_74 = t_50.f_0.clone();
t_75 = a2.f_0.clone();
t_76 = __nm_cat(&*(Arc::<str>::from(") cannot serve it: ")), &*(v_71));
t_77 = __nm_cat(&*(t_75), &*(t_76));
t_78 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_77));
t_79 = __nm_cat(&*(t_74), &*(t_78));
t_80 = __nm_cat(&*(Arc::<str>::from("the pair index (")), &*(t_79));
r_82 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_80)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_81 = __f0.clone();
r_82 = t_49.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_83 = Tstd_Tuple2_e4792496 { f_0: t_72, f_1: r_82 };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_83;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_86 = t_49;
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
r_89 = r_87;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_88 = __f0.clone();
r_89 = t_49;
}
_ => {
__nm_trap();
}
}
}
t_49 = r_89;
t_51 = (t_51).wrapping_add(1u64);
}
x_90 = t_49;
t_91 = x_90.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_92 = x_90.f_1.clone();
{ let __nm_s = t_92;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_93 = a2.f_0.clone();
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(") would serve.")));
r_96 = __nm_cat(&*(Arc::<str>::from("its filter has no condition `field == value` or `field in list` at its top level on another field, which a pair index (field, ")), &*(t_94));
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_95 = __f0.clone();
r_96 = v_95;
}
_ => {
__nm_trap();
}
}
}
r_98 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(r_96)) };
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_97 = __f0.clone();
r_98 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_99 = __f0.clone();
t_100 = a2.f_0.clone();
t_101 = __nm_cat(&*(Arc::<str>::from(") serves it: ")), &*(v_99));
t_102 = __nm_cat(&*(t_100), &*(t_101));
t_103 = __nm_cat(&*(Arc::<str>::from("no pair index (field, ")), &*(t_102));
r_104 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
return r_104;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut r_16: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut x_17: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut t_18: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_19: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_28: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_42: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_43: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_45: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_48: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_49: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_54: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_55: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_58: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_60: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_61: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_62: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_63: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_64: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_65: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut r_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_71: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_72: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_73: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_74: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_75: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_76: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_77: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_78: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_79: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_80: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_85: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_86: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_87: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_90: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_92: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_93: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_94: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_95: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_96: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_99: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_102: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_103: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_104: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_105: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_106: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_107: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_108: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_109: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Arc<str> = Arc::<str>::from("");
let mut v_113: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_114: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_115: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: u8 = 0u8;
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_120: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_123: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: u8 = 0u8;
let mut t_130: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut r_131: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut x_132: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_133: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_134: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_135: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u64 = 0u64;
let mut v_139: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_140: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_141: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_142: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_143: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_144: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_145: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_146: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_147: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_148: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_149: u64 = 0u64;
let mut t_150: u64 = 0u64;
let mut v_152: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_153: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_154: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_155: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_156: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut v_157: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut r_158: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_159: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_161: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_162: u64 = 0u64;
let mut t_163: u64 = 0u64;
let mut v_165: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_166: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_167: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_168: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_169: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut r_170: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut x_171: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: u8 = 0u8;
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_182: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_189: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_190: u8 = 0u8;
let mut t_191: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_192: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_193: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_194: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut r_195: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_196: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_197: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_198: u8 = 0u8;
let mut t_199: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_200: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_201: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_202: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_203: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_204: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_205: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_206: u8 = 0u8;
let mut t_207: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_208: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_209: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_210: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut r_216: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut x_217: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_218: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_221: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut r_225: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_226: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_227: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_228: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_229: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_230: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_231: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
t_0 = a1.f_4.clone();
x_1 = __nm_bofu((((t_0.len() as u64)) as u128));
t_2 = Big::S(1i64);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
r_231 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::<str>::from("it orders by more than one key, and an index serves an order by one field or by the record id"))) };
} else {
t_4 = Big::S(0i64);
t_5 = __nm_beq(x_1, t_4);
if (t_5) != 0 {
r_16 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) };
} else {
t_6 = a1.f_4.clone();
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((t_6.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_query", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_9 = t_6[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
t_10 = x_9.f_0.clone();
t_11 = __nm_seq(&*(t_10), &*(Arc::<str>::from("$id")));
t_12 = x_9.f_1.clone();
t_13 = ((t_12) ^ (1u8));
t_14 = ((t_11) & (t_13));
if (t_14) != 0 {
r_15 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) };
} else {
r_15 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C1(x_9)) };
}
r_16 = r_15;
}
x_17 = r_16;
t_18 = a1.f_2.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstd_Option_b0897ed0::C0 => {
r_23 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) };
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("it has no filter and orders by ")), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(": a record without a value of the field takes part in the order, and the index holds no entry for a missing value")));
r_23 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_22)) };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_23;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = a0.f_1.clone();
t_27 = a1.f_1.clone();
x_28 = k_std_map_get_72d7be2b_u(t_25, t_26, t_27);
{ let __nm_s = x_28;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_29 = a1.f_1.clone();
t_30 = t_29.f_0.clone();
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(" is not an object type")));
r_229 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_31)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_32 = __f0.clone();
t_33 = Arc::new(Vec::<Tstrata_types_Expr>::new());
x_34 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_24, t_33);
t_35 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_36 = t_35;
t_38 = 0u64;
t_39 = (x_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = x_34[__nm_ix(t_38)].clone();
t_41 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_37, a1.clone());
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_51a4190c::C0 => {
r_43 = t_36;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_42 = __f0.clone();
r_43 = { let mut __t = t_36; let __v = v_42; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_36 = r_43;
t_38 = (t_38).wrapping_add(1u64);
}
x_44 = t_36;
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstd_Option_b0897ed0::C0 => {
t_45 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_47 = Tstd_Tuple2_1aab4c24 { f_0: t_45, f_1: t_46 };
t_48 = t_47;
t_50 = 0u64;
t_51 = (x_44.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = x_44[__nm_ix(t_50)].clone();
t_53 = t_49.f_1.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_54 = __f0.clone();
t_55 = t_48.f_0.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_56 = t_49.f_0.clone();
t_57 = k_strata_kernel_query_plan_indexable_e8945287_u(v_32.clone(), t_56);
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_0.clone();
t_60 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_54)) };
t_61 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
t_62 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_59, f_1: t_60, f_2: t_61 };
t_63 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_62)) };
t_64 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_63)) };
t_65 = t_48.f_1.clone();
r_71 = Tstd_Tuple2_1aab4c24 { f_0: t_64, f_1: t_65 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_66 = __f0.clone();
t_67 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_68 = t_48.f_1.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_70 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_66)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0.clone();
r_70 = t_48.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_71 = Tstd_Tuple2_1aab4c24 { f_0: t_67, f_1: r_70 };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_72 = __f0.clone();
r_73 = t_48;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_73;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_74 = __f0.clone();
r_77 = t_48;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_77 = t_48;
}
_ => {
__nm_trap();
}
}
}
t_48 = r_77;
t_50 = (t_50).wrapping_add(1u64);
}
x_78 = t_48;
t_79 = x_78;
t_81 = 0u64;
t_82 = (x_44.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = x_44[__nm_ix(t_81)].clone();
t_84 = t_80.f_1.clone();
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_85 = __f0.clone();
r_107 = t_79;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_86 = __f0.clone();
t_87 = t_79.f_0.clone();
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_88 = t_80.f_0.clone();
t_89 = k_strata_kernel_query_plan_indexable_e8945287_u(v_32.clone(), t_88);
{ let __nm_s = t_89;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_90 = __f0.clone();
t_91 = v_90.f_0.clone();
t_92 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
t_93 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_91, f_1: v_86, f_2: t_92 };
t_94 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_93)) };
t_95 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_94)) };
t_96 = t_79.f_1.clone();
r_102 = Tstd_Tuple2_1aab4c24 { f_0: t_95, f_1: t_96 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_97 = __f0.clone();
t_98 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_99 = t_79.f_1.clone();
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_97)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_100 = __f0.clone();
r_101 = t_79.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_102 = Tstd_Tuple2_1aab4c24 { f_0: t_98, f_1: r_101 };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_103 = __f0.clone();
r_104 = t_79;
}
_ => {
__nm_trap();
}
}
}
r_107 = r_104;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_107 = t_79;
}
_ => {
__nm_trap();
}
}
}
t_79 = r_107;
t_81 = (t_81).wrapping_add(1u64);
}
x_108 = t_79;
t_109 = x_108.f_0.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_110 = x_108.f_1.clone();
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_112 = Arc::<str>::from("its filter has no condition `field == value` or `field in list` at its top level, which is what an index serves in record id order");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_111 = __f0.clone();
r_112 = v_111;
}
_ => {
__nm_trap();
}
}
}
r_114 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(r_112)) };
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_113 = __f0.clone();
r_114 = v_113;
}
_ => {
__nm_trap();
}
}
}
r_228 = r_114;
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_115 = __f0.clone();
t_116 = v_115.f_0.clone();
t_117 = __nm_seq(&*(t_116), &*(Arc::<str>::from("$id")));
if (t_117) != 0 {
r_227 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::<str>::from("it orders by the record id descending, and an index serves the id ascending"))) };
} else {
t_118 = v_115.f_0.clone();
t_119 = k_strata_kernel_query_plan_indexable_e8945287_u(v_32.clone(), t_118);
{ let __nm_s = t_119;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_120 = __f0.clone();
t_121 = Arc::new(Vec::<Tstrata_kernel_query_plan_Atom>::new());
t_122 = t_121;
t_124 = 0u64;
t_125 = (x_44.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_44[__nm_ix(t_124)].clone();
t_127 = t_123.f_0.clone();
t_128 = v_115.f_0.clone();
t_129 = __nm_seq(&*(t_127), &*(t_128));
if (t_129) != 0 {
t_130 = t_123.f_1.clone();
r_131 = { let mut __t = t_122; let __v = t_130; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
} else {
r_131 = t_122;
}
t_122 = r_131;
t_124 = (t_124).wrapping_add(1u64);
}
x_132 = t_122;
t_133 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
t_134 = t_133;
t_136 = 0u64;
t_137 = (x_132.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = x_132[__nm_ix(t_136)].clone();
{ let __nm_s = t_134.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_139 = __f0.clone();
r_143 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(v_139)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_140 = __f0.clone();
r_143 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_143 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_143;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_144 = __f0.clone();
r_145 = t_134;
}
_ => {
__nm_trap();
}
}
}
t_134 = r_145;
t_136 = (t_136).wrapping_add(1u64);
}
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
t_146 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
t_147 = t_146;
t_149 = 0u64;
t_150 = (x_132.len() as u64);
'l_L_151: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_149) >= (t_150)) as u8)) != 0 {
break 'l_L_151;
} else {
}
t_148 = x_132[__nm_ix(t_149)].clone();
{ let __nm_s = t_147.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_152 = __f0.clone();
r_156 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_153 = __f0.clone();
r_156 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C1(v_153)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
r_156 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_157 = __f0.clone();
r_158 = t_147;
}
_ => {
__nm_trap();
}
}
}
t_147 = r_158;
t_149 = (t_149).wrapping_add(1u64);
}
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
t_159 = Arc::new(Vec::<Tstd_Tuple2_3e60253a>::new());
t_160 = t_159;
t_162 = 0u64;
t_163 = (x_132.len() as u64);
'l_L_164: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_162) >= (t_163)) as u8)) != 0 {
break 'l_L_164;
} else {
}
t_161 = x_132[__nm_ix(t_162)].clone();
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_165 = __f0.clone();
r_170 = t_160;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_166 = __f0.clone();
r_170 = t_160;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
t_169 = Tstd_Tuple2_3e60253a { f_0: v_167, f_1: v_168 };
r_170 = { let mut __t = t_160; let __v = t_169; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_160 = r_170;
t_162 = (t_162).wrapping_add(1u64);
}
x_171 = t_160;
t_172 = __nm_bofu((((x_171.len() as u64)) as u128));
t_173 = Big::S(0i64);
t_174 = __nm_beq(t_172, t_173);
if (t_174) != 0 {
t_175 = v_115.f_0.clone();
t_176 = __nm_cat(&*(Arc::<str>::from("it orders by ")), &*(t_175));
t_177 = __nm_cat(&*(t_176), &*(Arc::<str>::from(", but its filter has no condition on ")));
t_178 = v_115.f_0.clone();
t_179 = __nm_cat(&*(t_177), &*(t_178));
t_180 = __nm_cat(&*(t_179), &*(Arc::<str>::from(" at its top level, and an index serves the field it orders by")));
r_195 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_180)) };
} else {
t_181 = v_120.f_1.clone();
t_182 = t_181.f_2.clone();
t_183 = k_strata_kernel_query_plan_rangeable_fa804c60(t_182);
t_184 = ((t_183) ^ (1u8));
if (t_184) != 0 {
t_185 = v_115.f_0.clone();
t_186 = __nm_cat(&*(Arc::<str>::from("it compares ")), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(" with <, <=, > or >=, and the index orders only integer and time fields (text longer than 240 bytes has no index key, and references and truth values have no order)")));
r_194 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_187)) };
} else {
t_188 = v_120.f_0.clone();
t_189 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C3(x_171)) };
t_190 = v_115.f_1.clone();
t_191 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(t_190)) };
t_192 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_188, f_1: t_189, f_2: t_191 };
t_193 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_192)) };
r_194 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_193)) };
}
r_195 = r_194;
}
r_202 = r_195;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_196 = __f0.clone();
t_197 = v_120.f_0.clone();
t_198 = v_115.f_1.clone();
t_199 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(t_198)) };
t_200 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_197, f_1: v_196, f_2: t_199 };
t_201 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_200)) };
r_202 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_201)) };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_202;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_203 = __f0.clone();
t_204 = v_120.f_0.clone();
t_205 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_203)) };
t_206 = v_115.f_1.clone();
t_207 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(t_206)) };
t_208 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_204, f_1: t_205, f_2: t_207 };
t_209 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_208)) };
r_210 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_209)) };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_210;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_211 = __f0.clone();
t_212 = v_115.f_0.clone();
t_213 = __nm_cat(&*(Arc::<str>::from("it orders by ")), &*(t_212));
t_214 = __nm_cat(&*(t_213), &*(Arc::<str>::from(": ")));
t_215 = __nm_cat(&*(t_214), &*(v_211));
r_216 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_215)) };
}
_ => {
__nm_trap();
}
}
}
x_217 = r_216;
{ let __nm_s = x_217;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e38d6b4c::C0(__f0) => {
v_218 = __f0.clone();
r_226 = v_218;
}
__nm_Tstrata_types_Result_e38d6b4c::C1(__f0) => {
v_219 = __f0.clone();
t_220 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_32, x_44, v_115);
{ let __nm_s = t_220;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
v_221 = __f0.clone();
r_225 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(v_221)) };
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
v_222 = __f0.clone();
t_223 = __nm_cat(&*(v_219), &*(Arc::<str>::from("; and ")));
t_224 = __nm_cat(&*(t_223), &*(v_222));
r_225 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_224)) };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_225;
}
_ => {
__nm_trap();
}
}
}
r_227 = r_226;
}
r_228 = r_227;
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
r_230 = r_229;
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
return r_231;
}

pub fn k_strata_kernel_query_plan_plan_value_4b7df8d4_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_Record) -> Tstrata_types_Value {
let mut t_0: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_2: u8 = 0u8;
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: u8 = 0u8;
let mut r_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = a0.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_1 = a0.f_0.clone();
r_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, t_1);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_2 = __f0.clone();
t_3 = a0.f_0.clone();
r_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, t_3);
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_6 = k_strata_kernel_query_plan_order_value_711cfc0d_u(a1, v_4);
}
_ => {
__nm_trap();
}
}
}
return r_6;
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
let mut t_12: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Tuple2_3b224119 = Tstd_Tuple2_3b224119::__nm_zero();
x_0 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u(a0, a1);
t_1 = Big::S(0i64);
t_2 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (__nm_ble(t_2, t_1.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_with_stats", &*(Arc::<str>::from("array: out of bounds")));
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
t_12 = t_6.f_1.clone();
t_13 = (((x_11) < (t_12)) as u8);
if (t_13) != 0 {
r_14 = Tstd_Tuple2_3b224119 { f_0: t_7, f_1: x_11 };
} else {
r_14 = t_6;
}
t_6 = r_14;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6.f_0.clone();
}

pub fn k_strata_kernel_query_plan_position_9d25ac82_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_Record) -> Tstrata_types_IndexPosition {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
t_0 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a0, a1.clone());
t_1 = a1.f_0.clone();
return Tstrata_types_IndexPosition { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u(mut a0: Arc<Vec<Tstd_Tuple2_3e60253a>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_Resolved {
let mut t_0: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_1: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_2: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_3: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_4: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_5: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_6: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_11: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut x_12: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_13: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_14: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_15: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_16: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_17: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut v_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_20: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_21: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_22: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_23: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut v_24: u8 = 0u8;
let mut t_25: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_26: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_27: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_28: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_29: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut v_30: i64 = 0i64;
let mut t_31: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_32: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_33: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_34: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_35: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_36: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_37: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_38: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_39: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_40: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_41: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_42: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_43: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_44: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_45: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_46: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_47: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_48: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_49: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_50: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_51: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_52: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_53: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_54: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_55: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_56: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_57: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_58: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_59: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_60: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_61: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_62: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_63: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_64: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_65: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_66: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_67: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_68: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_69: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_73: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_74: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_75: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_76: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_77: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_78: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_79: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_80: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_81: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_82: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_83: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_84: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_85: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_86: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_87: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_88: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_89: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_90: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_91: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_92: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_93: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_94: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_95: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_96: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_97: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_98: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_99: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_100: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_101: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_102: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_103: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_104: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_105: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_106: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_107: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_108: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_109: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_110: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_111: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_112: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_113: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_114: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_115: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut r_116: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_119: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_120: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_121: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_122: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut v_123: i64 = 0i64;
let mut t_124: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_125: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_126: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_127: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_128: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_129: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_130: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_131: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_132: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_133: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_134: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_135: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_136: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_137: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_138: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_139: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_140: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_141: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_142: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_143: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_144: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_145: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_146: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_147: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_148: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_149: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_150: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_151: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_152: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_153: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_154: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_155: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_156: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_157: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_158: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_159: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_160: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_161: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_162: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_163: u8 = 0u8;
let mut t_164: u8 = 0u8;
let mut t_165: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_166: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_167: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_168: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_169: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_170: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_171: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_172: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_173: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_174: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_175: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_176: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_177: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_178: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_179: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_180: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_181: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_182: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_183: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_184: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_185: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_186: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_187: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_188: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_189: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_190: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_191: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_192: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_193: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_194: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_195: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_196: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_197: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_198: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_199: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_200: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_201: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_202: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_203: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_204: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_205: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_206: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_207: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_208: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut r_209: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_210: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_211: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_212: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_213: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_214: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_215: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut v_216: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_217: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_218: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_219: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_220: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_221: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_222: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut r_223: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut v_224: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_225: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut x_226: Tstd_Tuple4_c72d3cc9 = Tstd_Tuple4_c72d3cc9::__nm_zero();
let mut t_227: Tstd_Option_db8da725 = Tstd_Option_db8da725::__nm_zero();
let mut t_228: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_229: u8 = 0u8;
let mut t_230: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut t_231: Big = Big::default();
let mut t_232: Big = Big::default();
let mut t_233: Big = Big::default();
let mut t_234: Big = Big::default();
let mut t_235: i64 = 0i64;
let mut t_236: Big = Big::default();
let mut t_237: Big = Big::default();
let mut t_238: Big = Big::default();
let mut t_239: Big = Big::default();
let mut t_240: i64 = 0i64;
let mut r_241: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_242: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_243: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut x_244: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_245: Tstd_Option_34ed3045 = Tstd_Option_34ed3045::__nm_zero();
let mut r_246: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_247: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_248: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut x_249: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_250: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_251: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_252: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_253: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_254: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_255: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
t_0 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_1 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
t_2 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C0) };
t_3 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C0) };
t_4 = Tstd_Tuple4_c72d3cc9 { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.range_streams");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a0[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_db8da725::C0 => {
t_11 = t_6.f_1.clone();
x_12 = k_strata_kernel_query_plan_operand_value_8b39809b_u(t_11, a1.clone(), a2.clone());
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_13 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C0) };
t_14 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_13)) };
t_15 = t_5.f_1.clone();
t_16 = t_5.f_2.clone();
t_17 = t_5.f_3.clone();
r_223 = Tstd_Tuple4_c72d3cc9 { f_0: t_14, f_1: t_15, f_2: t_16, f_3: t_17 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = v_18.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_19 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
t_20 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_19)) };
t_21 = t_5.f_1.clone();
t_22 = t_5.f_2.clone();
t_23 = t_5.f_3.clone();
r_222 = Tstd_Tuple4_c72d3cc9 { f_0: t_20, f_1: t_21, f_2: t_22, f_3: t_23 };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_24 = __f0.clone();
t_25 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
t_26 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_25)) };
t_27 = t_5.f_1.clone();
t_28 = t_5.f_2.clone();
t_29 = t_5.f_3.clone();
r_222 = Tstd_Tuple4_c72d3cc9 { f_0: t_26, f_1: t_27, f_2: t_28, f_3: t_29 };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_30 = __f0.clone();
t_31 = t_5.f_1.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
t_32 = t_6.f_0.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_33 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_34 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
t_35 = t_5.f_2.clone();
t_36 = t_5.f_3.clone();
r_69 = Tstd_Tuple4_c72d3cc9 { f_0: t_33, f_1: t_34, f_2: t_35, f_3: t_36 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_37 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_38 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
t_39 = t_5.f_2.clone();
t_40 = t_5.f_3.clone();
r_69 = Tstd_Tuple4_c72d3cc9 { f_0: t_37, f_1: t_38, f_2: t_39, f_3: t_40 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_41 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_42 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
t_43 = t_5.f_2.clone();
t_44 = t_5.f_3.clone();
t_45 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_46 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_44, t_45);
t_47 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_46)) };
r_69 = Tstd_Tuple4_c72d3cc9 { f_0: t_41, f_1: t_42, f_2: t_43, f_3: t_47 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_48 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_49 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
t_50 = t_5.f_2.clone();
t_51 = t_5.f_3.clone();
t_52 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_53 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_51, t_52);
t_54 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_53)) };
r_69 = Tstd_Tuple4_c72d3cc9 { f_0: t_48, f_1: t_49, f_2: t_50, f_3: t_54 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_55 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_56 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
t_57 = t_5.f_2.clone();
t_58 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_59 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_57, t_58);
t_60 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_59)) };
t_61 = t_5.f_3.clone();
r_69 = Tstd_Tuple4_c72d3cc9 { f_0: t_55, f_1: t_56, f_2: t_60, f_3: t_61 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_62 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_63 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
t_64 = t_5.f_2.clone();
t_65 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_66 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_64, t_65);
t_67 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_66)) };
t_68 = t_5.f_3.clone();
r_69 = Tstd_Tuple4_c72d3cc9 { f_0: t_62, f_1: t_63, f_2: t_67, f_3: t_68 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_69;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_70 = __f0.clone();
t_71 = (((v_70) == (0u8)) as u8);
if (t_71) != 0 {
t_72 = t_6.f_0.clone();
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_73 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_74 = t_5.f_1.clone();
t_75 = t_5.f_2.clone();
t_76 = t_5.f_3.clone();
r_109 = Tstd_Tuple4_c72d3cc9 { f_0: t_73, f_1: t_74, f_2: t_75, f_3: t_76 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_77 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_78 = t_5.f_1.clone();
t_79 = t_5.f_2.clone();
t_80 = t_5.f_3.clone();
r_109 = Tstd_Tuple4_c72d3cc9 { f_0: t_77, f_1: t_78, f_2: t_79, f_3: t_80 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_81 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_82 = t_5.f_1.clone();
t_83 = t_5.f_2.clone();
t_84 = t_5.f_3.clone();
t_85 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_86 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_84, t_85);
t_87 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_86)) };
r_109 = Tstd_Tuple4_c72d3cc9 { f_0: t_81, f_1: t_82, f_2: t_83, f_3: t_87 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_88 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_89 = t_5.f_1.clone();
t_90 = t_5.f_2.clone();
t_91 = t_5.f_3.clone();
t_92 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_93 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_91, t_92);
t_94 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_93)) };
r_109 = Tstd_Tuple4_c72d3cc9 { f_0: t_88, f_1: t_89, f_2: t_90, f_3: t_94 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_95 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_96 = t_5.f_1.clone();
t_97 = t_5.f_2.clone();
t_98 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_99 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_97, t_98);
t_100 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_99)) };
t_101 = t_5.f_3.clone();
r_109 = Tstd_Tuple4_c72d3cc9 { f_0: t_95, f_1: t_96, f_2: t_100, f_3: t_101 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_102 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_103 = t_5.f_1.clone();
t_104 = t_5.f_2.clone();
t_105 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_106 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_104, t_105);
t_107 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_106)) };
t_108 = t_5.f_3.clone();
r_109 = Tstd_Tuple4_c72d3cc9 { f_0: t_102, f_1: t_103, f_2: t_107, f_3: t_108 };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_109;
} else {
t_110 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
t_111 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_110)) };
t_112 = t_5.f_1.clone();
t_113 = t_5.f_2.clone();
t_114 = t_5.f_3.clone();
r_115 = Tstd_Tuple4_c72d3cc9 { f_0: t_111, f_1: t_112, f_2: t_113, f_3: t_114 };
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
r_222 = r_116;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_117 = __f0.clone();
t_118 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
t_119 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_118)) };
t_120 = t_5.f_1.clone();
t_121 = t_5.f_2.clone();
t_122 = t_5.f_3.clone();
r_222 = Tstd_Tuple4_c72d3cc9 { f_0: t_119, f_1: t_120, f_2: t_121, f_3: t_122 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_123 = __f0.clone();
t_124 = t_5.f_1.clone();
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
t_125 = t_6.f_0.clone();
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_126 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_127 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_128 = t_5.f_2.clone();
t_129 = t_5.f_3.clone();
r_162 = Tstd_Tuple4_c72d3cc9 { f_0: t_126, f_1: t_127, f_2: t_128, f_3: t_129 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_130 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_131 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_132 = t_5.f_2.clone();
t_133 = t_5.f_3.clone();
r_162 = Tstd_Tuple4_c72d3cc9 { f_0: t_130, f_1: t_131, f_2: t_132, f_3: t_133 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_134 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_135 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_136 = t_5.f_2.clone();
t_137 = t_5.f_3.clone();
t_138 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_139 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_137, t_138);
t_140 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_139)) };
r_162 = Tstd_Tuple4_c72d3cc9 { f_0: t_134, f_1: t_135, f_2: t_136, f_3: t_140 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_141 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_142 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_143 = t_5.f_2.clone();
t_144 = t_5.f_3.clone();
t_145 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_146 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_144, t_145);
t_147 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_146)) };
r_162 = Tstd_Tuple4_c72d3cc9 { f_0: t_141, f_1: t_142, f_2: t_143, f_3: t_147 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_148 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_149 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_150 = t_5.f_2.clone();
t_151 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_152 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_150, t_151);
t_153 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_152)) };
t_154 = t_5.f_3.clone();
r_162 = Tstd_Tuple4_c72d3cc9 { f_0: t_148, f_1: t_149, f_2: t_153, f_3: t_154 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_155 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_156 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_157 = t_5.f_2.clone();
t_158 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_159 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_157, t_158);
t_160 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_159)) };
t_161 = t_5.f_3.clone();
r_162 = Tstd_Tuple4_c72d3cc9 { f_0: t_155, f_1: t_156, f_2: t_160, f_3: t_161 };
}
_ => {
__nm_trap();
}
}
}
r_209 = r_162;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_163 = __f0.clone();
t_164 = (((v_163) == (1u8)) as u8);
if (t_164) != 0 {
t_165 = t_6.f_0.clone();
{ let __nm_s = t_165;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_166 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_167 = t_5.f_1.clone();
t_168 = t_5.f_2.clone();
t_169 = t_5.f_3.clone();
r_202 = Tstd_Tuple4_c72d3cc9 { f_0: t_166, f_1: t_167, f_2: t_168, f_3: t_169 };
}
__nm_Tstrata_types_CmpOp::C1 => {
t_170 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_171 = t_5.f_1.clone();
t_172 = t_5.f_2.clone();
t_173 = t_5.f_3.clone();
r_202 = Tstd_Tuple4_c72d3cc9 { f_0: t_170, f_1: t_171, f_2: t_172, f_3: t_173 };
}
__nm_Tstrata_types_CmpOp::C2 => {
t_174 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_175 = t_5.f_1.clone();
t_176 = t_5.f_2.clone();
t_177 = t_5.f_3.clone();
t_178 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_179 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_177, t_178);
t_180 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_179)) };
r_202 = Tstd_Tuple4_c72d3cc9 { f_0: t_174, f_1: t_175, f_2: t_176, f_3: t_180 };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_181 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_182 = t_5.f_1.clone();
t_183 = t_5.f_2.clone();
t_184 = t_5.f_3.clone();
t_185 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_186 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_184, t_185);
t_187 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_186)) };
r_202 = Tstd_Tuple4_c72d3cc9 { f_0: t_181, f_1: t_182, f_2: t_183, f_3: t_187 };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_188 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_189 = t_5.f_1.clone();
t_190 = t_5.f_2.clone();
t_191 = Tstrata_types_IndexBound { f_0: v_18, f_1: 0u8 };
t_192 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_190, t_191);
t_193 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_192)) };
t_194 = t_5.f_3.clone();
r_202 = Tstd_Tuple4_c72d3cc9 { f_0: t_188, f_1: t_189, f_2: t_193, f_3: t_194 };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_195 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) };
t_196 = t_5.f_1.clone();
t_197 = t_5.f_2.clone();
t_198 = Tstrata_types_IndexBound { f_0: v_18, f_1: 1u8 };
t_199 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_197, t_198);
t_200 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_199)) };
t_201 = t_5.f_3.clone();
r_202 = Tstd_Tuple4_c72d3cc9 { f_0: t_195, f_1: t_196, f_2: t_200, f_3: t_201 };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_202;
} else {
t_203 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
t_204 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_203)) };
t_205 = t_5.f_1.clone();
t_206 = t_5.f_2.clone();
t_207 = t_5.f_3.clone();
r_208 = Tstd_Tuple4_c72d3cc9 { f_0: t_204, f_1: t_205, f_2: t_206, f_3: t_207 };
}
r_209 = r_208;
}
_ => {
__nm_trap();
}
}
}
r_222 = r_209;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_210 = __f0.clone();
t_211 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
t_212 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_211)) };
t_213 = t_5.f_1.clone();
t_214 = t_5.f_2.clone();
t_215 = t_5.f_3.clone();
r_222 = Tstd_Tuple4_c72d3cc9 { f_0: t_212, f_1: t_213, f_2: t_214, f_3: t_215 };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_216 = __f0.clone();
t_217 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
t_218 = Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_217)) };
t_219 = t_5.f_1.clone();
t_220 = t_5.f_2.clone();
t_221 = t_5.f_3.clone();
r_222 = Tstd_Tuple4_c72d3cc9 { f_0: t_218, f_1: t_219, f_2: t_220, f_3: t_221 };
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
r_225 = r_223;
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
v_224 = __f0.clone();
r_225 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_225;
t_7 = (t_7).wrapping_add(1u64);
}
x_226 = t_5;
t_227 = x_226.f_0.clone();
{ let __nm_s = t_227;
match &*__nm_s.v {
__nm_Tstd_Option_db8da725::C0 => {
t_228 = x_226.f_1.clone();
{ let __nm_s = t_228;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_253 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_229 = __f0.clone();
t_230 = x_226.f_2.clone();
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstd_Option_34ed3045::C0 => {
if (v_229) != 0 {
t_231 = Big::S(9223372036854775807i64);
t_232 = __nm_bneg(t_231);
t_233 = Big::S(1i64);
t_234 = __nm_bsub(t_232, t_233);
if (((__nm_blt(t_234.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_234.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.range_streams", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_235 = ((__nm_btos(t_234)) as i64);
r_241 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_235)) };
} else {
t_236 = Big::S(9223372036854775807i64);
t_237 = __nm_bneg(t_236);
t_238 = Big::S(1i64);
t_239 = __nm_bsub(t_237, t_238);
if (((__nm_blt(t_239.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_239.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.range_streams", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_240 = ((__nm_btos(t_239)) as i64);
r_241 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_240)) };
}
r_243 = Tstrata_types_IndexBound { f_0: r_241, f_1: 1u8 };
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
v_242 = __f0.clone();
r_243 = v_242;
}
_ => {
__nm_trap();
}
}
}
x_244 = r_243;
t_245 = x_226.f_3.clone();
{ let __nm_s = t_245;
match &*__nm_s.v {
__nm_Tstd_Option_34ed3045::C0 => {
if (v_229) != 0 {
r_246 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4((9223372036854775807u64 as i64))) };
} else {
r_246 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((9223372036854775807u64 as i64))) };
}
r_248 = Tstrata_types_IndexBound { f_0: r_246, f_1: 1u8 };
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
v_247 = __f0.clone();
r_248 = v_247;
}
_ => {
__nm_trap();
}
}
}
x_249 = r_248;
t_250 = Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
t_251 = Tstd_Tuple2_eb5678cb { f_0: x_244, f_1: x_249 };
t_252 = { let mut __t = t_250; let __v = t_251; __nm_push("strata.kernel.query_plan.range_streams", &mut __t, __v); __t };
r_253 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_252)) };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_253;
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
v_254 = __f0.clone();
r_255 = v_254;
}
_ => {
__nm_trap();
}
}
}
return r_255;
}

pub fn k_strata_kernel_query_plan_rangeable_fa804c60(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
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
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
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
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_3: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_6: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut x_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_10: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_11: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_12: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_13: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut x_14: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_17: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_21: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_23: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut x_24: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_25: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_26: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_27: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_28: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_29: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut t_30: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_31: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut r_32: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut x_33: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_34: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_35: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut v_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_37: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_38: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_43: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_44: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_45: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_46: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_47: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_49: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_50: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_51: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_60: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_61: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_62: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_63: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_64: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_65: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_66: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut t_67: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut t_68: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_73: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_74: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_75: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_76: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_77: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut v_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_80: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_81: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_82: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_83: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_84: u8 = 0u8;
let mut v_85: u8 = 0u8;
let mut t_86: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_87: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_88: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_89: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_90: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_91: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_92: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_93: u8 = 0u8;
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_98: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_99: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_100: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_101: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_102: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_103: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut r_104: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut r_105: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut v_106: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_107: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_108: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_110: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_111: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_112: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut r_113: Tstd_Tuple2_cb0ad4a2 = Tstd_Tuple2_cb0ad4a2::__nm_zero();
let mut t_114: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_115: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_116: Tstrata_kernel_query_plan_Collector = Tstrata_kernel_query_plan_Collector::__nm_zero();
let mut t_117: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_118: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_119: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_120: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_121 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
t_3 = a2.f_0.clone();
t_4 = k_strata_types_TenantId_eq_dc38ce95_u(t_2, t_3);
t_5 = a0.f_0.clone();
t_6 = a2.f_0.clone();
t_7 = k_strata_types_TenantId_eq_dc38ce95_u(t_5, t_6);
t_8 = ((t_4) & (t_7));
if (t_8) != 0 {
x_9 = v_1.f_5.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
x_14 = x_9.f_8.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_44a7418e_u(t_15, x_14, v_10.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_51 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = v_17.f_1.clone();
t_19 = a2.f_1.clone();
t_20 = a2.f_1.clone();
t_21 = k_strata_kernel_rules_roles_of_b70b3808_u(v_1.clone(), t_20);
t_22 = v_17.f_2.clone();
x_23 = k_strata_kernel_query_plan_Collector_new_006d22ae_u(x_9.clone(), t_18, t_19, t_21, t_22);
x_24 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_9, v_17, a3);
t_25 = a0.f_2.clone();
t_26 = Tstrata_kernel_rules_Lookup { f_0: v_1, f_1: t_25 };
t_27 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C1(x_23.clone())) };
t_28 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(x_24)) };
t_29 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(t_26, v_10, v_11, v_12, v_13, a2, t_27, t_28);
t_30 = t_29.f_1.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_32 = x_23;
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
v_31 = __f0.clone();
r_32 = v_31;
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
t_34 = t_29.f_0.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstrata_types_Result_65680078::C0(__f0) => {
v_35 = __f0.clone();
r_46 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
v_36 = __f0.clone();
t_37 = v_36.f_3.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_45 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_38 = __f0.clone();
t_39 = v_36.f_0.clone();
t_40 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_41 = k_strata_types_ErrorKind_eq_2f326402_u(t_39, t_40);
if (t_41) != 0 {
t_42 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_43 = k_std_set_empty_e303dcfe();
r_44 = k_std_set_insert_cc1161f9_u(t_42, t_43, v_38);
} else {
r_44 = k_std_set_empty_e303dcfe();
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
x_47 = r_46;
t_48 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_49 = x_33.f_1.clone();
t_50 = k_std_set_union_14dbc0a2_u(t_48, x_47, t_49);
r_51 = k_std_set_elements_51b64cf8(t_50);
}
_ => {
__nm_trap();
}
}
}
r_119 = r_51;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
t_54 = Big::S(0i64);
t_55 = __nm_bofu((((v_53.len() as u64)) as u128));
t_56 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_57 = k_std_int_min_dc475d91_u(t_55, t_56);
t_58 = __nm_bofu((((v_53.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_54.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_54.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.read_missing_with_stats", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_59 = __nm_arr_slice("strata.kernel.query_plan.read_missing_with_stats", v_53, ((__nm_btos(t_54)) as u64), ((__nm_btos(t_57)) as u64));
t_60 = k_std_set_empty_e303dcfe();
t_61 = a2.f_1.clone();
t_62 = a2.f_1.clone();
t_63 = k_strata_kernel_rules_roles_of_b70b3808_u(v_1.clone(), t_62);
t_64 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_65 = k_strata_kernel_query_plan_Collector_new_006d22ae_u(x_9, v_52.clone(), t_61, t_63, t_64);
t_66 = Tstd_Tuple2_cb0ad4a2 { f_0: t_60, f_1: t_65 };
t_67 = t_66;
t_69 = 0u64;
t_70 = (t_59.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.query_plan.read_missing_with_stats");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = t_59[__nm_ix(t_69)].clone();
t_72 = a0.f_2.clone();
t_73 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: t_72 };
t_74 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_73, v_52.clone(), t_68);
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_75 = __f0.clone();
{ let __nm_s = v_75;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_76 = t_67.f_0.clone();
t_77 = t_67.f_1.clone();
r_105 = Tstd_Tuple2_cb0ad4a2 { f_0: t_76, f_1: t_77 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_78 = __f0.clone();
t_79 = a0.f_2.clone();
t_80 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: t_79 };
t_81 = a2.f_1.clone();
t_82 = a2.f_3.clone();
x_83 = k_strata_kernel_read_visible_in_a16c2a52_u(t_80, t_81, v_78.clone(), t_82);
t_84 = k_strata_kernel_query_plan_lacks_3150abfd(x_83.clone());
{ let __nm_s = x_83;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_85 = __f0.clone();
if (v_85) != 0 {
t_86 = a0.f_2.clone();
t_87 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: t_86 };
t_88 = a2.f_1.clone();
t_89 = a2.f_1.clone();
t_90 = k_strata_kernel_rules_roles_of_b70b3808_u(v_1.clone(), t_89);
t_91 = a2.f_3.clone();
t_92 = k_strata_kernel_read_redact_690b229f_u(t_87, t_88, t_90, t_91, v_78.clone());
r_93 = k_strata_kernel_query_plan_lacks_62abb673(t_92);
} else {
r_93 = 0u8;
}
r_95 = r_93;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_94 = __f0.clone();
r_95 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_96 = ((t_84) | (r_95));
if (t_96) != 0 {
t_97 = t_67.f_0.clone();
t_98 = t_67.f_1.clone();
t_99 = a0.f_2.clone();
t_100 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: t_99 };
t_101 = k_strata_kernel_query_plan_Collector_note_83fba374_u(t_98, t_100, v_78);
r_104 = Tstd_Tuple2_cb0ad4a2 { f_0: t_97, f_1: t_101 };
} else {
t_102 = t_67.f_0.clone();
t_103 = t_67.f_1.clone();
r_104 = Tstd_Tuple2_cb0ad4a2 { f_0: t_102, f_1: t_103 };
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
r_113 = r_105;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_106 = __f0.clone();
t_107 = v_106.f_3.clone();
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_111 = t_67.f_0.clone();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_108 = __f0.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_110 = t_67.f_0.clone();
r_111 = k_std_set_insert_cc1161f9_u(t_109, t_110, v_108);
}
_ => {
__nm_trap();
}
}
}
t_112 = t_67.f_1.clone();
r_113 = Tstd_Tuple2_cb0ad4a2 { f_0: r_111, f_1: t_112 };
}
_ => {
__nm_trap();
}
}
}
t_67 = r_113;
t_69 = (t_69).wrapping_add(1u64);
}
t_114 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_115 = t_67.f_0.clone();
t_116 = t_67.f_1.clone();
t_117 = t_116.f_1.clone();
t_118 = k_std_set_union_14dbc0a2_u(t_114, t_115, t_117);
r_119 = k_std_set_elements_51b64cf8(t_118);
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
} else {
r_120 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
r_121 = r_120;
}
_ => {
__nm_trap();
}
}
}
return r_121;
}

pub fn k_strata_kernel_query_plan_read_named_7b252a27_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_4: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_5: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_6: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_7: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut x_8: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_9: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut t_10: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = t_0.f_5.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_3 = x_1.f_8.clone();
t_4 = k_std_map_get_44a7418e_u(t_2, t_3, a1.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_7 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(x_1, v_5, a6);
r_7 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) };
t_10 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(a0, a1, a2, a3, a4, a5, t_9, x_8);
return t_10.f_0.clone();
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd) -> Tstd_Tuple2_ffa61582 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut x_4: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_10: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_26: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_27: u32 = 0u32;
let mut x_28: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_29: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_31: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_32: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut v_33: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_34: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut x_35: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_36: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_37: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_38: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: u32 = 0u32;
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_42: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_43: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_45: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_46: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_47: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_48: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_49: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_50: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_52: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_53: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_54: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_56: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_57: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_58: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_59: Big = Big::default();
let mut v_60: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_61: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_62: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_63: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_64: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_65: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_66: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut t_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_68: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_69: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_70: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_71: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_72: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_73: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_74: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_75: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_77: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_78: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_79: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_81: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_82: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_83: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_84: Big = Big::default();
let mut v_85: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_87: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_88: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_89: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_90: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_91: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut t_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_93: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_94: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_95: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_96: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_97: u32 = 0u32;
let mut t_98: Big = Big::default();
let mut v_99: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_100: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_101: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_102: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_103: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_104: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_105: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_106: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_107: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_108: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_109: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut t_110: Big = Big::default();
let mut v_111: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut t_112: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_113: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_114: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_115: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_116: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_117: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut t_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_119: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_120: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_121: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_122: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_123: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_124: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Big = Big::default();
let mut v_127: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_128: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_129: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_130: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_131: u32 = 0u32;
let mut t_132: Big = Big::default();
let mut v_133: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_134: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_135: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut r_136: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_137: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut r_138: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut x_139: Tstd_Tuple2_00b809ce = Tstd_Tuple2_00b809ce::__nm_zero();
let mut t_140: Tstrata_types_Result_b82adcc2 = Tstrata_types_Result_b82adcc2::__nm_zero();
let mut v_141: Tstd_Tuple2_40a9dfb6 = Tstd_Tuple2_40a9dfb6::__nm_zero();
let mut t_142: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_143: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_144: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_145: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_146: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_147: Tstd_Option_bef930c9 = Tstd_Option_bef930c9::__nm_zero();
let mut t_148: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut t_149: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_150: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_151: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_152: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_153: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_154: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_155: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut r_156: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut v_157: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut x_158: Tstd_Tuple2_17d1bb08 = Tstd_Tuple2_17d1bb08::__nm_zero();
let mut t_159: Tstrata_types_Result_05a9ac21 = Tstrata_types_Result_05a9ac21::__nm_zero();
let mut v_160: Tstd_Tuple3_e033cffc = Tstd_Tuple3_e033cffc::__nm_zero();
let mut t_161: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_162: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_163: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_164: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_165: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_166: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_167: Tstd_Option_bef930c9 = Tstd_Option_bef930c9::__nm_zero();
let mut t_168: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut t_169: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_170: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_171: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut v_172: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_173: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_174: Tstrata_kernel_query_plan_Reader = Tstrata_kernel_query_plan_Reader::__nm_zero();
let mut t_175: Tstd_Option_ff2f1b3a = Tstd_Option_ff2f1b3a::__nm_zero();
let mut r_176: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut r_177: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut v_178: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_179: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_180: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut v_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_188: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_189: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
let mut r_190: Tstd_Tuple2_ffa61582 = Tstd_Tuple2_ffa61582::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = t_0.f_5.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_3 = x_1.f_8.clone();
x_4 = k_std_map_get_44a7418e_u(t_2, t_3, a1.clone());
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
t_6 = a1.f_0.clone();
t_7 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_6));
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_7);
t_9 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_8)) };
r_190 = Tstd_Tuple2_ffa61582 { f_0: t_9, f_1: a6 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_10 = __f0.clone();
t_11 = k_std_map_keys_28cb092c(a2.clone());
t_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.query_plan.read_named_with");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_11[__nm_ix(t_15)].clone();
{ let __nm_s = t_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = v_10.f_3.clone();
t_20 = k_std_set_has_d3ea80de_u(t_18, t_19, t_14.clone());
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
r_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_14)) };
} else {
r_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_24 = r_22;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_23 = __f0.clone();
r_24 = t_13;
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
{ let __nm_s = x_25;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
x_26 = k_strata_kernel_query_plan_page_size_57a74bdd_u(v_10.clone(), a3);
{ let __nm_s = x_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_27 = __f0.clone();
x_28 = a5.f_1.clone();
t_29 = a0.f_0.clone();
x_30 = k_strata_kernel_rules_roles_of_b70b3808_u(t_29, x_28.clone());
x_31 = Tstrata_kernel_query_plan_Reader { f_0: a0.clone(), f_1: a5, f_2: x_30, f_3: a2.clone(), f_4: a6 };
t_32 = v_10.f_8.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
{ let __nm_s = a7;
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
r_34 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_1.clone(), v_10.clone());
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_33 = __f0.clone();
r_34 = v_33;
}
_ => {
__nm_trap();
}
}
}
x_35 = r_34;
{ let __nm_s = x_35;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_36 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
r_47 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_31, v_10, t_36, v_27);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_37 = __f0.clone();
{ let __nm_s = v_37;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_38 = __f0.clone();
t_39 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_38)) };
r_46 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_31, v_10, t_39, v_27);
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_42 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_41)) };
r_46 = Tstd_Tuple2_00b809ce { f_0: t_42, f_1: x_31 };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_45 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_44)) };
r_46 = Tstd_Tuple2_00b809ce { f_0: t_45, f_1: x_31 };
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
r_138 = r_47;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_48 = __f0.clone();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_49 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_28)) };
t_50 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_48.clone(), a2, t_49);
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
t_51 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_52 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_53 = Tstd_Tuple2_40a9dfb6 { f_0: t_51, f_1: t_52 };
t_54 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_53)) };
r_71 = Tstd_Tuple2_00b809ce { f_0: t_54, f_1: x_31 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
t_55 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_56 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_57 = Tstd_Tuple2_40a9dfb6 { f_0: t_55, f_1: t_56 };
t_58 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_57)) };
r_71 = Tstd_Tuple2_00b809ce { f_0: t_58, f_1: x_31 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_59 = Big::S(0i64);
r_63 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_31, v_10, a1, t_59, v_27);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_60 = __f0.clone();
t_61 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_62 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_61)) };
r_63 = Tstd_Tuple2_00b809ce { f_0: t_62, f_1: x_31 };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_63;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_64 = __f0.clone();
t_65 = v_48.f_2.clone();
t_66 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(t_65, a4);
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Option_9f82d4c6::C0 => {
t_67 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_68 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_67)) };
r_70 = Tstd_Tuple2_00b809ce { f_0: t_68, f_1: x_31 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_69 = __f0.clone();
r_70 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_31, v_10, a1, v_48, v_64, v_69, v_27);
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
r_124 = r_71;
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_72 = __f0.clone();
{ let __nm_s = v_72;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_73 = __f0.clone();
t_74 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_28)) };
t_75 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_48.clone(), a2, t_74);
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
t_76 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_77 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_78 = Tstd_Tuple2_40a9dfb6 { f_0: t_76, f_1: t_77 };
t_79 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_78)) };
r_96 = Tstd_Tuple2_00b809ce { f_0: t_79, f_1: x_31 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
t_80 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_81 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_82 = Tstd_Tuple2_40a9dfb6 { f_0: t_80, f_1: t_81 };
t_83 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_82)) };
r_96 = Tstd_Tuple2_00b809ce { f_0: t_83, f_1: x_31 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_84 = Big::S(0i64);
r_88 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_31, v_10, a1, t_84, v_27);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_87 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_86)) };
r_88 = Tstd_Tuple2_00b809ce { f_0: t_87, f_1: x_31 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_88;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_89 = __f0.clone();
t_90 = v_48.f_2.clone();
t_91 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(t_90, a4);
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_9f82d4c6::C0 => {
t_92 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_93 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_92)) };
r_95 = Tstd_Tuple2_00b809ce { f_0: t_93, f_1: x_31 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_94 = __f0.clone();
r_95 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_31, v_10, a1, v_48, v_89, v_94, v_27);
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
r_123 = r_96;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_97 = __f0.clone();
t_98 = __nm_bofu(((v_97) as u128));
r_123 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_31, v_10, a1, t_98, v_27);
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_99 = __f0.clone();
t_100 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_28)) };
t_101 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_48.clone(), a2, t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
t_102 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_103 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_104 = Tstd_Tuple2_40a9dfb6 { f_0: t_102, f_1: t_103 };
t_105 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_104)) };
r_122 = Tstd_Tuple2_00b809ce { f_0: t_105, f_1: x_31 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
t_106 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_107 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_108 = Tstd_Tuple2_40a9dfb6 { f_0: t_106, f_1: t_107 };
t_109 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_108)) };
r_122 = Tstd_Tuple2_00b809ce { f_0: t_109, f_1: x_31 };
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_110 = Big::S(0i64);
r_114 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_31, v_10, a1, t_110, v_27);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_111 = __f0.clone();
t_112 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_113 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_112)) };
r_114 = Tstd_Tuple2_00b809ce { f_0: t_113, f_1: x_31 };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_114;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_115 = __f0.clone();
t_116 = v_48.f_2.clone();
t_117 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(t_116, a4);
{ let __nm_s = t_117;
match &*__nm_s.v {
__nm_Tstd_Option_9f82d4c6::C0 => {
t_118 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_119 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_118)) };
r_121 = Tstd_Tuple2_00b809ce { f_0: t_119, f_1: x_31 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_120 = __f0.clone();
r_121 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_31, v_10, a1, v_48, v_115, v_120, v_27);
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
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
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_138 = r_124;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_125 = __f0.clone();
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_126 = Big::S(0i64);
r_137 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_31, v_10, a1, t_126, v_27);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_127 = __f0.clone();
{ let __nm_s = v_127;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_128 = __f0.clone();
t_129 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_130 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_129)) };
r_136 = Tstd_Tuple2_00b809ce { f_0: t_130, f_1: x_31 };
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_131 = __f0.clone();
t_132 = __nm_bofu(((v_131) as u128));
r_136 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_31, v_10, a1, t_132, v_27);
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_135 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_134)) };
r_136 = Tstd_Tuple2_00b809ce { f_0: t_135, f_1: x_31 };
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
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = x_139.f_0.clone();
{ let __nm_s = t_140;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b82adcc2::C0(__f0) => {
v_141 = __f0.clone();
t_142 = v_141.f_0.clone();
t_143 = a0.f_0.clone();
t_144 = t_143.f_2.clone();
t_145 = x_1.f_0.clone();
t_146 = v_141.f_1.clone();
t_147 = Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C0) };
t_148 = Tstrata_types_ReadResult { f_0: t_142, f_1: t_144, f_2: t_145, f_3: t_146, f_4: t_147 };
t_149 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_148)) };
t_150 = x_139.f_1.clone();
t_151 = t_150.f_4.clone();
r_156 = Tstd_Tuple2_ffa61582 { f_0: t_149, f_1: t_151 };
}
__nm_Tstrata_types_Result_b82adcc2::C1(__f0) => {
v_152 = __f0.clone();
t_153 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_152)) };
t_154 = x_139.f_1.clone();
t_155 = t_154.f_4.clone();
r_156 = Tstd_Tuple2_ffa61582 { f_0: t_153, f_1: t_155 };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_156;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_157 = __f0.clone();
x_158 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(x_31, v_10, v_157, a4, v_27);
t_159 = x_158.f_0.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstrata_types_Result_05a9ac21::C0(__f0) => {
v_160 = __f0.clone();
t_161 = v_160.f_0.clone();
t_162 = a0.f_0.clone();
t_163 = t_162.f_2.clone();
t_164 = x_1.f_0.clone();
t_165 = v_160.f_2.clone();
t_166 = v_160.f_1.clone();
t_167 = Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C1(t_166)) };
t_168 = Tstrata_types_ReadResult { f_0: t_161, f_1: t_163, f_2: t_164, f_3: t_165, f_4: t_167 };
t_169 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_168)) };
t_170 = x_158.f_1.clone();
t_171 = t_170.f_4.clone();
r_176 = Tstd_Tuple2_ffa61582 { f_0: t_169, f_1: t_171 };
}
__nm_Tstrata_types_Result_05a9ac21::C1(__f0) => {
v_172 = __f0.clone();
t_173 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_172)) };
t_174 = x_158.f_1.clone();
t_175 = t_174.f_4.clone();
r_176 = Tstd_Tuple2_ffa61582 { f_0: t_173, f_1: t_175 };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
r_180 = r_177;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_178 = __f0.clone();
t_179 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_178)) };
r_180 = Tstd_Tuple2_ffa61582 { f_0: t_179, f_1: a6 };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_180;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_181 = __f0.clone();
t_182 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_183 = a1.f_0.clone();
t_184 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_183));
t_185 = __nm_cat(&*(t_184), &*(Arc::<str>::from(" has no parameter ")));
t_186 = __nm_cat(&*(t_185), &*(v_181));
t_187 = k_strata_kernel_intent_DomainError_new_996df661_u(t_182, t_186);
t_188 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_187)) };
r_189 = Tstd_Tuple2_ffa61582 { f_0: t_188, f_1: a6 };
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
return r_190;
}

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_Resolved {
let mut t_0: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_1: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut x_2: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_9: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_10: i64 = 0i64;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_14: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_15: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u8 = 0u8;
let mut t_18: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_19: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_20: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_21: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_22: i64 = 0i64;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_25: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_26: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_27: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_31: Tstd_Tuple2_eb5678cb = Tstd_Tuple2_eb5678cb::__nm_zero();
let mut t_32: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut r_33: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_34: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_35: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_36: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_42: u8 = 0u8;
let mut v_43: i64 = 0i64;
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: i64 = 0i64;
let mut v_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_47: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_48: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut r_49: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut v_50: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_51: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_1 = __f0.clone();
x_2 = k_strata_kernel_query_plan_operand_value_8b39809b_u(v_1, a1, a2);
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_36 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = v_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_35 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_query_plan_keyable_0352fa7a(v_3.clone());
if (t_5) != 0 {
t_6 = Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
t_7 = k_strata_kernel_query_plan_exactly_bd4f468e(v_3);
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_9 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_8)) };
} else {
r_9 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}
r_35 = r_9;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_10 = __f0.clone();
t_11 = k_strata_kernel_query_plan_keyable_0352fa7a(v_3.clone());
if (t_11) != 0 {
t_12 = Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
t_13 = k_strata_kernel_query_plan_exactly_bd4f468e(v_3);
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_15 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_14)) };
} else {
r_15 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}
r_35 = r_15;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_query_plan_keyable_0352fa7a(v_3.clone());
if (t_17) != 0 {
t_18 = Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
t_19 = k_strata_kernel_query_plan_exactly_bd4f468e(v_3);
t_20 = { let mut __t = t_18; let __v = t_19; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_21 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_20)) };
} else {
r_21 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}
r_35 = r_21;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_query_plan_keyable_0352fa7a(v_3.clone());
if (t_23) != 0 {
t_24 = Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
t_25 = k_strata_kernel_query_plan_exactly_bd4f468e(v_3);
t_26 = { let mut __t = t_24; let __v = t_25; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_27 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_26)) };
} else {
r_27 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}
r_35 = r_27;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_28 = __f0.clone();
t_29 = k_strata_kernel_query_plan_keyable_0352fa7a(v_3.clone());
if (t_29) != 0 {
t_30 = Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
t_31 = k_strata_kernel_query_plan_exactly_bd4f468e(v_3);
t_32 = { let mut __t = t_30; let __v = t_31; __nm_push("strata.kernel.query_plan.resolve", &mut __t, __v); __t };
r_33 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_32)) };
} else {
r_33 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_34 = __f0.clone();
r_35 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
r_51 = r_36;
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_37 = __f0.clone();
r_51 = k_strata_kernel_query_plan_list_streams_b3851882(v_37);
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = k_std_map_get_ede6dc89_u(t_39, a1, v_38);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_49 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_41 = __f0.clone();
{ let __nm_s = v_41;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_48 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_42 = __f0.clone();
r_48 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_43 = __f0.clone();
r_48 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_44 = __f0.clone();
r_48 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_45 = __f0.clone();
r_48 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_46 = __f0.clone();
r_48 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_47 = __f0.clone();
r_48 = k_strata_kernel_query_plan_list_streams_b3851882(v_47);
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
r_51 = r_49;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_50 = __f0.clone();
r_51 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u(v_50, a1, a2);
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

pub fn k_strata_kernel_query_plan_scalar_669f4979(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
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
let mut t_3: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut t_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_27: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_37: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_38: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_39: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_42: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_43: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_44: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_45: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_46: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut x_47: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8> = (Arc::new(|_p0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>);
let mut t_51: u8 = 0u8;
let mut r_52: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_55: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_58: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_60: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_61: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut x_62: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_65: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8> = (Arc::new(|_p0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>);
let mut t_66: u8 = 0u8;
let mut r_67: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_68: Arc<str> = Arc::<str>::from("");
let mut r_69: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_71: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_72: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_74: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_75: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut r_76: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut r_78: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), a1.clone());
t_1 = Arc::new(Vec::<Tstrata_kernel_query_plan_QueryPlan>::new());
x_2 = { let mut __t = t_1; let __v = x_0; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
t_3 = a1.f_8.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
t_4 = a1.f_4.clone();
t_5 = __nm_bofu((((t_4.len() as u64)) as u128));
t_6 = Big::S(0i64);
t_7 = __nm_beq(t_5, t_6);
if (t_7) != 0 {
r_21 = 1u8;
} else {
t_8 = a1.f_4.clone();
t_9 = __nm_bofu((((t_8.len() as u64)) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_beq(t_9, t_10);
if (t_11) != 0 {
t_12 = a1.f_4.clone();
t_13 = Big::S(0i64);
t_14 = __nm_bofu((((t_12.len() as u64)) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_13.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.sound_plans", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_15 = t_12[__nm_ix(((__nm_btos(t_13)) as u64))].clone();
t_16 = t_15.f_0.clone();
t_17 = __nm_seq(&*(t_16), &*(Arc::<str>::from("$id")));
t_18 = t_15.f_1.clone();
t_19 = ((t_18) ^ (1u8));
r_20 = ((t_17) & (t_19));
} else {
r_20 = 0u8;
}
r_21 = r_20;
}
if (r_21) != 0 {
t_22 = a1.f_2.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_75 = x_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_25 = a0.f_1.clone();
t_26 = a1.f_1.clone();
t_27 = k_std_map_get_72d7be2b_u(t_24, t_25, t_26);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_74 = x_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_28 = __f0.clone();
t_29 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_30 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_23, t_29);
t_31 = x_2;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.query_plan.sound_plans");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
t_36 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_32, a1.clone());
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_51a4190c::C0 => {
r_73 = t_31;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_37 = __f0.clone();
t_38 = v_37.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_39 = __f0.clone();
t_40 = v_37.f_0.clone();
t_41 = k_strata_kernel_query_plan_indexable_e8945287_u(v_28.clone(), t_40);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_42 = __f0.clone();
t_43 = v_42.f_0.clone();
t_44 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_39)) };
t_45 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
t_46 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_43, f_1: t_44, f_2: t_45 };
x_47 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_46)) };
t_50 = { let __c0 = x_47.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_48(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>) };
t_51 = k_std_array_any_cd89bbec_u(t_50, t_31.clone());
if (t_51) != 0 {
r_52 = t_31;
} else {
r_52 = { let mut __t = t_31; let __v = x_47; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_53 = __f0.clone();
r_54 = t_31;
}
_ => {
__nm_trap();
}
}
}
r_72 = r_54;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_55 = __f0.clone();
t_56 = v_37.f_0.clone();
t_57 = k_strata_kernel_query_plan_indexable_e8945287_u(v_28.clone(), t_56);
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_0.clone();
t_60 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
t_61 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_59, f_1: v_55, f_2: t_60 };
x_62 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_61)) };
t_65 = { let __c0 = x_62.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_63(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>) };
t_66 = k_std_array_any_cd89bbec_u(t_65, t_31.clone());
if (t_66) != 0 {
r_67 = t_31;
} else {
r_67 = { let mut __t = t_31; let __v = x_62; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_68 = __f0.clone();
r_69 = t_31;
}
_ => {
__nm_trap();
}
}
}
r_72 = r_69;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_72 = t_31;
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
t_31 = r_73;
t_33 = (t_33).wrapping_add(1u64);
}
r_74 = t_31;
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
r_76 = r_75;
} else {
r_76 = x_2;
}
r_78 = r_76;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_77 = __f0.clone();
r_78 = x_2;
}
_ => {
__nm_trap();
}
}
}
return r_78;
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_48(mut cp_49: Tstrata_kernel_query_plan_QueryPlan, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
return k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(a0, cp_49);
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_63(mut cp_64: Tstrata_kernel_query_plan_QueryPlan, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
return k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(a0, cp_64);
}

pub fn k_strata_kernel_query_plan_start_of_a78a3ee4_u(mut a0: Tstrata_kernel_query_plan_PlanOrder, mut a1: Tstd_Option_05b8896e) -> Tstd_Option_9f82d4c6 {
let mut t_0: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut v_1: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_3: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut v_4: u8 = 0u8;
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: u8 = 0u8;
let mut r_7: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut v_8: u32 = 0u32;
let mut v_9: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut v_10: u8 = 0u8;
let mut t_11: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: u8 = 0u8;
let mut t_14: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut r_15: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut r_16: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut r_17: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_0 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C0) };
r_17 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_0)) };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_3 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C1(v_2)) };
r_7 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_3)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_4 = __f0.clone();
r_7 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C0) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_7 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C0) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_7;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_8 = __f0.clone();
r_16 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C0) };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_15 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C0) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_10 = __f0.clone();
t_11 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C2(v_9)) };
r_15 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_11)) };
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C2(v_9)) };
r_15 = Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_14)) };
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
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_query_plan_stream_start_bd5cca96_u(mut a0: Tstrata_kernel_query_plan_Start, mut a1: Tstrata_types_IndexBound) -> Tstd_Option_7793767e {
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut v_3: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_4: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Start::C0 => {
r_4 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}
__nm_Tstrata_kernel_query_plan_Start::C1(__f0) => {
v_0 = __f0.clone();
t_1 = a1.f_0.clone();
t_2 = Tstrata_types_IndexPosition { f_0: t_1, f_1: v_0 };
r_4 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_2)) };
}
__nm_Tstrata_kernel_query_plan_Start::C2(__f0) => {
v_3 = __f0.clone();
r_4 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_query_plan_tighter_lower_fd646137_u(mut a0: Tstd_Option_34ed3045, mut a1: Tstrata_types_IndexBound) -> Tstrata_types_IndexBound {
let mut v_0: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut r_8: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_9: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_34ed3045::C0 => {
r_9 = a1;
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
v_0 = __f0.clone();
t_1 = a1.f_0.clone();
t_2 = v_0.f_0.clone();
x_3 = k_strata_types_Value_cmp_bb1e0072_u(t_1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_8 = v_0;
}
__nm_Tstd_Ordering::C1 => {
t_4 = v_0.f_0.clone();
t_5 = v_0.f_1.clone();
t_6 = a1.f_1.clone();
t_7 = ((t_5) & (t_6));
r_8 = Tstrata_types_IndexBound { f_0: t_4, f_1: t_7 };
}
__nm_Tstd_Ordering::C2 => {
r_8 = a1;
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

pub fn k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(mut a0: Tstd_Option_34ed3045, mut a1: Tstrata_types_IndexBound) -> Tstrata_types_IndexBound {
let mut v_0: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut r_8: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut r_9: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_34ed3045::C0 => {
r_9 = a1;
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
v_0 = __f0.clone();
t_1 = a1.f_0.clone();
t_2 = v_0.f_0.clone();
x_3 = k_strata_types_Value_cmp_bb1e0072_u(t_1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_8 = a1;
}
__nm_Tstd_Ordering::C1 => {
t_4 = v_0.f_0.clone();
t_5 = v_0.f_1.clone();
t_6 = a1.f_1.clone();
t_7 = ((t_5) & (t_6));
r_8 = Tstrata_types_IndexBound { f_0: t_4, f_1: t_7 };
}
__nm_Tstd_Ordering::C2 => {
r_8 = v_0;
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

pub fn k_strata_kernel_query_plan_within_a5d8d58c_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_IndexBound, mut a2: Tstrata_types_IndexBound) -> u8 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
t_0 = a1.f_0.clone();
t_1 = k_strata_types_Value_cmp_bb1e0072_u(a0.clone(), t_0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_2 = a1.f_1.clone();
}
__nm_Tstd_Ordering::C2 => {
r_2 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = a2.f_0.clone();
t_5 = k_strata_types_Value_cmp_bb1e0072_u(a0, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_6 = a2.f_1.clone();
}
__nm_Tstd_Ordering::C2 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
return ((x_3) & (x_7));
}

pub fn k_strata_kernel_query_plan_wrong_cursor_001d6ac0(mut a0: u8) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
return Tstrata_types_DomainError { f_0: t_0, f_1: Arc::<str>::from("the cursor is not one this query issued"), f_2: t_1, f_3: t_2 };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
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
let mut v_15: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_16: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_17: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_18: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Big = Big::default();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_38: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_39: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut v_43: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_45: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_46: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_47: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_48: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_49: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_50: u8 = 0u8;
let mut t_51: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_52: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_55: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_59: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_60: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_63: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_64: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut v_68: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_69: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_70: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_71: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_72: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_73: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_74: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_77: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_79: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_80: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_82: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_83: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_84: Tstd_Option_bef930c9 = Tstd_Option_bef930c9::__nm_zero();
let mut t_85: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_89: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_90: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_94: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_95: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_96: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut t_97: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_100: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut r_101: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a2.f_0.clone();
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_4, Arc::<str>::from("snapshot is of another tenant"));
r_101 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_5)) };
} else {
t_6 = a0.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("no such tenant"));
r_100 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a2.f_0.clone();
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_11);
if (t_12) != 0 {
t_13 = a0.f_2.clone();
x_14 = Tstrata_kernel_rules_Lookup { f_0: v_9.clone(), f_1: t_13 };
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
v_18 = __f3.clone();
r_96 = k_strata_kernel_query_plan_read_named_7b252a27_u(x_14, v_15, v_16, v_17, v_18, a2, a3);
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = v_9.f_5.clone();
t_22 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_23 = __nm_bofu((((v_20.len() as u64)) as u128));
t_24 = __nm_blt(t_22, t_23);
if (t_24) != 0 {
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_26 = __nm_bofu((((v_20.len() as u64)) as u128));
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(" ids in one read is more than the maximum of ")));
t_29 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(&*(t_28), &*(t_30));
t_32 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_31);
r_95 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_32)) };
} else {
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = t_21.f_1.clone();
t_35 = k_std_map_has_603daa88_u(t_33, t_34, v_19.clone());
if (t_35) != 0 {
t_36 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_37 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_36)) };
t_38 = t_37;
t_40 = 0u64;
t_41 = (v_20.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.read.read_with_stats");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = v_20[__nm_ix(t_40)].clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_14.clone(), v_19.clone(), t_39);
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_45 = __f0.clone();
{ let __nm_s = v_45;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_55 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_43)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_46 = __f0.clone();
t_47 = a2.f_1.clone();
t_48 = a2.f_3.clone();
t_49 = k_strata_kernel_read_visible_in_a16c2a52_u(x_14.clone(), t_47, v_46.clone(), t_48);
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_50 = __f0.clone();
if (v_50) != 0 {
t_51 = { let mut __t = v_43; let __v = v_46; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_52 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_51)) };
} else {
r_52 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_43)) };
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_53 = __f0.clone();
r_54 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_53)) };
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
r_57 = r_55;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_56 = __f0.clone();
r_57 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_58 = __f0.clone();
r_59 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
t_38 = r_59;
t_40 = (t_40).wrapping_add(1u64);
}
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_60 = __f0.clone();
t_61 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_62 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_61)) };
t_63 = t_62;
t_65 = 0u64;
t_66 = (v_60.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.read.read_with_stats");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = v_60[__nm_ix(t_65)].clone();
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_68 = __f0.clone();
t_69 = a2.f_1.clone();
t_70 = a2.f_1.clone();
t_71 = k_strata_kernel_rules_roles_of_b70b3808_u(v_9.clone(), t_70);
t_72 = a2.f_3.clone();
t_73 = k_strata_kernel_read_redact_690b229f_u(x_14.clone(), t_69, t_71, t_72, t_64);
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_74 = __f0.clone();
t_75 = { let mut __t = v_68; let __v = v_74; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_77 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_75)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_76 = __f0.clone();
r_77 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_76)) };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_78 = __f0.clone();
r_79 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_78)) };
}
_ => {
__nm_trap();
}
}
}
t_63 = r_79;
t_65 = (t_65).wrapping_add(1u64);
}
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_80 = __f0.clone();
t_81 = v_9.f_2.clone();
t_82 = t_21.f_0.clone();
t_83 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) };
t_84 = Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C0) };
t_85 = Tstrata_types_ReadResult { f_0: v_80, f_1: t_81, f_2: t_82, f_3: t_83, f_4: t_84 };
r_87 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_85)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_87;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_88 = __f0.clone();
r_89 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_89;
} else {
t_90 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_91 = v_19.f_0.clone();
t_92 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_91));
t_93 = k_strata_kernel_intent_DomainError_new_996df661_u(t_90, t_92);
r_94 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_93)) };
}
r_95 = r_94;
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
r_99 = r_96;
} else {
t_97 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_98 = k_strata_kernel_intent_DomainError_new_996df661_u(t_97, Arc::<str>::from("no such tenant"));
r_99 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_98)) };
}
r_100 = r_99;
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
return r_101;
}

pub fn k_strata_kernel_read_redact_690b229f_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Record) -> Tstrata_types_Result_41d419d2 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_9: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_11: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_12: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_13: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_14: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_15: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_19: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut v_24: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_30: u8 = 0u8;
let mut x_31: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_35: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_36: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_37: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_42: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_43: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_44: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_46: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut x_47: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_48: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_52: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut v_57: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_58: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_61: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_63: u8 = 0u8;
let mut x_64: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_65: u8 = 0u8;
let mut t_66: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_68: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_69: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_70: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_74: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_75: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_76: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_77: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_79: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_80: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: u8 = 0u8;
let mut t_84: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_88: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_89: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_90: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_91: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_92: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_93: u64 = 0u64;
let mut t_94: u64 = 0u64;
let mut t_96: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_97: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_98: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_100: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_101: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_102: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
t_0 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_1 = k_strata_types_Principal_eq_daf11ec5_u(a1.clone(), t_0);
if (t_1) != 0 {
r_102 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
t_2 = a0.f_0.clone();
t_3 = t_2.f_5.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = t_3.f_1.clone();
t_6 = a4.f_1.clone();
t_7 = k_std_map_get_72d7be2b_u(t_4, t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_101 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_8 = __f0.clone();
t_9 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_11 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_12 = k_std_map_empty_a5915e25();
t_13 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_14 = Tstrata_kernel_expr_Env { f_0: t_9, f_1: t_10, f_2: t_11, f_3: t_12, f_4: a3, f_5: a1, f_6: a2, f_7: t_13 };
t_15 = v_8.f_2.clone();
t_16 = k_std_map_values_e3472a93(t_15);
t_17 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_18 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_17)) };
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_16.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_16[__nm_ix(t_21)].clone();
{ let __nm_s = t_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_24 = __f0.clone();
t_25 = t_20.f_6.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_44 = t_19;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = a4.f_6.clone();
t_29 = t_20.f_0.clone();
t_30 = k_std_map_has_2134c802_u(t_27, t_28, t_29);
if (t_30) != 0 {
x_31 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_26.clone(), x_14.clone());
{ let __nm_s = x_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_32 = __f0.clone();
if (v_32) != 0 {
r_35 = t_19;
} else {
t_33 = t_20.f_0.clone();
t_34 = { let mut __t = v_24; let __v = t_33; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_35 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_34)) };
}
r_42 = r_35;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_26, x_14.clone());
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_38 = t_20.f_0.clone();
t_39 = { let mut __t = v_24; let __v = t_38; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_41 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_39)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C1(v_40)) };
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
r_43 = t_19;
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_45 = __f0.clone();
r_46 = t_19;
}
_ => {
__nm_trap();
}
}
}
t_19 = r_46;
t_21 = (t_21).wrapping_add(1u64);
}
x_47 = t_19;
t_48 = v_8.f_2.clone();
t_49 = k_std_map_values_e3472a93(t_48);
t_50 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_51 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_50)) };
t_52 = t_51;
t_54 = 0u64;
t_55 = (t_49.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_49[__nm_ix(t_54)].clone();
{ let __nm_s = t_52.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_57 = __f0.clone();
t_58 = t_53.f_6.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_77 = t_52;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_59 = __f0.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_61 = a4.f_6.clone();
t_62 = t_53.f_0.clone();
t_63 = k_std_map_has_2134c802_u(t_60, t_61, t_62);
if (t_63) != 0 {
x_64 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_59.clone(), x_14.clone());
{ let __nm_s = x_64;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_65 = __f0.clone();
if (v_65) != 0 {
r_68 = t_52;
} else {
t_66 = t_53.f_0.clone();
t_67 = { let mut __t = v_57; let __v = t_66; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_68 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_67)) };
}
r_75 = r_68;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_69 = __f0.clone();
t_70 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_59, x_14.clone());
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_71 = t_53.f_0.clone();
t_72 = { let mut __t = v_57; let __v = t_71; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_74 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_72)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_73 = __f0.clone();
r_74 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C1(v_73)) };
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
r_76 = r_75;
} else {
r_76 = t_52;
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_78 = __f0.clone();
r_79 = t_52;
}
_ => {
__nm_trap();
}
}
}
t_52 = r_79;
t_54 = (t_54).wrapping_add(1u64);
}
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_80 = __f0.clone();
t_81 = __nm_bofu((((v_80.len() as u64)) as u128));
t_82 = Big::S(0i64);
t_83 = __nm_beq(t_81, t_82);
if (t_83) != 0 {
r_98 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
t_84 = a4.f_0.clone();
t_85 = a4.f_1.clone();
t_86 = a4.f_2.clone();
t_87 = a4.f_3.clone();
t_88 = a4.f_4.clone();
t_89 = a4.f_5.clone();
t_90 = a4.f_6.clone();
t_91 = t_90;
t_93 = 0u64;
t_94 = (v_80.len() as u64);
'l_L_95: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_93) >= (t_94)) as u8)) != 0 {
break 'l_L_95;
} else {
}
t_92 = v_80[__nm_ix(t_93)].clone();
t_96 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_remove_2e3a8cee_u(t_96, t_91, t_92);
t_93 = (t_93).wrapping_add(1u64);
}
t_97 = Tstrata_types_Record { f_0: t_84, f_1: t_85, f_2: t_86, f_3: t_87, f_4: t_88, f_5: t_89, f_6: t_91 };
r_98 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(t_97)) };
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_99 = __f0.clone();
r_100 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
return r_102;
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

