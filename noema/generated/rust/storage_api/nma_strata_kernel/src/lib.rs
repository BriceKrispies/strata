#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_char::*;
use nma_std_cmp::*;
use nma_std_crypto::*;
use nma_std_eq::*;
use nma_std_int::*;
use nma_std_set::*;
use nma_std_str_cyc_1::*;
use nma_std_str_cyc_2::*;
use nma_std_utf8::*;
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
pub fn __nm_zero() -> Self { __nm_c89ca33b24182fe79() }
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
pub fn __nm_zero() -> Self { __nm_ca05056f23871c564() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_59b01493 {
C0,
C1(Tstrata_kernel_model_core_tenant_rule_language_Record),
}
#[derive(Clone)]
pub struct Tstd_Option_59b01493 { pub v: Arc<__nm_Tstd_Option_59b01493> }

impl Tstd_Option_59b01493 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cbb0a8aa7379e001d() }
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
pub fn __nm_zero() -> Self { __nm_c5ec0a693e96fd3c1() }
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
pub fn __nm_zero() -> Self { __nm_c748d5846b8237367() }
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
pub fn __nm_zero() -> Self { __nm_c2204d3ecf77bfbc6() }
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
pub fn __nm_zero() -> Self { __nm_c47e228dc861c67ea() }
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
pub fn __nm_zero() -> Self { __nm_ca27f583841fead17() }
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
pub fn __nm_zero() -> Self { __nm_c9d373b63f6c42c90() }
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
pub fn __nm_zero() -> Self { __nm_c81b90d32d0bbff26() }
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
pub fn __nm_zero() -> Self { __nm_ca5c460900df92390() }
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
pub fn __nm_zero() -> Self { __nm_cf22da2df691ccc87() }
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
pub fn __nm_zero() -> Self { __nm_c969d2bfe37756acf() }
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
pub struct Tstrata_kernel_model_TypeConstraintViolation {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
}

impl Tstrata_kernel_model_TypeConstraintViolation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_TypeConstraintViolation { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Env {
pub f_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>,
pub f_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>,
pub f_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>,
pub f_3: Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>,
pub f_4: Arc<dyn Fn(u8) -> i64>,
pub f_5: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>,
pub f_6: Arc<dyn Fn(Arc<String>) -> u8>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Env {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Env { f_0: (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>), f_1: (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>), f_2: (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>), f_3: (Arc::new(|_p0: Arc<String>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>), f_4: (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>), f_5: (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>), f_6: (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_model_core_tenant_rule_language_Record {
pub f_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>,
pub f_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>,
}

impl Tstrata_kernel_model_core_tenant_rule_language_Record {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>), f_1: (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>) } }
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
pub fn __nm_zero() -> Self { __nm_c9bd4ad998a21d944() }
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
pub fn __nm_zero() -> Self { __nm_ce452cf717c83a965() }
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
pub fn __nm_zero() -> Self { __nm_c5581865b997b95ce() }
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
pub fn __nm_zero() -> Self { __nm_cd13f80275934f8c2() }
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
pub fn __nm_zero() -> Self { __nm_c8f2f6d5f4c4b3801() }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Stream {
pub f_0: Tstrata_types_IndexBound,
pub f_1: Tstrata_types_IndexBound,
pub f_2: Tstd_Option_7793767e,
pub f_3: Arc<Vec<Tstrata_types_Record>>,
pub f_4: Big,
pub f_5: u8,
}

impl Tstrata_kernel_query_plan_Stream {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Stream { f_0: Tstrata_types_IndexBound { f_0: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_1: 0u8 }, f_1: Tstrata_types_IndexBound { f_0: Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) }, f_1: 0u8 }, f_2: Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) }, f_3: Arc::new(Vec::new()), f_4: Big::default(), f_5: 0u8 } }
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
pub struct Tstrata_kernel_rules_Lookup {
pub f_0: Tstrata_types_TenantState,
pub f_1: Tstrata_types_Coverage,
}

impl Tstrata_kernel_rules_Lookup {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } } }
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
pub enum __nm_Tstrata_types_Result_7a93bc8b {
C0(Tstrata_types_ObjectTypeId),
C1(Tstrata_kernel_model_TypeConstraintViolation),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_7a93bc8b { pub v: Arc<__nm_Tstrata_types_Result_7a93bc8b> }

impl Tstrata_types_Result_7a93bc8b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_7ece02a5 {
C0(Tstd_Option_59b01493),
C1(Tstrata_types_EvalError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_7ece02a5 { pub v: Arc<__nm_Tstrata_types_Result_7ece02a5> }

impl Tstrata_types_Result_7ece02a5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) })) } }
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
pub enum __nm_Tstrata_types_Result_b389dc1d {
C0(Tstrata_types_FieldId),
C1(Tstrata_kernel_model_TypeConstraintViolation),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_b389dc1d { pub v: Arc<__nm_Tstrata_types_Result_b389dc1d> }

impl Tstrata_types_Result_b389dc1d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(Tstrata_types_FieldId { f_0: Arc::new(String::new()) })) } }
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

pub fn k_std_Tuple2_eq_4a1ef9e1_l_0(mut cp_8: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstd_Tuple2_3e60253a| -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> { k_std_Tuple2_eq_4a1ef9e1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_1(mut cp_6: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut cp_7: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>, mut a0: Tstd_Tuple2_3e60253a) -> Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Tuple2_3e60253a| -> u8 { k_std_Tuple2_eq_4a1ef9e1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e60253a) -> u8>) };
}

pub fn k_std_Tuple2_eq_4a1ef9e1_l_2(mut cp_3: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut cp_4: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>, mut cp_5: Tstd_Tuple2_3e60253a, mut a0: Tstd_Tuple2_3e60253a) -> u8 {
return k_std_Tuple2_eq_4a1ef9e1_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_std_Tuple2_eq_4a1ef9e1_u(mut a0: Arc<dyn Fn(Tstrata_types_CmpOp) -> Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>>, mut a1: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>>, mut a2: Tstd_Tuple2_3e60253a, mut a3: Tstd_Tuple2_3e60253a) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_CmpOp) -> u8>;
let mut t_1: u8;
let mut r_3: u8;
t_0 = (&*(a0))(a2.f_0);
t_1 = (&*(t_0))(a3.f_0);
if (t_1) != 0 {
let mut t_2: Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>;
t_2 = (&*(a1))(a2.f_1);
r_3 = (&*(t_2))(a3.f_1);
} else {
r_3 = 0u8;
}
return r_3;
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

pub fn k_std_array_bsearch_b81fc6a1_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a3: Tstrata_types_FieldId) -> Big {
let mut t_0: Big;
let mut t_1: i64;
let mut t_2: i64;
t_0 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("std.array.bsearch", &*{"i64 out of range"});
} else {
}
t_1 = ((__nm_btos(t_0)) as i64);
t_2 = k_std_array_bsearch_go_3e771657_u(a0, a1, a2, a3, (0u64 as i64), t_1);
return __nm_bofs(((t_2) as i128));
}

pub fn k_std_array_bsearch_go_3e771657_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a3: Tstrata_types_FieldId, mut a4: i64, mut a5: i64) -> i64 {
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
let mut t_0: u8;
let mut r_10: i64;
t_0 = (((a5) <= (a4)) as u8);
if (t_0) != 0 {
let mut t_1: i64;
t_1 = ((0u64 as i64)).wrapping_sub(a4);
r_10 = (t_1).wrapping_sub((1u64 as i64));
} else {
let mut t_2: i64;
let mut x_3: i64;
let mut t_4: Tstd_Tuple2_c9bbe0e9;
let mut t_5: Tstrata_types_FieldId;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>;
let mut t_7: Tstd_Ordering;
let mut r_9: i64;
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
let mut tcp_a3: Tstrata_types_FieldId;
let mut tcp_a4: i64;
let mut tcp_a5: i64;
t_2 = (a4).wrapping_add(a5);
if (((((2u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("std.array.bsearch_go", &*{"division by zero"});
} else {
}
if ((((((t_2) == ((9223372036854775808u64 as i64))) as u8)) & (((((2u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("std.array.bsearch_go", &*{"signed division overflow"});
} else {
}
x_3 = ((t_2) / ((2u64 as i64)));
if (((((a2.len() as u64)) <= (((x_3) as u64))) as u8)) != 0 {
__nm_fail("std.array.bsearch_go", &*{"array: out of bounds"});
} else {
}
t_4 = a2[__nm_ix(((x_3) as u64))].clone();
t_5 = (&*(a1.clone()))(t_4);
t_6 = (&*(a0.clone()))(t_5);
t_7 = (&*(t_6))(a3.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
let mut t_8: i64;
t_8 = (x_3).wrapping_add((1u64 as i64));
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_8;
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
r_9 = x_3;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_3;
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
r_10 = r_9;
}
return r_10;
}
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

pub fn k_std_array_filter_59a5e8fa_u_kb0d60501() -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> { __NM_KS.with(|k| __nm_kget(&k.k_std_array_filter_59a5e8fa_u_kb0d60501, k_std_array_filter_59a5e8fa_u_kb0d60501__nm_init)) }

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
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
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
__nm_fail("std.eq.array", &*{"array: out of bounds"});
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

pub fn k_std_map_empty_c746780d() -> Tstd_Map_1853843c { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_c746780d, k_std_map_empty_c746780d__nm_init)) }

fn k_std_map_empty_c746780d_k70ac766d__nm_init() -> Tstd_Map_1853843c {
let mut t_0: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_c9bbe0e9>::new());
return Tstd_Map_1853843c { f_0: t_0 };
}

pub fn k_std_map_empty_c746780d_k70ac766d() -> Tstd_Map_1853843c { __NM_KS.with(|k| __nm_kget(&k.k_std_map_empty_c746780d_k70ac766d, k_std_map_empty_c746780d_k70ac766d__nm_init)) }

pub fn k_std_map_entries_192c32de(mut a0: Tstd_Map_1853843c) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
return a0.f_0;
}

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
__nm_fail("std.map.get", &*{"array: out of bounds"});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_c7491922 { v: Arc::new(__nm_Tstd_Option_c7491922::C1(t_5.f_1)) };
} else {
r_6 = __nm_ca27f583841fead17();
}
return r_6;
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
__nm_fail("std.map.insert", &*{"array: out of bounds"});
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

pub fn k_std_map_search_39e94165_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> Tstrata_types_FieldId { k_std_fst_f0eba4ae(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>) };
t_1 = k_std_map_entries_192c32de(a1);
return k_std_array_bsearch_b81fc6a1_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(mut a0: u8) -> Arc<String> {
return __nm_te81c311aa928f18e();
}

pub fn k_strata_kernel_automation_automation_name_41922c09(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<String>;
let mut t_1: u8;
let mut r_9: Tstd_Option_ac72a09a;
x_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.f_0.clone(), x_0.clone());
if (t_1) != 0 {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u64;
let mut t_8: Arc<String>;
t_2 = __nm_bofu(((__nm_sblen(&*{x_0.as_str()})) as u128));
t_3 = __nm_bofu(((__nm_sblen(&*{a0.f_0.as_str()})) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*{x_0})) as u128));
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.f_0.as_str()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{"str.slice: range out of bounds"});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_0.as_str()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_0.as_str()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{"str.slice: not on character boundaries"});
} else {
}
t_8 = __nm_sslice(&*{a0.f_0}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
r_9 = __nm_ce976b50b3a22bcf2();
}
return r_9;
}

pub fn k_strata_kernel_automation_automation_role_d889f745_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Tstd_Option_c3522f9c {
let mut t_0: Tstd_Option_ac72a09a;
let mut r_11: Tstd_Option_c3522f9c;
t_0 = k_strata_kernel_automation_automation_name_41922c09(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = __nm_c983bbe54bab08cd4();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1: Arc<String>;
let mut r_10: Tstd_Set_a4e5261e;
v_1 = __f0;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_10 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_2: Tstd_Map_2d8a65c3;
let mut t_3: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_4: Tstrata_types_WorkflowId;
let mut t_5: Tstd_Option_83b42bd5;
let mut r_9: Tstd_Set_a4e5261e;
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_4 = Tstrata_types_WorkflowId { f_0: v_1 };
t_5 = k_std_map_get_6bbdd595_u(t_3, v_2, t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83b42bd5::C0 => {
r_9 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
let mut v_6: Tstrata_types_AutomationDef;
let mut r_8: Tstd_Set_a4e5261e;
v_6 = __f0;
{ let __nm_s = v_6.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_8 = v_6.f_2.f_0;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
r_8 = k_std_set_empty_1c7e9b02();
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
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_11 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(r_10)) };
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_kernel_canon_canonical_json_57023ca2(mut a0: Tstrata_types_Json) -> Arc<String> {
return k_strata_kernel_canon_write_canonical_25f49973_u(a0, __nm_t3776096e9733584b());
}

pub fn k_strata_kernel_canon_hash_bytes_fa5251c7(mut a0: Arc<Vec<u8>>) -> Arc<String> {
return k_std_crypto_sha256_hex_cef905c1(a0);
}

pub fn k_strata_kernel_canon_write_canonical_25f49973_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Arc<String> {
let mut r_20: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_20 = __nm_cat(a1, &*{"null"});
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
let mut r_1: Arc<String>;
v_0 = __f0;
if (v_0) != 0 {
r_1 = __nm_cat(a1, &*{"true"});
} else {
r_1 = __nm_cat(a1, &*{"false"});
}
r_20 = r_1;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_20 = __nm_cat(a1, &*{v_2});
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_3: Arc<String>;
let mut t_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_3)) };
t_5 = k_strata_kernel_json_text_9f83c7e0(t_4);
r_20 = __nm_cat(a1, &*{t_5});
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_6: Arc<Vec<Tstrata_types_Json>>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df812b3d;
let mut t_9: Tstd_Tuple2_df812b3d;
let mut t_11: u64;
let mut t_12: u64;
let mut x_16: Tstd_Tuple2_df812b3d;
v_6 = __f0;
t_7 = __nm_cat(a1, &*{"["});
t_8 = Tstd_Tuple2_df812b3d { f_0: t_7, f_1: 1u8 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (v_6.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.canon.write_canonical");
let mut t_10: Tstrata_types_Json;
let mut r_14: Arc<String>;
let mut t_15: Arc<String>;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = v_6[__nm_ix(t_11)].clone();
if (t_9.f_1) != 0 {
r_14 = t_9.f_0;
} else {
r_14 = __nm_cat(t_9.f_0, &*{","});
}
t_15 = k_strata_kernel_canon_write_canonical_25f49973_u(t_10, r_14);
t_9 = Tstd_Tuple2_df812b3d { f_0: t_15, f_1: 0u8 };
t_11 = (t_11).wrapping_add(1u64);
}
x_16 = t_9;
r_20 = __nm_cat(x_16.f_0, &*{"]"});
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_17: Tstd_Map_3e2222ea;
let mut t_18: Tstrata_types_Json;
let mut t_19: Arc<String>;
v_17 = __f0;
t_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_17)) };
t_19 = k_strata_kernel_json_text_9f83c7e0(t_18);
r_20 = __nm_cat(a1, &*{t_19});
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_debug_bool_a84b00b3(mut a0: u8) -> Arc<String> {
let mut r_0: Arc<String>;
if (a0) != 0 {
r_0 = __nm_t604a7d77e9238547();
} else {
r_0 = __nm_tb4fa2cc3b3605c12();
}
return r_0;
}

pub fn k_strata_kernel_debug_i64_83d260ae(mut a0: i64) -> Arc<String> {
let mut t_0: Big;
t_0 = __nm_bofs(((a0) as i128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_str_366768f8(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Arc<String>;
let mut t_3: u64;
let mut t_4: u64;
let mut t_59: Arc<String>;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = __nm_t3776096e9733584b();
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.debug.str");
let mut t_2: u32;
let mut t_56: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_57: Big;
let mut t_58: Arc<String>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_56 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_6(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_57 = k_std_char_code_b1b749bb(t_2);
t_58 = (&*(t_56))(t_57);
t_1 = __nm_cat(t_1, &*{t_58});
t_3 = (t_3).wrapping_add(1u64);
}
t_59 = __nm_cat(__nm_t342967f5872e9640(), &*{t_1});
return __nm_cat(t_59, &*{"\""});
}

fn k_strata_kernel_debug_str_366768f8_k27edc633__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_debug_str_366768f8_k27edc633() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_str_366768f8_k27edc633, k_strata_kernel_debug_str_366768f8_k27edc633__nm_init)) }

pub fn k_strata_kernel_debug_str_366768f8_l_27(mut a0: Big) -> Arc<String> {
let mut t_28: Big;
let mut t_29: u8;
let mut r_43: Arc<String>;
let mut slf: Arc<dyn Fn(Big) -> Arc<String>>;
slf = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_28 = Big::S(16i64);
t_29 = __nm_blt(a0.clone(), t_28);
if (t_29) != 0 {
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Big;
let mut t_32: u8;
let mut r_35: Big;
let mut t_36: Arc<Vec<Big>>;
t_30 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_31 = Big::S(10i64);
t_32 = __nm_blt(a0.clone(), t_31);
if (t_32) != 0 {
let mut t_33: Big;
t_33 = Big::S(48i64);
r_35 = __nm_badd(a0, t_33);
} else {
let mut t_34: Big;
t_34 = Big::S(87i64);
r_35 = __nm_badd(a0, t_34);
}
t_36 = { let mut __t = t_30; let __v = r_35; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_43 = k_std_unicode_encode_7dd1ca56(t_36);
} else {
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Arc<String>;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Arc<String>;
t_37 = Big::S(16i64);
if (__nm_beq(t_37.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{"division by zero"});
} else {
}
t_38 = __nm_bediv(a0.clone(), t_37);
t_39 = (&*(slf.clone()))(t_38);
t_40 = Big::S(16i64);
if (__nm_beq(t_40.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.kernel.debug.str", &*{"division by zero"});
} else {
}
t_41 = __nm_bemod(a0, t_40);
t_42 = (&*(slf))(t_41);
r_43 = __nm_cat(t_39, &*{t_42});
}
return r_43;
}

pub fn k_strata_kernel_debug_str_366768f8_l_6(mut a0: Big) -> Arc<String> {
let mut t_7: Big;
let mut t_8: u8;
let mut r_55: Arc<String>;
t_7 = Big::S(0i64);
t_8 = __nm_beq(a0.clone(), t_7);
if (t_8) != 0 {
r_55 = __nm_t4cfe04af4dda8281();
} else {
let mut t_9: Big;
let mut t_10: u8;
let mut r_54: Arc<String>;
t_9 = Big::S(9i64);
t_10 = __nm_beq(a0.clone(), t_9);
if (t_10) != 0 {
r_54 = __nm_tcd1baad4935da9c5();
} else {
let mut t_11: Big;
let mut t_12: u8;
let mut r_53: Arc<String>;
t_11 = Big::S(10i64);
t_12 = __nm_beq(a0.clone(), t_11);
if (t_12) != 0 {
r_53 = __nm_tf7b28048d9c03414();
} else {
let mut t_13: Big;
let mut t_14: u8;
let mut r_52: Arc<String>;
t_13 = Big::S(13i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
r_52 = __nm_t16e5e07391663283();
} else {
let mut t_15: Big;
let mut t_16: u8;
let mut r_51: Arc<String>;
t_15 = Big::S(92i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
r_51 = __nm_t15cf6f3eb0b2d6d0();
} else {
let mut t_17: Big;
let mut t_18: u8;
let mut r_50: Arc<String>;
t_17 = Big::S(34i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
let mut t_19: Arc<Vec<Big>>;
let mut t_20: Arc<Vec<Big>>;
let mut t_21: Arc<String>;
t_19 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_20 = { let mut __t = t_19; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
t_21 = k_std_unicode_encode_7dd1ca56(t_20);
r_50 = __nm_cat(__nm_tdbd301b66a566134(), &*{t_21});
} else {
let mut t_22: Big;
let mut t_23: u8;
let mut t_24: Big;
let mut t_25: u8;
let mut t_26: u8;
let mut r_49: Arc<String>;
t_22 = Big::S(32i64);
t_23 = __nm_blt(a0.clone(), t_22);
t_24 = Big::S(127i64);
t_25 = __nm_beq(a0.clone(), t_24);
t_26 = ((t_23) | (t_25));
if (t_26) != 0 {
let mut t_44: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
t_44 = { (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_kernel_debug_str_366768f8_l_27(_a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_45 = (&*(t_44))(a0);
t_46 = __nm_cat(__nm_t8a53c05961107e0d(), &*{t_45});
r_49 = __nm_cat(t_46, &*{"}"});
} else {
let mut t_47: Arc<Vec<Big>>;
let mut t_48: Arc<Vec<Big>>;
t_47 = k_strata_kernel_debug_str_366768f8_k27edc633();
t_48 = { let mut __t = t_47; let __v = a0; __nm_push("strata.kernel.debug.str", &mut __t, __v); __t };
r_49 = k_std_unicode_encode_7dd1ca56(t_48);
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
r_53 = r_52;
}
r_54 = r_53;
}
r_55 = r_54;
}
return r_55;
}

pub fn k_strata_kernel_debug_types_Action_c1269c7d(mut a0: Tstrata_types_Action) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Action::C0 => {
r_0 = __nm_t6ddef9ab3676c4a7();
}
__nm_Tstrata_types_Action::C1 => {
r_0 = __nm_t330d018e85c070ac();
}
__nm_Tstrata_types_Action::C2 => {
r_0 = __nm_t4456975ac489300d();
}
__nm_Tstrata_types_Action::C3 => {
r_0 = __nm_t4321983836e4199f();
}
__nm_Tstrata_types_Action::C4 => {
r_0 = __nm_t6b3a51fd8ac7a6d4();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_FieldId_bc8f5ef1(mut a0: Tstrata_types_FieldId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t3c5aeb5c0a86ceb8(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95(mut a0: Tstrata_types_IndexBound) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = __nm_cat(t_2, &*{", inclusive: "});
t_4 = k_strata_kernel_debug_bool_a84b00b3(a0.f_1);
t_5 = __nm_cat(t_3, &*{t_4});
return __nm_cat(t_5, &*{" }"});
}

fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init() -> Arc<String> {
return __nm_cat(__nm_t1e4c5332e54ceae0(), &*{"value: "});
}

pub fn k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a, k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a__nm_init)) }

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c(mut a0: Tstrata_types_IndexPosition) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d();
t_1 = k_strata_kernel_debug_types_Value_e585e563(a0.f_0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = __nm_cat(t_2, &*{", id: "});
t_4 = k_strata_kernel_debug_types_RecordId_9f6053d9(a0.f_1);
t_5 = __nm_cat(t_3, &*{t_4});
return __nm_cat(t_5, &*{" }"});
}

fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init() -> Arc<String> {
return __nm_cat(__nm_tc3dd9d8ca95ff476(), &*{"value: "});
}

pub fn k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d, k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d__nm_init)) }

pub fn k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(mut a0: Tstrata_types_LedgerAccountId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_types_Uuid_92683a93(a0.f_0);
t_1 = __nm_cat(__nm_t1a2bf721f2bbc389(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449(mut a0: Tstrata_types_LedgerNeed) -> Arc<String> {
let mut r_77: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
let mut v_0: Tstrata_types_LedgerAccountId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e();
t_2 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
r_77 = __nm_cat(t_3, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
let mut v_4: Tstrata_types_LedgerAccountId;
let mut v_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
v_5 = __f1;
t_6 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef();
t_7 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_4);
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{", key: "});
t_10 = k_strata_kernel_debug_str_366768f8(v_5);
t_11 = __nm_cat(t_9, &*{t_10});
r_77 = __nm_cat(t_11, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
let mut v_12: Tstrata_types_LedgerAccountId;
let mut v_13: Tstd_Option_dc91a3d8;
let mut v_14: u32;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
t_15 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a();
t_16 = k_strata_kernel_debug_types_LedgerAccountI_c0bd0b0f(v_12);
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{", after: "});
t_19 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_20 = k_strata_kernel_debug_option_c8c442a3_u(t_19, v_13);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = __nm_cat(t_21, &*{", limit: "});
t_23 = k_strata_kernel_debug_u32_b59a57a5(v_14);
t_24 = __nm_cat(t_22, &*{t_23});
r_77 = __nm_cat(t_24, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
let mut v_25: Tstrata_types_LedgerUnit;
let mut v_26: Tstrata_types_LedgerScope;
let mut v_27: Tstrata_types_LedgerOrder;
let mut v_28: u32;
let mut v_29: u32;
let mut t_30: Arc<String>;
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
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
v_29 = __f4;
t_30 = k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea();
t_31 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_25);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = __nm_cat(t_32, &*{", scope: "});
t_34 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_26);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_cat(t_35, &*{", order: "});
t_37 = k_strata_kernel_debug_types_LedgerOrder_9d3f7233(v_27);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_cat(t_38, &*{", offset: "});
t_40 = k_strata_kernel_debug_u32_b59a57a5(v_28);
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = __nm_cat(t_41, &*{", limit: "});
t_43 = k_strata_kernel_debug_u32_b59a57a5(v_29);
t_44 = __nm_cat(t_42, &*{t_43});
r_77 = __nm_cat(t_44, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
let mut v_45: Tstrata_types_LedgerUnit;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
v_45 = __f0;
t_46 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4();
t_47 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_45);
t_48 = __nm_cat(t_46, &*{t_47});
r_77 = __nm_cat(t_48, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
let mut v_49: Tstrata_types_LedgerPoolName;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
v_49 = __f0;
t_50 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d();
t_51 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_49);
t_52 = __nm_cat(t_50, &*{t_51});
r_77 = __nm_cat(t_52, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
let mut v_53: Tstrata_types_LedgerOwner;
let mut v_54: Tstrata_types_LedgerUnit;
let mut v_55: Tstrata_types_LedgerScope;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
v_53 = __f0;
v_54 = __f1;
v_55 = __f2;
t_56 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b();
t_57 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5(v_53);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_58, &*{", unit: "});
t_60 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_54);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{", scope: "});
t_63 = k_strata_kernel_debug_types_LedgerScope_6878dbfc(v_55);
t_64 = __nm_cat(t_62, &*{t_63});
r_77 = __nm_cat(t_64, &*{" }"});
}
__nm_Tstrata_types_LedgerNeed::C7 => {
r_77 = __nm_tc004e1c1c6dfe911();
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
let mut v_65: Tstrata_types_LedgerUnit;
let mut v_66: i64;
let mut v_67: u32;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
t_68 = k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d();
t_69 = k_strata_kernel_debug_types_LedgerUnit_b74d946b(v_65);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = __nm_cat(t_70, &*{", cutoff: "});
t_72 = k_strata_kernel_debug_i64_83d260ae(v_66);
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = __nm_cat(t_73, &*{", limit: "});
t_75 = k_strata_kernel_debug_u32_b59a57a5(v_67);
t_76 = __nm_cat(t_74, &*{t_75});
r_77 = __nm_cat(t_76, &*{" }"});
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init() -> Arc<String> {
return __nm_cat(__nm_te14a0e7367e5f154(), &*{"account: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef, k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init() -> Arc<String> {
return __nm_cat(__nm_t6b16b525440c66c1(), &*{"pool: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d, k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init() -> Arc<String> {
return __nm_cat(__nm_tb774f43c919cd362(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4, k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init() -> Arc<String> {
return __nm_cat(__nm_t5caba1b6f875b78d(), &*{"account: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a, k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init() -> Arc<String> {
return __nm_cat(__nm_t914e0fcb24e8fba3(), &*{"owner: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b, k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init() -> Arc<String> {
return __nm_cat(__nm_t89d60fc329ef21b7(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d, k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init() -> Arc<String> {
return __nm_cat(__nm_tf4e1a7f171f8b89a(), &*{"account: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e, k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e__nm_init)) }

fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init() -> Arc<String> {
return __nm_cat(__nm_t72abdabd1ba9e6aa(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea, k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea__nm_init)) }

pub fn k_strata_kernel_debug_types_LedgerOrder_9d3f7233(mut a0: Tstrata_types_LedgerOrder) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOrder::C0 => {
r_0 = __nm_t35f5a9d53ca7f267();
}
__nm_Tstrata_types_LedgerOrder::C1 => {
r_0 = __nm_t73c39676df36e7a3();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5(mut a0: Tstrata_types_LedgerOwner) -> Arc<String> {
let mut r_8: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6();
t_2 = k_strata_kernel_debug_types_PrincipalId_14653677(v_0);
t_3 = __nm_cat(t_1, &*{t_2});
r_8 = __nm_cat(t_3, &*{" }"});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_4: Tstrata_types_LedgerPoolName;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c();
t_6 = k_strata_kernel_debug_types_LedgerPoolName_ec402583(v_4);
t_7 = __nm_cat(t_5, &*{t_6});
r_8 = __nm_cat(t_7, &*{" }"});
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init() -> Arc<String> {
return __nm_cat(__nm_tc514fc8ce804aafe(), &*{"principal: "});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6, k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6__nm_init)) }

fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init() -> Arc<String> {
return __nm_cat(__nm_tdb37e21d694f3b64(), &*{"pool: "});
}

pub fn k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c, k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c__nm_init)) }

pub fn k_strata_kernel_debug_types_LedgerPoolName_ec402583(mut a0: Tstrata_types_LedgerPoolName) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_te46c69f6326f4773(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_LedgerScope_6878dbfc(mut a0: Tstrata_types_LedgerScope) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t6288ef56f7273a52(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_LedgerUnit_b74d946b(mut a0: Tstrata_types_LedgerUnit) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t5534a739d9d20f7f(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(mut a0: Tstrata_types_ObjectTypeId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_te8c3a8eaa31e378d(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_PrincipalId_14653677(mut a0: Tstrata_types_PrincipalId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_1 = __nm_cat(__nm_t72837e700429d137(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_RecordId_9f6053d9(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_debug_u64_e56c4624(a0.f_0);
t_1 = __nm_cat(__nm_t468ea366965c92ea(), &*{t_0});
return __nm_cat(t_1, &*{")"});
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e(mut a0: Tstrata_types_Resource) -> Arc<String> {
let mut r_8: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_2 = __nm_cat(__nm_t4ebf50e7eadbafe6(), &*{t_1});
r_8 = __nm_cat(t_2, &*{")"});
}
__nm_Tstrata_types_Resource::C1 => {
r_8 = __nm_t020220ccbf0b0aaa();
}
__nm_Tstrata_types_Resource::C2 => {
r_8 = __nm_t33788065f57c5828();
}
__nm_Tstrata_types_Resource::C3 => {
r_8 = __nm_t026ddbcdf94bb9e5();
}
__nm_Tstrata_types_Resource::C4(__f0) => {
let mut v_3: Tstd_Option_1e37c2cf;
let mut t_4: Arc<String>;
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc();
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<String> { k_strata_kernel_debug_types_LedgerUnit_b74d946b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>) };
t_6 = k_strata_kernel_debug_option_1500d187_u(t_5, v_3);
t_7 = __nm_cat(t_4, &*{t_6});
r_8 = __nm_cat(t_7, &*{" }"});
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init() -> Arc<String> {
return __nm_cat(__nm_t030393d72718b642(), &*{"unit: "});
}

pub fn k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc, k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc__nm_init)) }

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04(mut a0: Tstrata_types_StateNeed) -> Arc<String> {
let mut r_110: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstrata_types_RecordId;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b();
t_3 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_0);
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{", id: "});
t_6 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_1);
t_7 = __nm_cat(t_5, &*{t_6});
r_110 = __nm_cat(t_7, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
let mut v_8: Tstrata_types_ObjectTypeId;
let mut v_9: Tstrata_types_FieldId;
let mut v_10: Tstrata_types_Value;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
t_11 = k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b();
t_12 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_8);
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_13, &*{", field: "});
t_15 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_9);
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{", value: "});
t_18 = k_strata_kernel_debug_types_Value_e585e563(v_10);
t_19 = __nm_cat(t_17, &*{t_18});
r_110 = __nm_cat(t_19, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
let mut v_20: Tstrata_types_ObjectTypeId;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
v_20 = __f0;
t_21 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_20);
t_22 = __nm_cat(__nm_td124620b3dfc6828(), &*{t_21});
r_110 = __nm_cat(t_22, &*{")"});
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
let mut v_23: Tstrata_types_ObjectTypeId;
let mut v_24: Tstd_Option_9c2dd50d;
let mut v_25: u32;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
t_26 = k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7();
t_27 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_23);
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(t_28, &*{", after: "});
t_30 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<String> { k_strata_kernel_debug_types_RecordId_9f6053d9(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<String>>) };
t_31 = k_strata_kernel_debug_option_0099c69c_u(t_30, v_24);
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = __nm_cat(t_32, &*{", limit: "});
t_34 = k_strata_kernel_debug_u32_b59a57a5(v_25);
t_35 = __nm_cat(t_33, &*{t_34});
r_110 = __nm_cat(t_35, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
let mut v_36: Tstrata_types_ObjectTypeId;
let mut v_37: Tstd_Map_53439446;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>;
let mut t_43: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
v_36 = __f0;
v_37 = __f1;
t_38 = k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039();
t_39 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_36);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = __nm_cat(t_40, &*{", fields: "});
t_42 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_debug_types_FieldId_bc8f5ef1(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_43 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_44 = k_strata_kernel_debug_map_44232892_u(t_42, t_43, v_37);
t_45 = __nm_cat(t_41, &*{t_44});
r_110 = __nm_cat(t_45, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
let mut v_46: Tstrata_types_LedgerNeed;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
v_46 = __f0;
t_47 = k_strata_kernel_debug_types_LedgerNeed_f4404449(v_46);
t_48 = __nm_cat(__nm_t0bcdd6f9ef392993(), &*{t_47});
r_110 = __nm_cat(t_48, &*{")"});
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_49: Tstrata_types_ObjectTypeId;
let mut v_50: Tstrata_types_FieldId;
let mut v_51: Tstrata_types_IndexBound;
let mut v_52: Tstrata_types_IndexBound;
let mut v_53: u8;
let mut v_54: Tstd_Option_7793767e;
let mut v_55: u32;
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
let mut t_71: Arc<String>;
let mut t_72: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
v_53 = __f4;
v_54 = __f5;
v_55 = __f6;
t_56 = k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb();
t_57 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_49);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_58, &*{", field: "});
t_60 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_50);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{", lower: "});
t_63 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_51);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = __nm_cat(t_64, &*{", upper: "});
t_66 = k_strata_kernel_debug_types_IndexBound_fec7ed95(v_52);
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = __nm_cat(t_67, &*{", descending: "});
t_69 = k_strata_kernel_debug_bool_a84b00b3(v_53);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = __nm_cat(t_70, &*{", after: "});
t_72 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_73 = k_strata_kernel_debug_option_f6a40fe6_u(t_72, v_54);
t_74 = __nm_cat(t_71, &*{t_73});
t_75 = __nm_cat(t_74, &*{", limit: "});
t_76 = k_strata_kernel_debug_u32_b59a57a5(v_55);
t_77 = __nm_cat(t_75, &*{t_76});
r_110 = __nm_cat(t_77, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_78: Tstrata_types_ObjectTypeId;
let mut v_79: Tstrata_types_FieldId;
let mut v_80: Tstrata_types_Value;
let mut v_81: Arc<String>;
let mut v_82: u8;
let mut v_83: Tstd_Option_7793767e;
let mut v_84: u32;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
v_78 = __f0;
v_79 = __f1;
v_80 = __f2;
v_81 = __f3;
v_82 = __f4;
v_83 = __f5;
v_84 = __f6;
t_85 = k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef();
t_86 = k_strata_kernel_debug_types_ObjectTypeId_28bc51cc(v_78);
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_87, &*{", field: "});
t_89 = k_strata_kernel_debug_types_FieldId_bc8f5ef1(v_79);
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = __nm_cat(t_90, &*{", value: "});
t_92 = k_strata_kernel_debug_types_Value_e585e563(v_80);
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_93, &*{", order: "});
t_95 = k_strata_kernel_debug_str_366768f8(v_81);
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = __nm_cat(t_96, &*{", descending: "});
t_98 = k_strata_kernel_debug_bool_a84b00b3(v_82);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = __nm_cat(t_99, &*{", after: "});
t_101 = { (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Arc<String> { k_strata_kernel_debug_types_IndexPosition_a0d3e96c(_a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Arc<String>>) };
t_102 = k_strata_kernel_debug_option_f6a40fe6_u(t_101, v_83);
t_103 = __nm_cat(t_100, &*{t_102});
t_104 = __nm_cat(t_103, &*{", limit: "});
t_105 = k_strata_kernel_debug_u32_b59a57a5(v_84);
t_106 = __nm_cat(t_104, &*{t_105});
r_110 = __nm_cat(t_106, &*{" }"});
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
let mut v_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
v_107 = __f0;
t_108 = k_strata_kernel_debug_str_366768f8(v_107);
t_109 = __nm_cat(__nm_t975caf8125214109(), &*{t_108});
r_110 = __nm_cat(t_109, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init() -> Arc<String> {
return __nm_cat(__nm_tb91ea74054fa0b9a(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b, k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init() -> Arc<String> {
return __nm_cat(__nm_tc68c3812d6b485ba(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b, k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init() -> Arc<String> {
return __nm_cat(__nm_t6b942daf902a27a5(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039, k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init() -> Arc<String> {
return __nm_cat(__nm_t9230f6337ef9df60(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef, k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init() -> Arc<String> {
return __nm_cat(__nm_ta80dca30531fbe90(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb, k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb__nm_init)) }

fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init() -> Arc<String> {
return __nm_cat(__nm_tbb2fcd486f632f1f(), &*{"object: "});
}

pub fn k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7, k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7__nm_init)) }

pub fn k_strata_kernel_debug_types_Uuid_92683a93(mut a0: Tstrata_types_Uuid) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_debug_types_Value_e585e563(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_19: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_19 = __nm_t431f77e4d2b517de();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_debug_bool_a84b00b3(v_0);
t_2 = __nm_cat(__nm_t3dfa92cf0770a7a6(), &*{t_1});
r_19 = __nm_cat(t_2, &*{")"});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_3: i64;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_debug_i64_83d260ae(v_3);
t_5 = __nm_cat(__nm_t3b140fd6ebd8fd73(), &*{t_4});
r_19 = __nm_cat(t_5, &*{")"});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_debug_str_366768f8(v_6);
t_8 = __nm_cat(__nm_t0e826d759e6f6fb5(), &*{t_7});
r_19 = __nm_cat(t_8, &*{")"});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_9: i64;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_debug_i64_83d260ae(v_9);
t_11 = __nm_cat(__nm_tc5cdababc933a5f6(), &*{t_10});
r_19 = __nm_cat(t_11, &*{")"});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_12: Tstrata_types_RecordId;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_12 = __f0;
t_13 = k_strata_kernel_debug_types_RecordId_9f6053d9(v_12);
t_14 = __nm_cat(__nm_tab52609e76b500d8(), &*{t_13});
r_19 = __nm_cat(t_14, &*{")"});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_Value>>;
let mut t_16: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_debug_types_Value_e585e563(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_17 = k_strata_kernel_debug_array_0944478f_u(t_16, v_15);
t_18 = __nm_cat(__nm_t83ffbce60b62dd64(), &*{t_17});
r_19 = __nm_cat(t_18, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

pub fn k_strata_kernel_debug_u32_b59a57a5(mut a0: u32) -> Arc<String> {
let mut t_0: Big;
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_debug_u64_e56c4624(mut a0: u64) -> Arc<String> {
let mut t_0: Big;
t_0 = __nm_bofu(((a0) as u128));
return __nm_bdec(t_0);
}

pub fn k_strata_kernel_expr_ANCESTOR_REFUSAL_9c3f75b1(mut a0: u8) -> Arc<String> {
return __nm_t0e0575826b48ca44();
}

pub fn k_strata_kernel_expr_Row_as_record_9b9f3838(mut a0: Tstrata_kernel_expr_Row) -> Tstrata_kernel_model_core_tenant_rule_language_Record {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>;
t_0 = k_strata_kernel_expr_Row_system_attribute_fa5c2375(a0.clone());
t_1 = k_strata_kernel_expr_Row_field_0a6d7961(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_expr_Row_field_0a6d7961_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>) };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<String>) -> Tstrata_types_Result_fb6d630f {
return k_strata_kernel_expr_Row_field_0a6d7961_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_u(mut a0: Tstrata_kernel_expr_Row, mut a1: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Tstrata_types_Result_b389dc1d;
let mut r_5: Tstrata_types_Result_fb6d630f;
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_1: Tstrata_types_FieldId;
let mut t_2: Tstrata_types_Value;
v_1 = __f0;
t_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.f_0, v_1);
r_5 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_2)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_3: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_4: Arc<String>;
v_3 = __f0;
t_4 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_3);
r_5 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Value { k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>) };
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<String>) -> Tstrata_types_Value {
return k_strata_kernel_expr_Row_system_attribute_fa5c2375_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_u(mut a0: Tstrata_kernel_expr_Row, mut a1: Arc<String>) -> Tstrata_types_Value {
let mut t_0: Tstd_Option_c822ccc5;
let mut r_2: Tstrata_types_Value;
t_0 = k_strata_kernel_expr_system_attribute_0b598687_u(a0.f_0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_2 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_1: Tstrata_types_Value;
v_1 = __f0;
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(mut cp_13: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(mut cp_11: Tstrata_kernel_expr_Scopes, mut cp_12: Arc<String>, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(mut cp_8: Tstrata_kernel_expr_Scopes, mut cp_9: Arc<String>, mut cp_10: Arc<String>, mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_f9bc265d { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(mut cp_4: Tstrata_kernel_expr_Scopes, mut cp_5: Arc<String>, mut cp_6: Arc<String>, mut cp_7: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
return k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstd_Option_af2ab5ca;
let mut r_9: Tstrata_types_Result_f9bc265d;
t_0 = a0.f_0.f_7;
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af2ab5ca::C0 => {
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_EvalError;
t_1 = __nm_cat(a2, &*{" cannot be walked here"});
t_2 = Tstrata_types_EvalError { f_0: t_1 };
r_9 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_2)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
let mut v_3: Tstrata_kernel_rules_Lookup;
let mut t_4: Tstrata_types_Result_c4a3b3f7;
let mut r_8: Tstrata_types_Result_f9bc265d;
v_3 = __f0;
t_4 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(v_3, a1, a2, a3, a4);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_5: u8;
v_5 = __f0;
r_8 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(v_5)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_6: Tstrata_types_DomainError;
let mut t_7: Tstrata_types_EvalError;
v_6 = __f0;
t_7 = Tstrata_types_EvalError { f_0: v_6.f_1 };
r_8 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_7)) };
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

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305(mut a0: Tstrata_kernel_expr_Scopes) -> Tstrata_kernel_model_core_tenant_rule_language_Env {
let mut t_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>;
let mut t_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>;
let mut t_6: Arc<dyn Fn(u8) -> i64>;
let mut t_9: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> u8>;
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

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(mut cp_8: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(mut cp_6: Tstrata_kernel_expr_Scopes, mut cp_7: Tstrata_types_Scope, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_7ece02a5 { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(mut cp_3: Tstrata_kernel_expr_Scopes, mut cp_4: Tstrata_types_Scope, mut cp_5: Arc<String>, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
return k_strata_kernel_expr_Scopes_follow_1bc7a87a_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope, mut a2: Arc<String>, mut a3: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
let mut t_0: Tstd_Option_af2ab5ca;
let mut r_45: Tstrata_types_Result_7ece02a5;
t_0 = a0.f_0.f_7.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af2ab5ca::C0 => {
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_EvalError;
t_1 = __nm_cat(a2, &*{" cannot be followed here"});
t_2 = Tstrata_types_EvalError { f_0: t_1 };
r_45 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_2)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
let mut v_3: Tstrata_kernel_rules_Lookup;
let mut t_4: Tstd_Option_be7687be;
let mut r_44: Tstrata_types_Result_7ece02a5;
v_3 = __f0;
t_4 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(a0, a1);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be7687be::C0 => {
r_44 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161();
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
let mut v_5: Tstrata_kernel_expr_Row;
let mut t_6: Tstrata_types_Result_b389dc1d;
let mut r_43: Tstrata_types_Result_7ece02a5;
v_5 = __f0;
t_6 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_7: Tstrata_types_FieldId;
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_TenantSchema;
let mut t_10: Tstrata_types_ObjectTypeId;
let mut t_11: Tstd_Option_c840c1c2;
let mut r_39: Tstrata_types_Result_7ece02a5;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = v_3.f_0.f_5.clone();
t_10 = v_5.f_0.f_1;
t_11 = k_std_map_get_72d7be2b_u(t_8, t_9.f_1, t_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_EvalError;
t_12 = __nm_cat(a2, &*{" is not a reference"});
t_13 = Tstrata_types_EvalError { f_0: t_12 };
r_39 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_13)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_14: Tstrata_types_ObjectTypeDef;
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_16: Tstd_Option_0e9265c3;
let mut r_38: Tstrata_types_Result_7ece02a5;
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_57f6cd71_u(t_15, v_14.f_2, v_7);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_EvalError;
t_17 = __nm_cat(a2, &*{" is not a reference"});
t_18 = Tstrata_types_EvalError { f_0: t_17 };
r_38 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_18)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_19: Tstrata_types_FieldDef;
let mut t_20: Tstd_Option_7c596d00;
let mut r_37: Tstrata_types_Result_7ece02a5;
v_19 = __f0;
t_20 = k_strata_kernel_types_FieldType_ref_target_01044950(v_19.f_2);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_EvalError;
t_21 = __nm_cat(a2, &*{" is not a reference"});
t_22 = Tstrata_types_EvalError { f_0: t_21 };
r_37 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_22)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_23: Tstd_Tuple3_80823475;
let mut r_36: Tstrata_types_Result_7ece02a5;
v_23 = __f0;
if (v_23.f_2) != 0 {
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_EvalError;
t_24 = __nm_cat(a2, &*{" is not a reference"});
t_25 = Tstrata_types_EvalError { f_0: t_24 };
r_36 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_25)) };
} else {
let mut t_26: Tstrata_types_Result_0fb4ac60;
let mut r_35: Tstrata_types_Result_7ece02a5;
t_26 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(v_3, v_23.f_0, a3);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_27: Tstd_Option_f8e46209;
let mut r_32: Tstrata_types_Result_7ece02a5;
v_27 = __f0;
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_32 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_28: Tstrata_types_Record;
let mut t_29: Tstrata_kernel_expr_Row;
let mut t_30: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_31: Tstd_Option_59b01493;
v_28 = __f0;
t_29 = Tstrata_kernel_expr_Row { f_0: v_28 };
t_30 = k_strata_kernel_expr_Row_as_record_9b9f3838(t_29);
t_31 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_30)) };
r_32 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_32;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_33: Tstrata_types_DomainError;
let mut t_34: Tstrata_types_EvalError;
v_33 = __f0;
t_34 = Tstrata_types_EvalError { f_0: v_33.f_1 };
r_35 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_34)) };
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
r_43 = r_39;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_40: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_41: Arc<String>;
let mut t_42: Tstrata_types_EvalError;
v_40 = __f0;
t_41 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_40);
t_42 = Tstrata_types_EvalError { f_0: t_41 };
r_43 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_42)) };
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
return r_45;
}

fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161__nm_init() -> Tstrata_types_Result_7ece02a5 {
let mut t_0: Tstd_Option_59b01493;
t_0 = __nm_cbb0a8aa7379e001d();
return Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_0)) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161() -> Tstrata_types_Result_7ece02a5 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161, k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161__nm_init)) }

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> u8 {
return k_strata_kernel_expr_Scopes_has_role_138fd85a_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Arc<String>) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> u8>;
let mut t_3: Tstd_Set_a4e5261e;
let mut t_4: Arc<Vec<Tstrata_types_RoleId>>;
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_3 = a0.f_0.f_6;
t_4 = k_std_set_elements_7ed4fff1(t_3);
return k_std_array_any_223d1bcd_u(t_2, t_4);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_u_l_0(mut cp_1: Arc<String>, mut a0: Tstrata_types_RoleId) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_1});
}

pub fn k_strata_kernel_expr_Scopes_new_c5fc776a(mut a0: Tstrata_kernel_expr_Env) -> Tstrata_kernel_expr_Scopes {
let mut r_2: Tstd_Option_be7687be;
let mut r_5: Tstd_Option_be7687be;
let mut r_8: Tstd_Option_be7687be;
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_2 = __nm_c47e228dc861c67ea();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_0: Tstrata_types_Record;
let mut t_1: Tstrata_kernel_expr_Row;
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
r_5 = __nm_c47e228dc861c67ea();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_3: Tstrata_types_Record;
let mut t_4: Tstrata_kernel_expr_Row;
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
r_8 = __nm_c47e228dc861c67ea();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_6: Tstrata_types_Record;
let mut t_7: Tstrata_kernel_expr_Row;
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

pub fn k_strata_kernel_expr_Scopes_now_642f2c56(mut a0: Tstrata_kernel_expr_Scopes) -> i64 {
let mut t_0: Tstrata_types_Timestamp;
t_0 = a0.f_0.f_4;
return t_0.f_0;
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_c822ccc5 { k_strata_kernel_expr_Scopes_param_16061c00_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>) };
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> Tstd_Option_c822ccc5 {
return k_strata_kernel_expr_Scopes_param_16061c00_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Arc<String>) -> Tstd_Option_c822ccc5 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Map_7ba94ddd;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = a0.f_0.f_3;
return k_std_map_get_ede6dc89_u(t_0, t_1, a1);
}

pub fn k_strata_kernel_expr_Scopes_principal_cc21cfb7(mut a0: Tstrata_kernel_expr_Scopes) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_types_Principal;
let mut r_2: Tstd_Option_ac72a09a;
t_0 = a0.f_0.f_5;
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
v_1 = __f0;
r_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_1.f_0)) };
}
_ => {
r_2 = __nm_ce976b50b3a22bcf2();
}
}
}
return r_2;
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { k_strata_kernel_expr_Scopes_record_df66cd70_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>) };
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
return k_strata_kernel_expr_Scopes_record_df66cd70_u(cp_1, a0);
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
let mut t_0: Tstd_Option_be7687be;
let mut r_3: Tstd_Option_59b01493;
t_0 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be7687be::C0 => {
r_3 = __nm_cbb0a8aa7379e001d();
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
let mut v_1: Tstrata_kernel_expr_Row;
let mut t_2: Tstrata_kernel_model_core_tenant_rule_language_Record;
v_1 = __f0;
t_2 = k_strata_kernel_expr_Row_as_record_9b9f3838(v_1);
r_3 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_expr_Scopes_row_7bb2817f_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope) -> Tstd_Option_be7687be {
let mut r_0: Tstd_Option_be7687be;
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
let mut t_0: Tstrata_types_Result_862bda5f;
let mut r_49: Tstd_Option_d7d56b19;
t_0 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, a4.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1: Tstrata_types_Value;
let mut r_47: Tstd_Option_d7d56b19;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_6: Tstrata_types_RecordId;
let mut x_7: Tstrata_types_RecordId;
let mut t_8: Tstrata_types_Result_862bda5f;
let mut r_45: Tstd_Option_d7d56b19;
v_6 = __f0;
x_7 = v_6;
t_8 = k_strata_kernel_expr_eval_1a19cd7b_u(a1, a4.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_9: Tstrata_types_Value;
let mut r_43: Tstd_Option_d7d56b19;
v_9 = __f0;
{ let __nm_s = v_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_14: Tstrata_types_RecordId;
let mut x_15: Tstrata_types_RecordId;
let mut t_16: Tstrata_types_Result_862bda5f;
let mut r_41: Tstd_Option_d7d56b19;
v_14 = __f0;
x_15 = v_14;
t_16 = k_strata_kernel_expr_eval_1a19cd7b_u(a2, a4.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_17: Tstrata_types_Value;
let mut r_39: Tstd_Option_d7d56b19;
v_17 = __f0;
{ let __nm_s = v_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_20: Arc<String>;
let mut t_21: Tstrata_types_Result_862bda5f;
let mut r_35: Tstd_Option_d7d56b19;
v_20 = __f0;
t_21 = k_strata_kernel_expr_eval_1a19cd7b_u(a3, a4);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_22: Tstrata_types_Value;
let mut r_33: Tstd_Option_d7d56b19;
v_22 = __f0;
{ let __nm_s = v_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_25: Arc<String>;
let mut t_26: Tstrata_types_Result_c4a3b3f7;
let mut r_29: Tstd_Option_d7d56b19;
v_25 = __f0;
t_26 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(a5, v_20, v_25, x_7, x_15);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
r_29 = __nm_c7541c5d03b436176();
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_28: Tstrata_types_DomainError;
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
_ => {
r_33 = __nm_c7541c5d03b436176();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_35 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
r_39 = r_35;
}
_ => {
r_39 = __nm_c7541c5d03b436176();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_41 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
_ => {
r_43 = __nm_c7541c5d03b436176();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_45 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
_ => {
r_47 = __nm_c7541c5d03b436176();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_49 = __nm_c7541c5d03b436176();
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_14: Tstrata_types_Result_c4a3b3f7;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_Result_b389dc1d;
let mut r_9: Tstrata_types_Result_c4a3b3f7;
v_1 = __f0;
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_3: Tstrata_types_FieldId;
let mut t_4: Tstd_Set_bfa29576;
v_3 = __f0;
t_4 = k_std_set_empty_dda9c184();
r_9 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(v_3, v_1, a3, a0, t_4, a4, 0u32);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
v_5 = __f0;
t_6 = __nm_cbc40585e8246c5b5();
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
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_DomainError;
v_10 = __f0;
t_11 = __nm_cbc40585e8246c5b5();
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
'l_tail: loop {
__nm_tick("strata.kernel.expr.ancestor_walk/loop0");
let mut t_0: u8;
let mut r_70: Tstrata_types_Result_c4a3b3f7;
t_0 = k_strata_types_RecordId_eq_5262f089_u(a5.clone(), a2.clone());
if (t_0) != 0 {
r_70 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56();
} else {
let mut t_1: u32;
let mut t_2: u8;
let mut r_69: Tstrata_types_Result_c4a3b3f7;
t_1 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_2 = (((a6) == (t_1)) as u8);
if (t_2) != 0 {
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: u32;
let mut t_5: Big;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_DomainError;
t_3 = __nm_cbc40585e8246c5b5();
t_4 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_5 = __nm_bofu(((t_4) as u128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(__nm_ta275af5eea1b9e1e(), &*{t_6});
t_8 = __nm_cat(t_7, &*{" hops"});
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_8);
r_69 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_9)) };
} else {
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_11: u8;
let mut r_68: Tstrata_types_Result_c4a3b3f7;
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_4921f2be_u(t_10, a4.clone(), a5.clone());
if (t_11) != 0 {
let mut t_12: Tstrata_types_ErrorKind;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_DomainError;
t_12 = __nm_cbc40585e8246c5b5();
t_13 = __nm_cat(__nm_t96edf8b66b5ed670(), &*{a0.f_0});
t_14 = __nm_cat(t_13, &*{" form a cycle"});
t_15 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_14);
r_68 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_15)) };
} else {
let mut t_16: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut x_17: Tstd_Set_bfa29576;
let mut t_18: Tstrata_types_Result_0fb4ac60;
let mut r_67: Tstrata_types_Result_c4a3b3f7;
t_16 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_17 = k_std_set_insert_52a42234_u(t_16, a4, a5.clone());
t_18 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a3.clone(), a1.clone(), a5);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_19: Tstd_Option_f8e46209;
let mut r_65: Tstrata_types_Result_c4a3b3f7;
v_19 = __f0;
{ let __nm_s = v_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_65 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_20: Tstrata_types_Record;
let mut x_21: Tstrata_types_Value;
let mut r_64: Tstrata_types_Result_c4a3b3f7;
v_20 = __f0;
x_21 = k_strata_kernel_state_Record_get_4ef205d7_u(v_20, a0.clone());
{ let __nm_s = x_21.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_64 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_54: Tstrata_types_RecordId;
let mut t_55: u32;
let mut tcp_a0: Tstrata_types_FieldId;
let mut tcp_a1: Tstrata_types_ObjectTypeId;
let mut tcp_a2: Tstrata_types_RecordId;
let mut tcp_a3: Tstrata_kernel_rules_Lookup;
let mut tcp_a4: Tstd_Set_bfa29576;
let mut tcp_a5: Tstrata_types_RecordId;
let mut tcp_a6: u32;
v_54 = __f0.clone();
t_55 = (a6).wrapping_add(1u32);
if ((((t_55) < (a6)) as u8)) != 0 {
__nm_fail("strata.kernel.expr.ancestor_walk/loop0", &*{"u32 overflow"});
} else {
}
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = x_17;
tcp_a5 = v_54;
tcp_a6 = t_55;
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
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Tstrata_types_DomainError;
t_23 = __nm_cbc40585e8246c5b5();
t_24 = __nm_cat(__nm_te95850d222b07583(), &*{a0.f_0});
t_25 = __nm_cat(t_24, &*{" holds "});
t_26 = k_strata_kernel_debug_types_Value_e585e563(x_21);
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = __nm_cat(t_27, &*{", not a reference"});
t_29 = k_strata_kernel_intent_DomainError_new_996df661_u(t_23, t_28);
r_64 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_29)) };
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_66: Tstrata_types_DomainError;
v_66 = __f0;
r_67 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
r_69 = r_68;
}
r_70 = r_69;
}
return r_70;
}
}

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56, k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56__nm_init)) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab, k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab__nm_init)) }

pub fn k_strata_kernel_expr_attribute_c35d369f_u(mut a0: Tstd_Option_f8e46209, mut a1: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut r_29: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_29 = k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_0: Tstrata_types_Record;
let mut t_1: Tstd_Option_c822ccc5;
let mut r_28: Tstrata_types_Result_862bda5f;
v_0 = __f0;
t_1 = k_strata_kernel_expr_system_attribute_0b598687_u(v_0.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_21: u8;
let mut r_26: Tstrata_types_Result_862bda5f;
t_2 = k_std_str_char_len_96e96389(a1.clone());
t_3 = Big::S(1i64);
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
r_21 = 0u8;
} else {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u8;
let mut r_20: u8;
t_5 = Big::S(64i64);
t_6 = k_std_str_char_len_96e96389(a1.clone());
t_7 = __nm_blt(t_5, t_6);
if (t_7) != 0 {
r_20 = 0u8;
} else {
let mut t_8: Big;
let mut t_9: u32;
let mut t_10: u8;
let mut r_19: u8;
t_8 = Big::S(0i64);
t_9 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_8);
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(t_9);
if (t_10) != 0 {
let mut t_18: Arc<dyn Fn(u32) -> u8>;
t_18 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_expr_attribute_c35d369f_u_l_11(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_19 = k_std_str_all_chars_2cab6ee1_u(a1.clone(), t_18);
} else {
r_19 = 0u8;
}
r_20 = r_19;
}
r_21 = r_20;
}
if (r_21) != 0 {
let mut x_22: Tstrata_types_FieldId;
let mut t_23: Tstrata_types_Value;
x_22 = Tstrata_types_FieldId { f_0: a1 };
t_23 = k_strata_kernel_state_Record_get_4ef205d7_u(v_0, x_22);
r_26 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_23)) };
} else {
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_EvalError;
t_24 = __nm_cat(__nm_t0ab7e99f85fffc71(), &*{a1});
t_25 = Tstrata_types_EvalError { f_0: t_24 };
r_26 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_25)) };
}
r_28 = r_26;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_27: Tstrata_types_Value;
v_27 = __f0;
r_28 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_27)) };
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
return r_29;
}

fn k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a, k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a__nm_init)) }

pub fn k_strata_kernel_expr_attribute_c35d369f_u_l_11(mut a0: u32) -> u8 {
let mut t_12: u8;
let mut r_17: u8;
t_12 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_12) != 0 {
r_17 = 1u8;
} else {
let mut t_13: u8;
let mut r_16: u8;
t_13 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_13) != 0 {
r_16 = 1u8;
} else {
let mut t_14: Big;
let mut t_15: Big;
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(95i64);
r_16 = __nm_beq(t_14, t_15);
}
r_17 = r_16;
}
return r_17;
}

pub fn k_strata_kernel_expr_eval_1a19cd7b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_kernel_expr_Scopes;
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env;
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, t_1);
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
'l_tail: loop {
__nm_tick("strata.kernel.expr.first_missing");
let mut r_142: Tstd_Option_d7d56b19;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_expr_Env;
let mut tcp_a2: Tstrata_kernel_rules_Lookup;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_3: Tstrata_types_Scope;
let mut v_4: Arc<String>;
v_3 = __f0;
v_4 = __f1;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o0(v_3, a1, v_4, a2);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_58: Tstrata_types_Expr;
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
let mut v_59: Arc<Vec<Tstrata_types_Expr>>;
v_59 = __f0;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o1(v_59, a1, a2);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_68: Arc<Vec<Tstrata_types_Expr>>;
v_68 = __f0;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o2(v_68, a1, a2);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_78: Tstrata_types_Expr;
let mut v_79: Tstrata_types_Expr;
let mut t_80: Tstd_Option_d7d56b19;
let mut r_82: Tstd_Option_d7d56b19;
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
let mut v_81: Tstrata_types_StateNeed;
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
let mut v_83: Tstrata_types_Expr;
let mut v_84: Tstrata_types_Expr;
let mut t_85: Tstd_Option_d7d56b19;
let mut r_87: Tstd_Option_d7d56b19;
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
let mut v_86: Tstrata_types_StateNeed;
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
let mut v_88: Tstrata_types_Expr;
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
let mut v_89: Tstrata_types_Expr;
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
let mut v_90: Tstrata_types_Expr;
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
let mut v_91: Tstrata_types_Expr;
let mut v_92: Tstrata_types_Expr;
let mut t_93: Tstd_Option_d7d56b19;
let mut r_95: Tstd_Option_d7d56b19;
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
let mut v_94: Tstrata_types_StateNeed;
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
let mut v_96: Tstrata_types_Expr;
let mut v_97: Tstrata_types_Expr;
let mut t_98: Tstd_Option_d7d56b19;
let mut r_100: Tstd_Option_d7d56b19;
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
let mut v_99: Tstrata_types_StateNeed;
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
let mut v_101: Tstrata_types_Expr;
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
let mut v_102: Tstrata_types_Expr;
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
let mut v_103: Tstrata_types_Expr;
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
let mut v_104: Tstrata_types_Expr;
let mut v_105: Tstrata_types_Expr;
let mut v_106: Tstrata_types_Expr;
let mut v_107: Tstrata_types_Expr;
v_104 = __f0;
v_105 = __f1;
v_106 = __f2;
v_107 = __f3;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_o3(v_104, a1, a2, v_105, v_106, v_107);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_114: Tstrata_types_Expr;
let mut v_115: Tstrata_types_Expr;
let mut v_116: Tstrata_types_Expr;
let mut t_117: Tstd_Option_d7d56b19;
let mut r_122: Tstd_Option_d7d56b19;
v_114 = __f0;
v_115 = __f1;
v_116 = __f2;
t_117 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_114, a1.clone(), a2.clone());
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_118: Tstd_Option_d7d56b19;
let mut r_120: Tstd_Option_d7d56b19;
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
let mut v_119: Tstrata_types_StateNeed;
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
let mut v_121: Tstrata_types_StateNeed;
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
let mut v_124: Tstrata_types_Expr;
let mut v_125: Tstrata_types_Expr;
let mut t_126: Tstd_Option_d7d56b19;
let mut r_128: Tstd_Option_d7d56b19;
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
let mut v_127: Tstrata_types_StateNeed;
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
let mut v_129: Tstrata_types_Expr;
let mut v_130: Tstrata_types_Expr;
let mut t_131: Tstd_Option_d7d56b19;
let mut r_133: Tstd_Option_d7d56b19;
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
let mut v_132: Tstrata_types_StateNeed;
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
let mut v_135: Tstrata_types_Expr;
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
let mut v_136: Tstrata_types_Expr;
let mut v_137: Tstrata_types_Expr;
let mut t_138: Tstd_Option_d7d56b19;
let mut r_140: Tstd_Option_d7d56b19;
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
let mut v_139: Tstrata_types_StateNeed;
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
let mut v_141: Tstrata_types_Expr;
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
r_142 = __nm_c7541c5d03b436176();
}
}
}
return r_142;
}
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(mut a0: u32) -> u8 {
let mut t_19: u8;
let mut r_24: u8;
t_19 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_19) != 0 {
r_24 = 1u8;
} else {
let mut t_20: u8;
let mut r_23: u8;
t_20 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_20) != 0 {
r_23 = 1u8;
} else {
let mut t_21: Big;
let mut t_22: Big;
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(95i64);
r_23 = __nm_beq(t_21, t_22);
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o0(mut v_3: Tstrata_types_Scope, mut a1: Tstrata_kernel_expr_Env, mut v_4: Arc<String>, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut r_6: Tstd_Option_f8e46209;
let mut r_55: Tstd_Option_d7d56b19;
let mut r_142: Tstd_Option_d7d56b19;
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
r_55 = __nm_c7541c5d03b436176();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_7: Tstrata_types_Record;
let mut x_8: Tstrata_types_FieldId;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_28: u8;
let mut t_29: u8;
let mut r_54: Tstd_Option_d7d56b19;
v_7 = __f0;
x_8 = Tstrata_types_FieldId { f_0: v_4.clone() };
t_9 = k_std_str_char_len_96e96389(v_4.clone());
t_10 = Big::S(1i64);
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_28 = 0u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_27: u8;
t_12 = Big::S(64i64);
t_13 = k_std_str_char_len_96e96389(v_4.clone());
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
r_27 = 0u8;
} else {
let mut t_15: Big;
let mut t_16: u32;
let mut t_17: u8;
let mut r_26: u8;
t_15 = Big::S(0i64);
t_16 = k_std_str_char_at_1cb2f1fd_u(v_4.clone(), t_15);
t_17 = k_std_char_is_ascii_lower_bf9a6c9e(t_16);
if (t_17) != 0 {
let mut t_25: Arc<dyn Fn(u32) -> u8>;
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
r_54 = __nm_c7541c5d03b436176();
} else {
let mut x_30: Tstrata_types_Value;
let mut r_53: Tstd_Option_d7d56b19;
x_30 = k_strata_kernel_state_Record_get_4ef205d7_u(v_7.clone(), x_8.clone());
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_35: Tstrata_types_RecordId;
let mut x_36: Tstrata_types_RecordId;
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_38: Tstrata_types_TenantSchema;
let mut t_39: Tstd_Option_c840c1c2;
let mut r_42: Tstd_Option_0e9265c3;
let mut r_44: Tstd_Option_7c596d00;
let mut r_51: Tstd_Option_d7d56b19;
v_35 = __f0;
x_36 = v_35;
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_38 = a2.f_0.f_5.clone();
t_39 = k_std_map_get_72d7be2b_u(t_37, t_38.f_1, v_7.f_1);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_42 = __nm_c40fe626116957586();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_40: Tstrata_types_ObjectTypeDef;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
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
r_44 = __nm_c3be3d1401b04b4c7();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_43: Tstrata_types_FieldDef;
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
r_51 = __nm_c7541c5d03b436176();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_45: Tstd_Tuple3_80823475;
let mut r_50: Tstd_Option_d7d56b19;
v_45 = __f0;
if (v_45.f_2) != 0 {
r_50 = __nm_c7541c5d03b436176();
} else {
let mut t_46: Tstrata_types_Result_0fb4ac60;
let mut r_49: Tstd_Option_d7d56b19;
t_46 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a2, v_45.f_0, x_36);
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
r_49 = __nm_c7541c5d03b436176();
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_48: Tstrata_types_DomainError;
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
_ => {
r_53 = __nm_c7541c5d03b436176();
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
return r_142;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o1(mut v_59: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_60: Tstd_Option_d7d56b19;
let mut t_61: Tstd_Option_d7d56b19;
let mut t_63: u64;
let mut t_64: u64;
let mut r_142: Tstd_Option_d7d56b19;
t_60 = __nm_c7541c5d03b436176();
t_61 = t_60;
t_63 = 0u64;
t_64 = (v_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.expr.first_missing");
let mut t_62: Tstrata_types_Expr;
let mut r_67: Tstd_Option_d7d56b19;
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
return r_142;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o2(mut v_68: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_69: Tstd_Option_d7d56b19;
let mut t_70: Tstd_Option_d7d56b19;
let mut t_72: u64;
let mut t_73: u64;
let mut r_142: Tstd_Option_d7d56b19;
t_69 = __nm_c7541c5d03b436176();
t_70 = t_69;
t_72 = 0u64;
t_73 = (v_68.len() as u64);
'l_L_74: loop {
__nm_tick("strata.kernel.expr.first_missing");
let mut t_71: Tstrata_types_Expr;
let mut r_76: Tstd_Option_d7d56b19;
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
return r_142;
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_o3(mut v_104: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup, mut v_105: Tstrata_types_Expr, mut v_106: Tstrata_types_Expr, mut v_107: Tstrata_types_Expr) -> Tstd_Option_d7d56b19 {
let mut t_108: Tstd_Option_d7d56b19;
let mut r_113: Tstd_Option_d7d56b19;
let mut r_142: Tstd_Option_d7d56b19;
t_108 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_104.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_109: Tstd_Option_d7d56b19;
let mut r_111: Tstd_Option_d7d56b19;
t_109 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_105.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_111 = k_strata_kernel_expr_ancestor_missing_da576869_u(v_104, v_105, v_106, v_107, a1, a2);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_110: Tstrata_types_StateNeed;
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
let mut v_112: Tstrata_types_StateNeed;
v_112 = __f0;
r_113 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_113;
return r_142;
}

pub fn k_strata_kernel_expr_holds_7b3c8b1f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_kernel_expr_Scopes;
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env;
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(a0, t_1);
}

pub fn k_strata_kernel_expr_missing_d44c9965_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_d7d56b19 {
let mut r_1: Tstd_Option_d7d56b19;
{ let __nm_s = a1.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
r_1 = __nm_c7541c5d03b436176();
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
let mut v_0: Tstrata_kernel_rules_Lookup;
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

pub fn k_strata_kernel_expr_system_attribute_0b598687_u(mut a0: Tstrata_types_Record, mut a1: Arc<String>) -> Tstd_Option_c822ccc5 {
let mut t_0: u8;
let mut r_18: Tstd_Option_c822ccc5;
t_0 = __nm_seq(&*{a1.as_str()}, &*{"$id"});
if (t_0) != 0 {
let mut t_1: Tstrata_types_Value;
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a0.f_0)) };
r_18 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_1)) };
} else {
let mut t_2: u8;
let mut r_17: Tstd_Option_c822ccc5;
t_2 = __nm_seq(&*{a1.as_str()}, &*{"$version"});
if (t_2) != 0 {
let mut t_3: i64;
let mut t_4: Tstrata_types_Value;
t_3 = ((a0.f_2) as i64);
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_3)) };
r_17 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_4)) };
} else {
let mut t_5: u8;
let mut r_16: Tstd_Option_c822ccc5;
t_5 = __nm_seq(&*{a1.as_str()}, &*{"$created_at"});
if (t_5) != 0 {
let mut t_6: i64;
let mut t_7: Tstrata_types_Value;
t_6 = a0.f_4.f_0;
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_6)) };
r_16 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_7)) };
} else {
let mut t_8: u8;
let mut r_15: Tstd_Option_c822ccc5;
t_8 = __nm_seq(&*{a1.as_str()}, &*{"$updated_at"});
if (t_8) != 0 {
let mut t_9: i64;
let mut t_10: Tstrata_types_Value;
t_9 = a0.f_5.f_0;
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
r_15 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_10)) };
} else {
let mut t_11: u8;
let mut r_14: Tstd_Option_c822ccc5;
t_11 = __nm_seq(&*{a1}, &*{"$created_by"});
if (t_11) != 0 {
let mut r_13: Tstrata_types_Value;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_13 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_12: Tstrata_types_PrincipalId;
v_12 = __f0;
r_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_12.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_13)) };
} else {
r_14 = __nm_c12b78aca4344a45f();
}
r_15 = r_14;
}
r_16 = r_15;
}
r_17 = r_16;
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_intent_Check_fail_a37ca752_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_Check_pass_7f0fbc71_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 1u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstd_Option_d7d56b19;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0();
t_1 = __nm_c7541c5d03b436176();
return Tstrata_types_DomainError { f_0: a0, f_1: a1, f_2: t_0, f_3: t_1 };
}

fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0, k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0__nm_init)) }

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_u(mut a0: Tstrata_types_DomainError, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_0: a0.f_0, f_1: a0.f_1, f_2: a1, f_3: a0.f_3 };
}

pub fn k_strata_kernel_json_bool_34b91b0e(mut a0: u8) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0)) };
}

pub fn k_strata_kernel_json_escape_to_a41e4b36_u(mut a0: Arc<Vec<u8>>, mut a1: Arc<String>) -> Arc<Vec<u8>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Big>>;
let mut t_3: Arc<Vec<u8>>;
let mut t_5: u64;
let mut t_6: u64;
t_0 = Big::S(0i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a1.as_str()})) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = a0;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.json.escape_to");
let mut t_4: Big;
let mut t_8: Big;
let mut x_9: u8;
let mut t_10: u8;
let mut r_47: Arc<Vec<u8>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = __nm_bofu(((__nm_sblen(&*{a1.as_str()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{"str.byteAt: index out of range"});
} else {
}
x_9 = __nm_sbat(&*{a1.as_str()}, ((__nm_btos(t_4)) as u64));
t_10 = (((x_9) == (34u8)) as u8);
if (t_10) != 0 {
let mut t_11: Arc<Vec<u8>>;
t_11 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_47 = { let mut __t = t_11; let __v = 34u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_12: u8;
let mut r_46: Arc<Vec<u8>>;
t_12 = (((x_9) == (92u8)) as u8);
if (t_12) != 0 {
let mut t_13: Arc<Vec<u8>>;
t_13 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_46 = { let mut __t = t_13; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_14: u8;
let mut r_45: Arc<Vec<u8>>;
t_14 = (((x_9) == (8u8)) as u8);
if (t_14) != 0 {
let mut t_15: Arc<Vec<u8>>;
t_15 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_45 = { let mut __t = t_15; let __v = 98u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_16: u8;
let mut r_44: Arc<Vec<u8>>;
t_16 = (((x_9) == (12u8)) as u8);
if (t_16) != 0 {
let mut t_17: Arc<Vec<u8>>;
t_17 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_44 = { let mut __t = t_17; let __v = 102u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_18: u8;
let mut r_43: Arc<Vec<u8>>;
t_18 = (((x_9) == (10u8)) as u8);
if (t_18) != 0 {
let mut t_19: Arc<Vec<u8>>;
t_19 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_43 = { let mut __t = t_19; let __v = 110u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_20: u8;
let mut r_42: Arc<Vec<u8>>;
t_20 = (((x_9) == (13u8)) as u8);
if (t_20) != 0 {
let mut t_21: Arc<Vec<u8>>;
t_21 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_42 = { let mut __t = t_21; let __v = 114u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_22: u8;
let mut r_41: Arc<Vec<u8>>;
t_22 = (((x_9) == (9u8)) as u8);
if (t_22) != 0 {
let mut t_23: Arc<Vec<u8>>;
t_23 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
r_41 = { let mut __t = t_23; let __v = 116u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
let mut t_24: u8;
let mut r_40: Arc<Vec<u8>>;
t_24 = (((x_9) < (32u8)) as u8);
if (t_24) != 0 {
let mut t_25: Arc<Vec<u8>>;
let mut t_26: Arc<Vec<u8>>;
let mut t_27: Arc<Vec<u8>>;
let mut t_28: Arc<Vec<u8>>;
let mut t_29: u8;
let mut t_30: u8;
let mut t_31: u8;
let mut r_32: u8;
let mut t_33: u8;
let mut t_34: Arc<Vec<u8>>;
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
let mut r_38: u8;
let mut t_39: u8;
t_25 = { let mut __t = t_3; let __v = 92u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = 117u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = 48u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = 48u8; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
if ((((4u8) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{"shift amount out of range"});
} else {
}
t_29 = (x_9).wrapping_shr((4u8) as u32);
if ((((4u8) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.escape_to", &*{"shift amount out of range"});
} else {
}
t_30 = (x_9).wrapping_shr((4u8) as u32);
t_31 = (((t_30) < (10u8)) as u8);
if (t_31) != 0 {
r_32 = 48u8;
} else {
r_32 = 87u8;
}
t_33 = (t_29).wrapping_add(r_32);
t_34 = { let mut __t = t_28; let __v = t_33; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
t_35 = ((x_9) & (15u8));
t_36 = ((x_9) & (15u8));
t_37 = (((t_36) < (10u8)) as u8);
if (t_37) != 0 {
r_38 = 48u8;
} else {
r_38 = 87u8;
}
t_39 = (t_35).wrapping_add(r_38);
r_40 = { let mut __t = t_34; let __v = t_39; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
} else {
r_40 = { let mut __t = t_3; let __v = x_9; __nm_push("strata.kernel.json.escape_to", &mut __t, __v); __t };
}
r_41 = r_40;
}
r_42 = r_41;
}
r_43 = r_42;
}
r_44 = r_43;
}
r_45 = r_44;
}
r_46 = r_45;
}
r_47 = r_46;
}
t_3 = r_47;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_json_i64_7274323c(mut a0: i64) -> Tstrata_types_Json {
let mut t_0: Big;
let mut t_1: Arc<String>;
t_0 = __nm_bofs(((a0) as i128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_json_str_a5e0b490(mut a0: Arc<String>) -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0)) };
}

pub fn k_strata_kernel_json_str_array_aed2592a_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_0, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
}

pub fn k_strata_kernel_json_str_join_b483ab00_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_2: u64;
let mut t_3: u64;
let mut x_8: Arc<String>;
let mut t_9: Arc<String>;
t_0 = __nm_t3776096e9733584b();
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.str.join");
let mut t_1: Arc<String>;
let mut t_5: u8;
let mut r_7: Arc<String>;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = __nm_seq(&*{t_0.as_str()}, &*{""});
if (t_5) != 0 {
r_7 = t_1;
} else {
let mut t_6: Arc<String>;
t_6 = __nm_cat(t_0, &*{","});
r_7 = __nm_cat(t_6, &*{t_1});
}
t_0 = r_7;
t_2 = (t_2).wrapping_add(1u64);
}
x_8 = t_0;
t_9 = __nm_cat(a1, &*{x_8});
return __nm_cat(t_9, &*{a2});
}

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<String> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, a0.f_0);
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_23: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_23 = __nm_t9b6f773ca321876b();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<dyn Fn(u8) -> Tstrata_types_Json>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: u8| -> Tstrata_types_Json { k_strata_kernel_json_bool_34b91b0e(_a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_eee8bc13_u(t_1, v_0);
t_3 = __nm_cat(__nm_td581b20c7077afd4(), &*{t_2});
r_23 = __nm_cat(t_3, &*{"}"});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_4: i64;
let mut t_5: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_str_via_a1ced0dd_u(t_5, v_4);
t_7 = __nm_cat(__nm_t86c1a12869404014(), &*{t_6});
r_23 = __nm_cat(t_7, &*{"}"});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_str_via_633b9aef_u(t_9, v_8);
t_11 = __nm_cat(__nm_t37e236fe44b47346(), &*{t_10});
r_23 = __nm_cat(t_11, &*{"}"});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_12: i64;
let mut t_13: Arc<dyn Fn(i64) -> Tstrata_types_Json>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_14 = k_strata_kernel_json_str_via_a1ced0dd_u(t_13, v_12);
t_15 = __nm_cat(__nm_t5abcc2f43b5de8f2(), &*{t_14});
r_23 = __nm_cat(t_15, &*{"}"});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_16: Tstrata_types_RecordId;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_json_str_types_RecordId_d5579923(v_16);
t_18 = __nm_cat(__nm_t19a8ac2a85bdac0e(), &*{t_17});
r_23 = __nm_cat(t_18, &*{"}"});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Value>>;
let mut t_20: Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<String> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<String>>) };
t_21 = k_strata_kernel_json_str_array_aed2592a_u(t_20, v_19);
t_22 = __nm_cat(__nm_tc6a75dc591a18b2d(), &*{t_21});
r_23 = __nm_cat(t_22, &*{"}"});
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_json_str_via_557ae7ec_u(mut a0: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a1: u64) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_633b9aef_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_a1ced0dd_u(mut a0: Arc<dyn Fn(i64) -> Tstrata_types_Json>, mut a1: i64) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_eee8bc13_u(mut a0: Arc<dyn Fn(u8) -> Tstrata_types_Json>, mut a1: u8) -> Arc<String> {
let mut t_0: Tstrata_types_Json;
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_text_9f83c7e0(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<Vec<u8>>;
let mut t_1: Arc<Vec<u8>>;
let mut t_2: Arc<Vec<u8>>;
t_0 = k_strata_kernel_json_text_9f83c7e0_k1aca4643();
t_1 = k_strata_kernel_json_text_to_21d367a0_u(a0, t_0);
t_2 = k_std_unicode_bytes_of_93048f3a(t_1);
if (((((std::str::from_utf8(&*{t_2.clone()}).is_ok() as u8)) == (0u8)) as u8)) != 0 {
__nm_fail("strata.kernel.json.text", &*{"str.ofBytes: not valid UTF-8"});
} else {
}
return (match std::str::from_utf8(&*{t_2}) { Ok(__nm_s) => { __nm_alloc(__nm_s.len()); Arc::new(String::from(__nm_s)) }, Err(_) => __nm_trap() });
}

fn k_strata_kernel_json_text_9f83c7e0_k1aca4643__nm_init() -> Arc<Vec<u8>> {
return Arc::new(Vec::<u8>::new());
}

pub fn k_strata_kernel_json_text_9f83c7e0_k1aca4643() -> Arc<Vec<u8>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_text_9f83c7e0_k1aca4643, k_strata_kernel_json_text_9f83c7e0_k1aca4643__nm_init)) }

pub fn k_strata_kernel_json_text_to_21d367a0_u(mut a0: Tstrata_types_Json, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut r_45: Arc<Vec<u8>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_0: Arc<Vec<u8>>;
t_0 = k_std_str_bytes_33c0a508(__nm_t77413b11a83af426());
r_45 = k_std_array_concat_83910b24_u(a1, t_0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_1: u8;
let mut r_4: Arc<Vec<u8>>;
v_1 = __f0;
if (v_1) != 0 {
let mut t_2: Arc<Vec<u8>>;
t_2 = k_std_str_bytes_33c0a508(__nm_t604a7d77e9238547());
r_4 = k_std_array_concat_83910b24_u(a1, t_2);
} else {
let mut t_3: Arc<Vec<u8>>;
t_3 = k_std_str_bytes_33c0a508(__nm_tb4fa2cc3b3605c12());
r_4 = k_std_array_concat_83910b24_u(a1, t_3);
}
r_45 = r_4;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<Vec<u8>>;
v_5 = __f0;
t_6 = k_std_str_bytes_33c0a508(v_5);
r_45 = k_std_array_concat_83910b24_u(a1, t_6);
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_7: Arc<String>;
let mut t_8: Arc<Vec<u8>>;
let mut t_9: Arc<Vec<u8>>;
v_7 = __f0;
t_8 = { let mut __t = a1; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_9 = k_strata_kernel_json_escape_to_a41e4b36_u(t_8, v_7);
r_45 = { let mut __t = t_9; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Json>>;
let mut t_11: Arc<Vec<u8>>;
let mut t_12: Arc<Vec<u8>>;
let mut t_14: u64;
let mut t_15: u64;
v_10 = __f0;
t_11 = { let mut __t = a1; let __v = 91u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_12 = t_11;
t_14 = 0u64;
t_15 = (v_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.text_to");
let mut t_13: Tstrata_types_Json;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut r_23: Arc<Vec<u8>>;
let mut x_24: Arc<Vec<u8>>;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_10[__nm_ix(t_14)].clone();
t_17 = __nm_bofu((((t_12.len() as u64)) as u128));
t_18 = Big::S(1i64);
t_19 = __nm_bsub(t_17, t_18);
t_20 = __nm_bofu((((t_12.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.text_to", &*{"array: out of bounds"});
} else {
}
t_21 = t_12[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
t_22 = (((t_21) == (91u8)) as u8);
if (t_22) != 0 {
r_23 = t_12;
} else {
r_23 = { let mut __t = t_12; let __v = 44u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
x_24 = r_23;
t_12 = k_strata_kernel_json_text_to_21d367a0_u(t_13, x_24);
t_14 = (t_14).wrapping_add(1u64);
}
r_45 = { let mut __t = t_12; let __v = 93u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Arc<Vec<u8>>;
let mut t_28: Arc<Vec<u8>>;
let mut t_30: u64;
let mut t_31: u64;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = { let mut __t = a1; let __v = 123u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.json.text_to");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut t_38: u8;
let mut r_39: Arc<Vec<u8>>;
let mut x_40: Arc<Vec<u8>>;
let mut t_41: Arc<Vec<u8>>;
let mut t_42: Arc<Vec<u8>>;
let mut t_43: Arc<Vec<u8>>;
let mut t_44: Arc<Vec<u8>>;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
t_33 = __nm_bofu((((t_28.len() as u64)) as u128));
t_34 = Big::S(1i64);
t_35 = __nm_bsub(t_33, t_34);
t_36 = __nm_bofu((((t_28.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("strata.kernel.json.text_to", &*{"array: out of bounds"});
} else {
}
t_37 = t_28[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
t_38 = (((t_37) == (123u8)) as u8);
if (t_38) != 0 {
r_39 = t_28;
} else {
r_39 = { let mut __t = t_28; let __v = 44u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
x_40 = r_39;
t_41 = { let mut __t = x_40; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_42 = k_strata_kernel_json_escape_to_a41e4b36_u(t_41, t_29.f_0);
t_43 = { let mut __t = t_42; let __v = 34u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = 58u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
t_28 = k_strata_kernel_json_text_to_21d367a0_u(t_29.f_1, t_44);
t_30 = (t_30).wrapping_add(1u64);
}
r_45 = { let mut __t = t_28; let __v = 125u8; __nm_push("strata.kernel.json.text_to", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_json_u64_08c95e84(mut a0: u64) -> Tstrata_types_Json {
let mut t_0: Big;
let mut t_1: Arc<String>;
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_1)) };
}

pub fn k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(mut a0: u8) -> u32 {
return 200u32;
}

pub fn k_strata_kernel_limits_MAX_READ_IDS_77935527(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(mut a0: u8) -> u32 {
return 10000u32;
}

pub fn k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(mut a0: u8) -> u32 {
return k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
}

pub fn k_strata_kernel_limits_MAX_TREE_NODES_e851182a(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_limits_encoded_len_e589fe17(mut a0: Tstrata_types_Value) -> Big {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_str_types_Value_7f808bc4(a0);
return __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
}

pub fn k_strata_kernel_model_FieldId_matches_a33749c4(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_4: u64;
let mut t_5: u64;
let mut x_57: Big;
let mut t_58: Big;
let mut t_59: u8;
let mut r_63: u8;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(0i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model.FieldId.matches");
let mut t_3: u32;
let mut x_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_56: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_2.clone(), t_8);
if (t_9) != 0 {
let mut t_10: Big;
let mut t_11: u8;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut r_16: Big;
t_10 = Big::S(97i64);
t_11 = __nm_ble(t_10, x_7.clone());
t_12 = Big::S(122i64);
t_13 = __nm_ble(x_7, t_12);
t_14 = ((t_11) & (t_13));
if (t_14) != 0 {
r_16 = Big::S(1i64);
} else {
let mut t_15: Big;
t_15 = Big::S(1i64);
r_16 = __nm_bneg(t_15);
}
r_56 = r_16;
} else {
let mut t_17: Big;
let mut t_18: u8;
let mut r_55: Big;
t_17 = Big::S(1i64);
t_18 = __nm_beq(t_2.clone(), t_17);
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: u8;
let mut t_21: Big;
let mut t_22: u8;
let mut t_23: u8;
let mut r_34: Big;
t_19 = Big::S(48i64);
t_20 = __nm_ble(t_19, x_7.clone());
t_21 = Big::S(57i64);
t_22 = __nm_ble(x_7.clone(), t_21);
t_23 = ((t_20) & (t_22));
if (t_23) != 0 {
r_34 = Big::S(2i64);
} else {
let mut t_24: Big;
let mut t_25: u8;
let mut r_33: Big;
t_24 = Big::S(95i64);
t_25 = __nm_beq(x_7.clone(), t_24);
if (t_25) != 0 {
r_33 = Big::S(2i64);
} else {
let mut t_26: Big;
let mut t_27: u8;
let mut t_28: Big;
let mut t_29: u8;
let mut t_30: u8;
let mut r_32: Big;
t_26 = Big::S(97i64);
t_27 = __nm_ble(t_26, x_7.clone());
t_28 = Big::S(122i64);
t_29 = __nm_ble(x_7, t_28);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
r_32 = Big::S(2i64);
} else {
let mut t_31: Big;
t_31 = Big::S(1i64);
r_32 = __nm_bneg(t_31);
}
r_33 = r_32;
}
r_34 = r_33;
}
r_55 = r_34;
} else {
let mut t_35: Big;
let mut t_36: u8;
let mut r_54: Big;
t_35 = Big::S(2i64);
t_36 = __nm_beq(t_2, t_35);
if (t_36) != 0 {
let mut t_37: Big;
let mut t_38: u8;
let mut t_39: Big;
let mut t_40: u8;
let mut t_41: u8;
let mut r_52: Big;
t_37 = Big::S(48i64);
t_38 = __nm_ble(t_37, x_7.clone());
t_39 = Big::S(57i64);
t_40 = __nm_ble(x_7.clone(), t_39);
t_41 = ((t_38) & (t_40));
if (t_41) != 0 {
r_52 = Big::S(2i64);
} else {
let mut t_42: Big;
let mut t_43: u8;
let mut r_51: Big;
t_42 = Big::S(95i64);
t_43 = __nm_beq(x_7.clone(), t_42);
if (t_43) != 0 {
r_51 = Big::S(2i64);
} else {
let mut t_44: Big;
let mut t_45: u8;
let mut t_46: Big;
let mut t_47: u8;
let mut t_48: u8;
let mut r_50: Big;
t_44 = Big::S(97i64);
t_45 = __nm_ble(t_44, x_7.clone());
t_46 = Big::S(122i64);
t_47 = __nm_ble(x_7, t_46);
t_48 = ((t_45) & (t_47));
if (t_48) != 0 {
r_50 = Big::S(2i64);
} else {
let mut t_49: Big;
t_49 = Big::S(1i64);
r_50 = __nm_bneg(t_49);
}
r_51 = r_50;
}
r_52 = r_51;
}
r_54 = r_52;
} else {
let mut t_53: Big;
t_53 = Big::S(1i64);
r_54 = __nm_bneg(t_53);
}
r_55 = r_54;
}
r_56 = r_55;
}
t_2 = r_56;
t_4 = (t_4).wrapping_add(1u64);
}
x_57 = t_2;
t_58 = Big::S(1i64);
t_59 = __nm_beq(x_57.clone(), t_58);
if (t_59) != 0 {
r_63 = 1u8;
} else {
let mut t_60: Big;
let mut t_61: u8;
let mut r_62: u8;
t_60 = Big::S(2i64);
t_61 = __nm_beq(x_57, t_60);
if (t_61) != 0 {
r_62 = 1u8;
} else {
r_62 = 0u8;
}
r_63 = r_62;
}
return r_63;
}

pub fn k_strata_kernel_model_FieldId_new_e8fb91f0(mut a0: Arc<String>) -> Tstrata_types_Result_b389dc1d {
let mut t_0: Big;
let mut t_1: Arc<Vec<u32>>;
let mut t_2: Big;
let mut t_3: u8;
let mut r_7: Tstrata_types_Result_b389dc1d;
t_0 = Big::S(64i64);
t_1 = k_std_str_chars_34ebed42(a0.clone());
t_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
r_7 = k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128();
} else {
let mut t_4: u8;
let mut r_6: Tstrata_types_Result_b389dc1d;
t_4 = k_strata_kernel_model_FieldId_matches_a33749c4(a0.clone());
if (t_4) != 0 {
let mut t_5: Tstrata_types_FieldId;
t_5 = Tstrata_types_FieldId { f_0: a0 };
r_6 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(t_5)) };
} else {
r_6 = k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58();
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128__nm_init() -> Tstrata_types_Result_b389dc1d {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation;
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: __nm_tdedb540cc20281e7(), f_1: __nm_t9d9e7e604f0b9448() };
return Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C1(t_0)) };
}

pub fn k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128() -> Tstrata_types_Result_b389dc1d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128, k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128__nm_init)) }

fn k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58__nm_init() -> Tstrata_types_Result_b389dc1d {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation;
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: __nm_tdedb540cc20281e7(), f_1: __nm_t2bdd614fcb6ccba3() };
return Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C1(t_0)) };
}

pub fn k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58() -> Tstrata_types_Result_b389dc1d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58, k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58__nm_init)) }

pub fn k_strata_kernel_model_ObjectTypeId_matches_aac73693(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_4: u64;
let mut t_5: u64;
let mut x_57: Big;
let mut t_58: Big;
let mut t_59: u8;
let mut r_63: u8;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(0i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model.ObjectTypeId.matches");
let mut t_3: u32;
let mut x_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_56: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_2.clone(), t_8);
if (t_9) != 0 {
let mut t_10: Big;
let mut t_11: u8;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut r_16: Big;
t_10 = Big::S(97i64);
t_11 = __nm_ble(t_10, x_7.clone());
t_12 = Big::S(122i64);
t_13 = __nm_ble(x_7, t_12);
t_14 = ((t_11) & (t_13));
if (t_14) != 0 {
r_16 = Big::S(1i64);
} else {
let mut t_15: Big;
t_15 = Big::S(1i64);
r_16 = __nm_bneg(t_15);
}
r_56 = r_16;
} else {
let mut t_17: Big;
let mut t_18: u8;
let mut r_55: Big;
t_17 = Big::S(1i64);
t_18 = __nm_beq(t_2.clone(), t_17);
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: u8;
let mut t_21: Big;
let mut t_22: u8;
let mut t_23: u8;
let mut r_34: Big;
t_19 = Big::S(48i64);
t_20 = __nm_ble(t_19, x_7.clone());
t_21 = Big::S(57i64);
t_22 = __nm_ble(x_7.clone(), t_21);
t_23 = ((t_20) & (t_22));
if (t_23) != 0 {
r_34 = Big::S(2i64);
} else {
let mut t_24: Big;
let mut t_25: u8;
let mut r_33: Big;
t_24 = Big::S(95i64);
t_25 = __nm_beq(x_7.clone(), t_24);
if (t_25) != 0 {
r_33 = Big::S(2i64);
} else {
let mut t_26: Big;
let mut t_27: u8;
let mut t_28: Big;
let mut t_29: u8;
let mut t_30: u8;
let mut r_32: Big;
t_26 = Big::S(97i64);
t_27 = __nm_ble(t_26, x_7.clone());
t_28 = Big::S(122i64);
t_29 = __nm_ble(x_7, t_28);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
r_32 = Big::S(2i64);
} else {
let mut t_31: Big;
t_31 = Big::S(1i64);
r_32 = __nm_bneg(t_31);
}
r_33 = r_32;
}
r_34 = r_33;
}
r_55 = r_34;
} else {
let mut t_35: Big;
let mut t_36: u8;
let mut r_54: Big;
t_35 = Big::S(2i64);
t_36 = __nm_beq(t_2, t_35);
if (t_36) != 0 {
let mut t_37: Big;
let mut t_38: u8;
let mut t_39: Big;
let mut t_40: u8;
let mut t_41: u8;
let mut r_52: Big;
t_37 = Big::S(48i64);
t_38 = __nm_ble(t_37, x_7.clone());
t_39 = Big::S(57i64);
t_40 = __nm_ble(x_7.clone(), t_39);
t_41 = ((t_38) & (t_40));
if (t_41) != 0 {
r_52 = Big::S(2i64);
} else {
let mut t_42: Big;
let mut t_43: u8;
let mut r_51: Big;
t_42 = Big::S(95i64);
t_43 = __nm_beq(x_7.clone(), t_42);
if (t_43) != 0 {
r_51 = Big::S(2i64);
} else {
let mut t_44: Big;
let mut t_45: u8;
let mut t_46: Big;
let mut t_47: u8;
let mut t_48: u8;
let mut r_50: Big;
t_44 = Big::S(97i64);
t_45 = __nm_ble(t_44, x_7.clone());
t_46 = Big::S(122i64);
t_47 = __nm_ble(x_7, t_46);
t_48 = ((t_45) & (t_47));
if (t_48) != 0 {
r_50 = Big::S(2i64);
} else {
let mut t_49: Big;
t_49 = Big::S(1i64);
r_50 = __nm_bneg(t_49);
}
r_51 = r_50;
}
r_52 = r_51;
}
r_54 = r_52;
} else {
let mut t_53: Big;
t_53 = Big::S(1i64);
r_54 = __nm_bneg(t_53);
}
r_55 = r_54;
}
r_56 = r_55;
}
t_2 = r_56;
t_4 = (t_4).wrapping_add(1u64);
}
x_57 = t_2;
t_58 = Big::S(1i64);
t_59 = __nm_beq(x_57.clone(), t_58);
if (t_59) != 0 {
r_63 = 1u8;
} else {
let mut t_60: Big;
let mut t_61: u8;
let mut r_62: u8;
t_60 = Big::S(2i64);
t_61 = __nm_beq(x_57, t_60);
if (t_61) != 0 {
r_62 = 1u8;
} else {
r_62 = 0u8;
}
r_63 = r_62;
}
return r_63;
}

pub fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147(mut a0: Arc<String>) -> Tstrata_types_Result_7a93bc8b {
let mut t_0: Big;
let mut t_1: Arc<Vec<u32>>;
let mut t_2: Big;
let mut t_3: u8;
let mut r_7: Tstrata_types_Result_7a93bc8b;
t_0 = Big::S(64i64);
t_1 = k_std_str_chars_34ebed42(a0.clone());
t_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
r_7 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e();
} else {
let mut t_4: u8;
let mut r_6: Tstrata_types_Result_7a93bc8b;
t_4 = k_strata_kernel_model_ObjectTypeId_matches_aac73693(a0.clone());
if (t_4) != 0 {
let mut t_5: Tstrata_types_ObjectTypeId;
t_5 = Tstrata_types_ObjectTypeId { f_0: a0 };
r_6 = Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C0(t_5)) };
} else {
r_6 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41();
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41__nm_init() -> Tstrata_types_Result_7a93bc8b {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation;
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: __nm_t39894d2441d20853(), f_1: __nm_t2bdd614fcb6ccba3() };
return Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C1(t_0)) };
}

pub fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41() -> Tstrata_types_Result_7a93bc8b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41, k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41__nm_init)) }

fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e__nm_init() -> Tstrata_types_Result_7a93bc8b {
let mut t_0: Tstrata_kernel_model_TypeConstraintViolation;
t_0 = Tstrata_kernel_model_TypeConstraintViolation { f_0: __nm_t39894d2441d20853(), f_1: __nm_t9d9e7e604f0b9448() };
return Tstrata_types_Result_7a93bc8b { v: Arc::new(__nm_Tstrata_types_Result_7a93bc8b::C1(t_0)) };
}

pub fn k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e() -> Tstrata_types_Result_7a93bc8b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e, k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e__nm_init)) }

pub fn k_strata_kernel_model_TypeConstraintViolat_02f7051a(mut a0: Tstrata_kernel_model_TypeConstraintViolation) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_0 = __nm_cat(__nm_tecb33fca1e10cfc7(), &*{a0.f_0});
t_1 = __nm_cat(t_0, &*{" breaks its "});
t_2 = __nm_cat(t_1, &*{a0.f_1});
return __nm_cat(t_2, &*{" constraint"});
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(mut a0: Arc<Vec<Tstrata_types_Expr>>, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Arc<String>) -> Arc<String> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_20: Arc<String>;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_20 = __nm_cat(a3, &*{a2});
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Arc<Vec<Big>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_9: u64;
let mut t_10: u64;
t_3 = Big::S(0i64);
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = k_std_array_range_b5e8a0dd_u(t_3, t_4);
t_6 = __nm_cat(a3, &*{"("});
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_joined");
let mut t_8: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Tstrata_types_Expr;
let mut t_19: Arc<String>;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_8.clone(), t_12);
if (t_13) != 0 {
r_15 = __nm_t3776096e9733584b();
} else {
let mut t_14: Arc<String>;
t_14 = __nm_cat(__nm_ta7ce2e9ba5625416(), &*{a1.as_str()});
r_15 = __nm_cat(t_14, &*{" "});
}
t_16 = __nm_cat(t_7, &*{r_15});
t_17 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_joined", &*{"array: out of bounds"});
} else {
}
t_18 = a0[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
t_19 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_18);
t_7 = __nm_cat(t_16, &*{t_19});
t_9 = (t_9).wrapping_add(1u64);
}
r_20 = __nm_cat(t_7, &*{")"});
}
return r_20;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_138d018c(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_4: u64;
let mut t_5: u64;
let mut t_29: Big;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = Big::S(3i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_slug");
let mut t_3: u32;
let mut x_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_28: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_2.clone(), t_8);
if (t_9) != 0 {
r_28 = Big::S(0i64);
} else {
let mut t_10: Big;
let mut t_11: u8;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: Big;
let mut t_16: u8;
let mut t_17: Big;
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: u8;
let mut r_27: Big;
t_10 = Big::S(97i64);
t_11 = __nm_ble(t_10, x_7.clone());
t_12 = Big::S(122i64);
t_13 = __nm_ble(x_7.clone(), t_12);
t_14 = ((t_11) & (t_13));
t_15 = Big::S(48i64);
t_16 = __nm_ble(t_15, x_7.clone());
t_17 = Big::S(57i64);
t_18 = __nm_ble(x_7.clone(), t_17);
t_19 = ((t_16) & (t_18));
t_20 = ((t_14) | (t_19));
if (t_20) != 0 {
r_27 = Big::S(1i64);
} else {
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Big;
t_21 = Big::S(45i64);
t_22 = __nm_beq(x_7, t_21);
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: u8;
let mut r_25: Big;
t_23 = Big::S(1i64);
t_24 = __nm_beq(t_2, t_23);
if (t_24) != 0 {
r_25 = Big::S(2i64);
} else {
r_25 = Big::S(0i64);
}
r_26 = r_25;
} else {
r_26 = Big::S(0i64);
}
r_27 = r_26;
}
r_28 = r_27;
}
t_2 = r_28;
t_4 = (t_4).wrapping_add(1u64);
}
t_29 = Big::S(1i64);
return __nm_beq(t_2, t_29);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value, mut a2: u8) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Result_f9bc265d;
let mut r_7: Tstrata_types_Result_862bda5f;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_1: u8;
let mut r_5: Tstrata_types_Result_862bda5f;
v_1 = __f0;
if (v_1) != 0 {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: Tstrata_types_Value;
t_2 = k_strata_types_Value_eq_f48447d0_u(a0, a1);
t_3 = (((t_2) == (a2)) as u8);
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_3)) };
r_5 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_4)) };
} else {
r_5 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2();
}
r_7 = r_5;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_6: Tstrata_types_EvalError;
v_6 = __f0;
r_7 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2, k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_3: u8;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_3550992f(a0.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
t_1 = k_std_str_grapheme_count_2b5b6d92(a0);
t_2 = Big::S(1i64);
r_3 = __nm_beq(t_1, t_2);
} else {
r_3 = 0u8;
}
return r_3;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(mut a0: Arc<Vec<Tstrata_types_Result_862bda5f>>, mut a1: u8, mut a2: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut t_0: u8;
let mut t_1: Tstrata_types_Value;
let mut t_2: Tstrata_types_Result_862bda5f;
let mut t_3: Tstrata_types_Result_862bda5f;
let mut t_5: u64;
let mut t_6: u64;
t_0 = ((a1) ^ (1u8));
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_0)) };
t_2 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.kleene");
let mut t_4: Tstrata_types_Result_862bda5f;
let mut r_55: Tstrata_types_Result_862bda5f;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_8: Tstrata_types_Value;
let mut r_53: Tstrata_types_Result_862bda5f;
v_8 = __f0.clone();
{ let __nm_s = v_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
let mut r_26: Tstrata_types_Result_862bda5f;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_9: Tstrata_types_Value;
let mut r_24: Tstrata_types_Result_862bda5f;
v_9 = __f0;
{ let __nm_s = v_9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_24 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_10: u8;
let mut t_11: u8;
let mut r_13: Tstrata_types_Result_862bda5f;
v_10 = __f0.clone();
t_11 = (((v_10) == (a1)) as u8);
if (t_11) != 0 {
let mut t_12: Tstrata_types_Value;
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_13 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_12)) };
} else {
r_13 = t_3;
}
r_24 = r_13;
}
_ => {
let mut t_15: Tstrata_types_EvalError;
t_15 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_9);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_15)) };
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_25: Tstrata_types_EvalError;
v_25 = __f0;
r_26 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_26;
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_27: u8;
let mut t_28: u8;
let mut r_47: Tstrata_types_Result_862bda5f;
v_27 = __f0;
t_28 = (((v_27) == (a1)) as u8);
if (t_28) != 0 {
r_47 = t_3;
} else {
let mut r_46: Tstrata_types_Result_862bda5f;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_29: Tstrata_types_Value;
let mut r_44: Tstrata_types_Result_862bda5f;
v_29 = __f0;
{ let __nm_s = v_29.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_44 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_30: u8;
let mut t_31: u8;
let mut r_33: Tstrata_types_Result_862bda5f;
v_30 = __f0.clone();
t_31 = (((v_30) == (a1)) as u8);
if (t_31) != 0 {
let mut t_32: Tstrata_types_Value;
t_32 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(a1)) };
r_33 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_32)) };
} else {
r_33 = t_3;
}
r_44 = r_33;
}
_ => {
let mut t_35: Tstrata_types_EvalError;
t_35 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(a2.clone(), v_29);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_35)) };
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_45: Tstrata_types_EvalError;
v_45 = __f0;
r_46 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
r_53 = r_47;
}
_ => {
r_53 = t_3;
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_55 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_55;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595, k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<Vec<u32>>;
let mut x_1: Big;
let mut t_3: Arc<dyn Fn(u32) -> Big>;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: u64;
let mut t_6: u64;
let mut x_8: Arc<Vec<Big>>;
let mut t_9: Big;
let mut t_10: u8;
let mut r_100: u8;
let mut r_217: u8;
x_0 = k_std_str_chars_34ebed42(a0);
x_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_3 = { (Arc::new(move |_a0: u32| -> Big { k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_2(_a0) }) as Arc<dyn Fn(u32) -> Big>) };
t_4 = Arc::new(Vec::<Big>::new());
t_5 = 0u64;
t_6 = (x_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(t_3.clone()))(x_0[__nm_ix(t_5)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
x_8 = t_4;
t_9 = Big::S(2i64);
t_10 = __nm_beq(x_1.clone(), t_9);
if (t_10) != 0 {
r_100 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_o0(x_8.clone());
} else {
r_100 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_o1(x_1.clone(), x_8.clone());
}
if (r_100) != 0 {
r_217 = 1u8;
} else {
r_217 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_o2(x_1, x_8, x_0);
}
return r_217;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983__nm_init() -> Arc<Vec<u32>> {
return Arc::new(Vec::<u32>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983() -> Arc<Vec<u32>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983, k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init() -> Tstd_Tuple2_ae8f356c {
let mut t_0: Arc<Vec<Arc<Vec<u32>>>>;
let mut t_1: Arc<Vec<u32>>;
t_0 = Arc::new(Vec::<Arc<Vec<u32>>>::new());
t_1 = Arc::new(Vec::<u32>::new());
return Tstd_Tuple2_ae8f356c { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d() -> Tstd_Tuple2_ae8f356c { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d, k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_115(mut a0: Big) -> u8 {
let mut t_116: Big;
let mut t_117: u8;
let mut t_118: Big;
let mut t_119: u8;
t_116 = Big::S(917536i64);
t_117 = __nm_ble(t_116, a0.clone());
t_118 = Big::S(917630i64);
t_119 = __nm_ble(a0, t_118);
return ((t_117) & (t_119));
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_143(mut a0: Arc<Vec<u32>>) -> u8 {
let mut x_144: Big;
let mut t_145: Big;
let mut t_146: u8;
let mut r_214: u8;
x_144 = __nm_bofu((((a0.len() as u64)) as u128));
t_145 = Big::S(0i64);
t_146 = __nm_beq(x_144.clone(), t_145);
if (t_146) != 0 {
r_214 = 0u8;
} else {
let mut t_147: Big;
let mut t_148: Big;
let mut x_149: u32;
let mut t_150: Big;
let mut x_151: Big;
let mut t_152: Big;
let mut t_153: Big;
let mut x_154: Arc<Vec<u32>>;
let mut t_155: u8;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: u8;
let mut t_159: Big;
let mut t_160: Big;
let mut t_161: u8;
let mut t_162: u8;
let mut t_163: u8;
let mut t_164: u8;
let mut t_165: Big;
let mut t_166: Big;
let mut t_167: u8;
let mut t_168: Big;
let mut t_169: Big;
let mut t_170: u8;
let mut t_171: u8;
let mut t_172: Big;
let mut t_173: Big;
let mut t_174: u8;
let mut t_175: u8;
let mut t_176: Big;
let mut t_177: Big;
let mut t_178: u8;
let mut t_179: u8;
let mut t_180: u8;
let mut t_181: u8;
let mut r_213: u8;
t_147 = Big::S(0i64);
t_148 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_147.clone(), Big::S(0i64))) | (__nm_ble(t_148, t_147.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
x_149 = a0[__nm_ix(((__nm_btos(t_147)) as u64))].clone();
t_150 = Big::S(1i64);
x_151 = __nm_bsub(x_144, t_150);
t_152 = Big::S(1i64);
t_153 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_152.clone(), Big::S(0i64))) | (((__nm_blt(x_151.clone(), Big::S(0i64))) | (((__nm_blt(t_153.clone(), t_152.clone())) | (__nm_blt(__nm_bsub(t_153.clone(), t_152.clone()), x_151.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
x_154 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", a0, ((__nm_btos(t_152)) as u64), ((__nm_btos(x_151.clone())) as u64));
t_155 = k_strata_kernel_model_core_tenant_rule_lan_8b60def1(x_149);
t_156 = Big::S(127462i64);
t_157 = k_std_char_code_b1b749bb(x_149);
t_158 = __nm_ble(t_156, t_157);
t_159 = k_std_char_code_b1b749bb(x_149);
t_160 = Big::S(127487i64);
t_161 = __nm_ble(t_159, t_160);
t_162 = ((t_158) & (t_161));
t_163 = ((t_162) ^ (1u8));
t_164 = ((t_155) & (t_163));
t_165 = Big::S(48i64);
t_166 = k_std_char_code_b1b749bb(x_149);
t_167 = __nm_ble(t_165, t_166);
t_168 = k_std_char_code_b1b749bb(x_149);
t_169 = Big::S(57i64);
t_170 = __nm_ble(t_168, t_169);
t_171 = ((t_167) & (t_170));
t_172 = k_std_char_code_b1b749bb(x_149);
t_173 = Big::S(35i64);
t_174 = __nm_beq(t_172, t_173);
t_175 = ((t_171) | (t_174));
t_176 = k_std_char_code_b1b749bb(x_149);
t_177 = Big::S(42i64);
t_178 = __nm_beq(t_176, t_177);
t_179 = ((t_175) | (t_178));
t_180 = ((t_179) ^ (1u8));
t_181 = ((t_164) & (t_180));
if (t_181) != 0 {
let mut t_182: Big;
let mut t_183: u8;
let mut r_189: u8;
let mut x_190: u8;
let mut r_195: Arc<Vec<u32>>;
let mut x_196: Arc<Vec<u32>>;
let mut x_197: Big;
let mut t_198: Big;
let mut t_199: u8;
let mut r_205: u8;
let mut x_206: u8;
let mut t_207: Big;
let mut t_208: u8;
let mut t_209: u8;
let mut t_210: u8;
let mut t_211: u8;
let mut t_212: u8;
t_182 = Big::S(0i64);
t_183 = __nm_blt(t_182, x_151.clone());
if (t_183) != 0 {
let mut t_184: Big;
let mut t_185: Big;
let mut t_186: u32;
let mut t_187: u8;
let mut t_188: u8;
t_184 = Big::S(0i64);
t_185 = __nm_bofu((((x_154.len() as u64)) as u128));
if (((__nm_blt(t_184.clone(), Big::S(0i64))) | (__nm_ble(t_185, t_184.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_186 = x_154[__nm_ix(((__nm_btos(t_184)) as u64))].clone();
t_187 = k_strata_kernel_model_core_tenant_rule_lan_f44d439f(t_186);
t_188 = k_strata_kernel_model_core_tenant_rule_lan_b643c33d(x_149);
r_189 = ((t_187) & (t_188));
} else {
r_189 = 0u8;
}
x_190 = r_189;
if (x_190) != 0 {
let mut t_191: Big;
let mut t_192: Big;
let mut t_193: Big;
let mut t_194: Big;
t_191 = Big::S(1i64);
t_192 = Big::S(1i64);
t_193 = __nm_bsub(x_151, t_192);
t_194 = __nm_bofu((((x_154.len() as u64)) as u128));
if (((__nm_blt(t_191.clone(), Big::S(0i64))) | (((__nm_blt(t_193.clone(), Big::S(0i64))) | (((__nm_blt(t_194.clone(), t_191.clone())) | (__nm_blt(__nm_bsub(t_194.clone(), t_191.clone()), t_193.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
r_195 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", x_154, ((__nm_btos(t_191)) as u64), ((__nm_btos(t_193)) as u64));
} else {
r_195 = x_154;
}
x_196 = r_195;
x_197 = __nm_bofu((((x_196.len() as u64)) as u128));
t_198 = Big::S(1i64);
t_199 = __nm_beq(x_197.clone(), t_198);
if (t_199) != 0 {
let mut t_200: Big;
let mut t_201: Big;
let mut t_202: u32;
let mut t_203: Big;
let mut t_204: Big;
t_200 = Big::S(0i64);
t_201 = __nm_bofu((((x_196.len() as u64)) as u128));
if (((__nm_blt(t_200.clone(), Big::S(0i64))) | (__nm_ble(t_201, t_200.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_202 = {x_196}[__nm_ix(((__nm_btos(t_200)) as u64))].clone();
t_203 = k_std_char_code_b1b749bb(t_202);
t_204 = Big::S(65039i64);
r_205 = __nm_beq(t_203, t_204);
} else {
r_205 = 0u8;
}
x_206 = r_205;
t_207 = Big::S(0i64);
t_208 = __nm_beq(x_197, t_207);
t_209 = ((t_208) | (x_206));
t_210 = k_strata_kernel_model_core_tenant_rule_lan_61f41e30(x_149);
t_211 = ((t_210) | (x_190));
t_212 = ((t_211) | (x_206));
r_213 = ((t_209) & (t_212));
} else {
r_213 = 0u8;
}
r_214 = r_213;
}
return r_214;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_2(mut a0: u32) -> Big {
return k_std_char_code_b1b749bb(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_o0(mut x_8: Arc<Vec<Big>>) -> u8 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut t_21: u8;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut t_27: u8;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut t_39: u8;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: u8;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: u8;
let mut t_50: u8;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: u8;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: Big;
let mut t_60: u8;
let mut t_61: u8;
let mut t_62: u8;
let mut r_100: u8;
t_11 = Big::S(48i64);
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_14 = x_8[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
t_15 = __nm_ble(t_11, t_14);
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_18 = x_8[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
t_19 = Big::S(57i64);
t_20 = __nm_ble(t_18, t_19);
t_21 = ((t_15) & (t_20));
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_24 = x_8[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = Big::S(35i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = ((t_21) | (t_26));
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_30 = x_8[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
t_31 = Big::S(42i64);
t_32 = __nm_beq(t_30, t_31);
t_33 = ((t_27) | (t_32));
t_34 = Big::S(1i64);
t_35 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_36 = x_8[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
t_37 = Big::S(8419i64);
t_38 = __nm_beq(t_36, t_37);
t_39 = ((t_33) & (t_38));
t_40 = Big::S(127462i64);
t_41 = Big::S(0i64);
t_42 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_ble(t_42, t_41.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_43 = x_8[__nm_ix(((__nm_btos(t_41)) as u64))].clone();
t_44 = __nm_ble(t_40, t_43);
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_47 = x_8[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
t_48 = Big::S(127487i64);
t_49 = __nm_ble(t_47, t_48);
t_50 = ((t_44) & (t_49));
t_51 = Big::S(127462i64);
t_52 = Big::S(1i64);
t_53 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_54 = x_8[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
t_55 = __nm_ble(t_51, t_54);
t_56 = Big::S(1i64);
t_57 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_58 = {x_8}[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
t_59 = Big::S(127487i64);
t_60 = __nm_ble(t_58, t_59);
t_61 = ((t_55) & (t_60));
t_62 = ((t_50) & (t_61));
r_100 = ((t_39) | (t_62));
return r_100;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_o1(mut x_1: Big, mut x_8: Arc<Vec<Big>>) -> u8 {
let mut t_63: Big;
let mut t_64: u8;
let mut r_99: u8;
let mut r_100: u8;
t_63 = Big::S(3i64);
t_64 = __nm_beq(x_1, t_63);
if (t_64) != 0 {
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: u8;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: u8;
let mut t_75: u8;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: u8;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Big;
let mut t_84: Big;
let mut t_85: u8;
let mut t_86: u8;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: u8;
let mut t_92: u8;
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: Big;
let mut t_96: Big;
let mut t_97: u8;
let mut t_98: u8;
t_65 = Big::S(1i64);
t_66 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_67 = x_8[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
t_68 = Big::S(65039i64);
t_69 = __nm_beq(t_67, t_68);
t_70 = Big::S(2i64);
t_71 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_72 = x_8[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
t_73 = Big::S(8419i64);
t_74 = __nm_beq(t_72, t_73);
t_75 = ((t_69) & (t_74));
t_76 = Big::S(48i64);
t_77 = Big::S(0i64);
t_78 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (__nm_ble(t_78, t_77.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_79 = x_8[__nm_ix(((__nm_btos(t_77)) as u64))].clone();
t_80 = __nm_ble(t_76, t_79);
t_81 = Big::S(0i64);
t_82 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_83 = x_8[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_84 = Big::S(57i64);
t_85 = __nm_ble(t_83, t_84);
t_86 = ((t_80) & (t_85));
t_87 = Big::S(0i64);
t_88 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_87.clone(), Big::S(0i64))) | (__nm_ble(t_88, t_87.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_89 = x_8[__nm_ix(((__nm_btos(t_87)) as u64))].clone();
t_90 = Big::S(35i64);
t_91 = __nm_beq(t_89, t_90);
t_92 = ((t_86) | (t_91));
t_93 = Big::S(0i64);
t_94 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_94, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_95 = {x_8}[__nm_ix(((__nm_btos(t_93)) as u64))].clone();
t_96 = Big::S(42i64);
t_97 = __nm_beq(t_95, t_96);
t_98 = ((t_92) | (t_97));
r_99 = ((t_75) & (t_98));
} else {
r_99 = 0u8;
}
r_100 = r_99;
return r_100;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3550992f_o2(mut x_1: Big, mut x_8: Arc<Vec<Big>>, mut x_0: Arc<Vec<u32>>) -> u8 {
let mut t_101: Big;
let mut t_102: u8;
let mut r_127: u8;
let mut r_216: u8;
let mut r_217: u8;
t_101 = Big::S(3i64);
t_102 = __nm_ble(t_101, x_1.clone());
if (t_102) != 0 {
let mut t_103: Big;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: Big;
let mut t_107: u8;
let mut t_108: Big;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: u8;
let mut t_114: u8;
let mut t_120: Arc<dyn Fn(Big) -> u8>;
let mut t_121: Big;
let mut t_122: Big;
let mut t_123: Big;
let mut t_124: Big;
let mut t_125: Arc<Vec<Big>>;
let mut t_126: u8;
t_103 = Big::S(0i64);
t_104 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_103.clone(), Big::S(0i64))) | (__nm_ble(t_104, t_103.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_105 = x_8[__nm_ix(((__nm_btos(t_103)) as u64))].clone();
t_106 = Big::S(127988i64);
t_107 = __nm_beq(t_105, t_106);
t_108 = Big::S(1i64);
t_109 = __nm_bsub(x_1.clone(), t_108);
t_110 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_ble(t_110, t_109.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_111 = x_8[__nm_ix(((__nm_btos(t_109)) as u64))].clone();
t_112 = Big::S(917631i64);
t_113 = __nm_beq(t_111, t_112);
t_114 = ((t_107) & (t_113));
t_120 = { (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_115(_a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_121 = Big::S(1i64);
t_122 = Big::S(2i64);
t_123 = __nm_bsub(x_1, t_122);
t_124 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_121.clone(), Big::S(0i64))) | (((__nm_blt(t_123.clone(), Big::S(0i64))) | (((__nm_blt(t_124.clone(), t_121.clone())) | (__nm_blt(__nm_bsub(t_124.clone(), t_121.clone()), t_123.clone())))))))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &*{"array: out of bounds"});
} else {
}
t_125 = __nm_arr_slice("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", x_8, ((__nm_btos(t_121)) as u64), ((__nm_btos(t_123)) as u64));
t_126 = k_std_array_all_12daa9cd_u(t_120, t_125);
r_127 = ((t_114) & (t_126));
} else {
r_127 = 0u8;
}
if (r_127) != 0 {
r_216 = 1u8;
} else {
let mut t_128: Tstd_Tuple2_ae8f356c;
let mut t_129: Tstd_Tuple2_ae8f356c;
let mut t_131: u64;
let mut t_132: u64;
let mut x_141: Tstd_Tuple2_ae8f356c;
let mut x_142: Arc<Vec<Arc<Vec<u32>>>>;
let mut t_215: Arc<dyn Fn(Arc<Vec<u32>>) -> u8>;
t_128 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d();
t_129 = t_128;
t_131 = 0u64;
t_132 = (x_0.len() as u64);
'l_L_133: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme");
let mut t_130: u32;
let mut t_134: Big;
let mut t_135: Big;
let mut t_136: u8;
let mut r_140: Tstd_Tuple2_ae8f356c;
if ((((t_131) >= (t_132)) as u8)) != 0 {
break 'l_L_133;
} else {
}
t_130 = x_0[__nm_ix(t_131)].clone();
t_134 = k_std_char_code_b1b749bb(t_130);
t_135 = Big::S(8205i64);
t_136 = __nm_beq(t_134, t_135);
if (t_136) != 0 {
let mut t_137: Arc<Vec<Arc<Vec<u32>>>>;
let mut t_138: Arc<Vec<u32>>;
t_137 = { let mut __t = t_129.f_0; let __v = t_129.f_1; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
t_138 = k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983();
r_140 = Tstd_Tuple2_ae8f356c { f_0: t_137, f_1: t_138 };
} else {
let mut t_139: Arc<Vec<u32>>;
t_139 = { let mut __t = t_129.f_1; let __v = t_130; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
r_140 = Tstd_Tuple2_ae8f356c { f_0: t_129.f_0, f_1: t_139 };
}
t_129 = r_140;
t_131 = (t_131).wrapping_add(1u64);
}
x_141 = t_129;
x_142 = { let mut __t = x_141.f_0; let __v = x_141.f_1; __nm_push("strata.kernel.model_core.tenant_rule_language.is_emoji_grapheme", &mut __t, __v); __t };
t_215 = { (Arc::new(move |_a0: Arc<Vec<u32>>| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_3550992f_l_143(_a0) }) as Arc<dyn Fn(Arc<Vec<u32>>) -> u8>) };
r_216 = k_std_array_all_819d2fdd_u(t_215, x_142);
}
r_217 = r_216;
return r_217;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_types_Result_862bda5f;
let mut r_5: Tstrata_types_Result_f9bc265d;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1: Tstrata_types_Value;
let mut t_2: Tstrata_types_Value;
let mut t_3: u8;
v_1 = __f0;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957();
t_3 = k_strata_types_Value_eq_f48447d0_u(v_1, t_2);
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(t_3)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_4: Tstrata_types_EvalError;
v_4 = __f0;
r_5 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957, k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstrata_types_EvalError {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_0 = __nm_cat(a0, &*{" does not apply to a "});
t_1 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_2 = __nm_cat(t_0, &*{t_1});
return Tstrata_types_EvalError { f_0: t_2 };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(mut a0: Tstd_Option_59b01493, mut a1: Tstrata_types_Scope, mut a2: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut r_11: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_11 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_0: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_1: Tstd_Option_4876a7a4;
let mut r_10: Tstrata_types_Result_862bda5f;
v_0 = __f0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(a1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4876a7a4::C0 => {
let mut x_2: Tstrata_types_Result_fb6d630f;
let mut r_7: Tstrata_types_Result_862bda5f;
x_2 = (&*(v_0.f_1))(a2.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_3: Tstrata_types_Value;
v_3 = __f0;
r_7 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_3)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_EvalError;
t_5 = __nm_cat(__nm_t0ab7e99f85fffc71(), &*{a2});
t_6 = Tstrata_types_EvalError { f_0: t_5 };
r_7 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_7;
}
__nm_Tstd_Option_4876a7a4::C1(__f0) => {
let mut t_9: Tstrata_types_Value;
t_9 = (&*(v_0.f_0))(a2);
r_10 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_9)) };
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

fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae, k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_61f41e30(mut a0: u32) -> u8 {
return k_std_char_is_emoji_presentation_6175cdbc(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
'l_tail: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_1109 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_0)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_1: Tstrata_types_Scope;
let mut v_2: Arc<String>;
let mut t_3: Tstd_Option_59b01493;
v_1 = __f0;
v_2 = __f1;
t_3 = (&*(a1.f_0))(v_1.clone());
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_3, v_1, v_2);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_4: Tstrata_types_Scope;
let mut v_5: Arc<String>;
let mut v_6: Arc<String>;
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o0(a1, v_4, v_5, v_6);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_36: Arc<String>;
let mut t_37: Tstd_Option_c822ccc5;
let mut r_39: Tstrata_types_Result_862bda5f;
v_36 = __f0;
t_37 = (&*(a1.f_3))(v_36);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_39 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_38: Tstrata_types_Value;
v_38 = __f0;
r_39 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_39;
}
__nm_Tstrata_types_Expr::C4 => {
let mut t_40: i64;
let mut t_41: Tstrata_types_Value;
t_40 = (&*(a1.f_4))(0u8);
t_41 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_40)) };
r_1109 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_41)) };
}
__nm_Tstrata_types_Expr::C5 => {
let mut t_42: Tstd_Option_ac72a09a;
let mut r_45: Tstrata_types_Result_862bda5f;
t_42 = (&*(a1.f_5))(0u8);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_45 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_43: Arc<String>;
let mut t_44: Tstrata_types_Value;
v_43 = __f0;
t_44 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_43)) };
r_45 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_45;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_46: Tstrata_types_RoleId;
let mut t_47: u8;
let mut t_48: Tstrata_types_Value;
v_46 = __f0;
t_47 = (&*(a1.f_6))(v_46.f_0);
t_48 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_47)) };
r_1109 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_48)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_49: Tstrata_types_Expr;
v_49 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o1(v_49, a1);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_68: Arc<Vec<Tstrata_types_Expr>>;
let mut t_71: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>;
let mut t_72: Arc<Vec<Tstrata_types_Result_862bda5f>>;
let mut t_73: u64;
let mut t_74: u64;
v_68 = __f0;
t_71 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_69(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_72 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_73 = 0u64;
t_74 = (v_68.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
{ let __v = (&*(t_71.clone()))(v_68[__nm_ix(t_73)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_72, __v); }
t_73 = (t_73).wrapping_add(1u64);
}
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_72, 0u8, __nm_t5260650a9abd9bde());
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_76: Arc<Vec<Tstrata_types_Expr>>;
let mut t_79: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>;
let mut t_80: Arc<Vec<Tstrata_types_Result_862bda5f>>;
let mut t_81: u64;
let mut t_82: u64;
v_76 = __f0;
t_79 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_862bda5f { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f>) };
t_80 = Arc::new(Vec::<Tstrata_types_Result_862bda5f>::new());
t_81 = 0u64;
t_82 = (v_76.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
{ let __v = (&*(t_79.clone()))(v_76[__nm_ix(t_81)].clone()); __nm_push("strata.kernel.model_core.tenant_rule_language.eval", &mut t_80, __v); }
t_81 = (t_81).wrapping_add(1u64);
}
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_3338f249_u(t_80, 1u8, __nm_t7067a6eec88c27b9());
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_84: Tstrata_types_CmpOp;
let mut v_85: Tstrata_types_Expr;
let mut v_86: Tstrata_types_Expr;
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o2(v_84, v_85, a1, v_86);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_148: Tstrata_types_Expr;
let mut v_149: Tstrata_types_Expr;
v_148 = __f0;
v_149 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o3(v_148, a1, v_149);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_193: Tstrata_types_Expr;
let mut t_194: Tstrata_types_Result_862bda5f;
let mut r_205: Tstrata_types_Result_862bda5f;
v_193 = __f0;
t_194 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_193, a1);
{ let __nm_s = t_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_195: Tstrata_types_Value;
let mut r_202: u8;
let mut t_203: Tstrata_types_Value;
v_195 = __f0;
{ let __nm_s = v_195;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_202 = 1u8;
}
_ => {
r_202 = 0u8;
}
}
}
t_203 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(r_202)) };
r_205 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_203)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_204: Tstrata_types_EvalError;
v_204 = __f0;
r_205 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_204)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_205;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_206: Tstrata_types_Expr;
v_206 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o4(v_206, a1);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_229: Tstrata_types_Expr;
v_229 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o5(v_229, a1);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_248: Tstrata_types_Expr;
let mut v_249: Tstrata_types_Expr;
v_248 = __f0;
v_249 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o6(v_248, a1, v_249);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_306: Tstrata_types_Expr;
let mut v_307: Tstrata_types_Expr;
v_306 = __f0;
v_307 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o7(v_306, a1, v_307);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_358: Tstrata_types_Expr;
v_358 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o8(v_358, a1);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_377: Tstrata_types_Expr;
v_377 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o9(v_377, a1);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_396: Tstrata_types_Expr;
v_396 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o10(v_396, a1);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_415: Tstrata_types_Expr;
let mut v_416: Tstrata_types_Expr;
let mut v_417: Tstrata_types_Expr;
let mut v_418: Tstrata_types_Expr;
v_415 = __f0;
v_416 = __f1;
v_417 = __f2;
v_418 = __f3;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o11(v_415, a1, v_416, v_417, v_418);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_485: Tstrata_types_Expr;
let mut v_486: Tstrata_types_Expr;
let mut v_487: Tstrata_types_Expr;
let mut t_488: Tstrata_types_Result_862bda5f;
let mut r_504: Tstrata_types_Result_862bda5f;
v_485 = __f0;
v_486 = __f1;
v_487 = __f2;
t_488 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_485, a1.clone());
{ let __nm_s = t_488;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_489: Tstrata_types_Value;
let mut r_502: Tstrata_types_Result_862bda5f;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstrata_kernel_model_core_tenant_rule_language_Env;
v_489 = __f0;
{ let __nm_s = v_489.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
tcp_a0 = v_487;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_490: u8;
let mut r_491: Tstrata_types_Result_862bda5f;
v_490 = __f0.clone();
if (v_490) != 0 {
tcp_a0 = v_486;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
} else {
tcp_a0 = v_487;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_502 = r_491;
}
_ => {
let mut t_493: Tstrata_types_EvalError;
t_493 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t4ead36615eb69424(), v_489);
r_502 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_493)) };
}
}
}
r_504 = r_502;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_503: Tstrata_types_EvalError;
v_503 = __f0;
r_504 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_503)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_504;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_505: Tstrata_types_ArithOp;
let mut v_506: Tstrata_types_Expr;
let mut v_507: Tstrata_types_Expr;
v_505 = __f0;
v_506 = __f1;
v_507 = __f2;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o12(v_505, v_506, a1, v_507);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_822: Tstrata_types_Expr;
let mut v_823: Tstrata_types_Expr;
v_822 = __f0;
v_823 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o16(v_822, a1, v_823);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_901: Tstrata_types_DurationUnit;
let mut v_902: Tstrata_types_Expr;
v_901 = __f0;
v_902 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o17(v_901, v_902, a1);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_1027: Tstrata_types_Expr;
let mut v_1028: Tstrata_types_Expr;
v_1027 = __f0;
v_1028 = __f1;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o21(v_1027, a1, v_1028);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_1084: Tstrata_types_Expr;
v_1084 = __f0;
r_1109 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o22(v_1084, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1109;
}
}

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee, k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd, k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_EvalError;
t_0 = Tstrata_types_EvalError { f_0: __nm_t835ee9e2a8ddc9b9() };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f, k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_107(mut a0: Tstd_Ordering) -> u8 {
let mut r_108: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_108 = 1u8;
}
_ => {
r_108 = 0u8;
}
}
}
return r_108;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_118(mut a0: Tstd_Ordering) -> u8 {
let mut r_119: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_119 = 0u8;
}
_ => {
r_119 = 1u8;
}
}
}
return r_119;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_129(mut a0: Tstd_Ordering) -> u8 {
let mut r_130: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_130 = 1u8;
}
_ => {
r_130 = 0u8;
}
}
}
return r_130;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_140(mut a0: Tstd_Ordering) -> u8 {
let mut r_141: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_141 = 0u8;
}
_ => {
r_141 = 1u8;
}
}
}
return r_141;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_69(mut cp_70: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_70);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_77(mut cp_78: Tstrata_kernel_model_core_tenant_rule_language_Env, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, cp_78);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o0(mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_4: Tstrata_types_Scope, mut v_5: Arc<String>, mut v_6: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut t_7: Tstd_Option_59b01493;
let mut r_35: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_7 = (&*(a1.f_0))(v_4.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_35 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_8: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_9: Tstrata_types_Result_fb6d630f;
let mut r_34: Tstrata_types_Result_862bda5f;
v_8 = __f0;
t_9 = (&*(v_8.f_1))(v_5.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_10: Tstrata_types_Value;
let mut r_31: Tstrata_types_Result_862bda5f;
v_10 = __f0;
{ let __nm_s = v_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_31 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_19: Tstrata_types_RecordId;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>;
let mut t_21: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>;
let mut t_22: Tstrata_types_Result_7ece02a5;
let mut r_28: Tstrata_types_Result_862bda5f;
v_19 = __f0.clone();
t_20 = (&*(a1.f_1))(v_4.clone());
t_21 = (&*(t_20))(v_5);
t_22 = (&*(t_21))(v_19);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ece02a5::C0(__f0) => {
let mut v_23: Tstd_Option_59b01493;
let mut r_26: Tstrata_types_Result_862bda5f;
v_23 = __f0;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59b01493::C0 => {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstd_Option_59b01493::C1(__f0) => {
let mut v_24: Tstrata_kernel_model_core_tenant_rule_language_Record;
let mut t_25: Tstd_Option_59b01493;
v_24 = __f0;
t_25 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(v_24)) };
r_26 = k_strata_kernel_model_core_tenant_rule_lan_5d347665_u(t_25, v_4, v_6);
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_7ece02a5::C1(__f0) => {
let mut v_27: Tstrata_types_EvalError;
v_27 = __f0;
r_28 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_28;
}
_ => {
let mut t_12: Tstrata_types_EvalError;
t_12 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t5cb79b34cf139381(), v_10);
r_31 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_12)) };
}
}
}
r_34 = r_31;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Tstrata_types_EvalError;
v_32 = __f0;
t_33 = Tstrata_types_EvalError { f_0: v_32 };
r_34 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_33)) };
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
r_1109 = r_35;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o1(mut v_49: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_50: Tstrata_types_Result_862bda5f;
let mut r_67: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_50 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_49, a1);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_51: Tstrata_types_Value;
let mut r_65: Tstrata_types_Result_862bda5f;
v_51 = __f0;
{ let __nm_s = v_51.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_65 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_52: u8;
let mut t_53: u8;
let mut t_54: Tstrata_types_Value;
v_52 = __f0.clone();
t_53 = ((v_52) ^ (1u8));
t_54 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_53)) };
r_65 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_54)) };
}
_ => {
let mut t_56: Tstrata_types_EvalError;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_te3ca256e584378cb(), v_51);
r_65 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_56)) };
}
}
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_66: Tstrata_types_EvalError;
v_66 = __f0;
r_67 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_67;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o10(mut v_396: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_397: Tstrata_types_Result_862bda5f;
let mut r_414: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_397 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_396, a1);
{ let __nm_s = t_397;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_398: Tstrata_types_Value;
let mut r_412: Tstrata_types_Result_862bda5f;
v_398 = __f0;
{ let __nm_s = v_398.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_412 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_403: Arc<String>;
let mut t_404: u8;
let mut t_405: Tstrata_types_Value;
v_403 = __f0.clone();
t_404 = k_strata_kernel_model_core_tenant_rule_lan_26aca3c2(v_403);
t_405 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_404)) };
r_412 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_405)) };
}
_ => {
let mut t_400: Tstrata_types_EvalError;
t_400 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t79aef6c576b4c77a(), v_398);
r_412 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_400)) };
}
}
}
r_414 = r_412;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_413: Tstrata_types_EvalError;
v_413 = __f0;
r_414 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_413)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_414;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o11(mut v_415: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_416: Tstrata_types_Expr, mut v_417: Tstrata_types_Expr, mut v_418: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_419: Tstrata_types_Result_862bda5f;
let mut r_484: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_419 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_415, a1.clone());
{ let __nm_s = t_419;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_420: Tstrata_types_Value;
let mut t_421: Tstrata_types_Result_862bda5f;
let mut r_482: Tstrata_types_Result_862bda5f;
v_420 = __f0;
t_421 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_416, a1.clone());
{ let __nm_s = t_421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_422: Tstrata_types_Value;
let mut t_423: Tstrata_types_Result_bf59562b;
let mut r_480: Tstrata_types_Result_862bda5f;
v_422 = __f0;
t_423 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_417);
{ let __nm_s = t_423;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_424: Arc<String>;
let mut t_425: Tstrata_types_Result_bf59562b;
let mut r_477: Tstrata_types_Result_862bda5f;
v_424 = __f0;
t_425 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f(v_418);
{ let __nm_s = t_425;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_426: Arc<String>;
let mut r_433: u8;
let mut r_440: u8;
let mut t_441: u8;
let mut r_474: Tstrata_types_Result_862bda5f;
v_426 = __f0;
{ let __nm_s = v_420.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_433 = 1u8;
}
_ => {
r_433 = 0u8;
}
}
}
{ let __nm_s = v_422.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_440 = 1u8;
}
_ => {
r_440 = 0u8;
}
}
}
t_441 = ((r_433) | (r_440));
if (t_441) != 0 {
r_474 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_473: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_420.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_473 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_450: Tstrata_types_RecordId;
let mut r_470: Tstrata_types_Result_862bda5f;
v_450 = __f0.clone();
{ let __nm_s = v_422;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_470 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_459: Tstrata_types_RecordId;
let mut t_460: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>;
let mut t_461: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>;
let mut t_462: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>;
let mut t_463: Tstrata_types_Result_f9bc265d;
let mut r_467: Tstrata_types_Result_862bda5f;
v_459 = __f0;
t_460 = (&*(a1.f_2))(v_424);
t_461 = (&*(t_460))(v_426);
t_462 = (&*(t_461))(v_450);
t_463 = (&*(t_462))(v_459);
{ let __nm_s = t_463;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_464: u8;
let mut t_465: Tstrata_types_Value;
v_464 = __f0;
t_465 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(v_464)) };
r_467 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_465)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_466: Tstrata_types_EvalError;
v_466 = __f0;
r_467 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_466)) };
}
_ => {
__nm_trap();
}
}
}
r_470 = r_467;
}
_ => {
let mut t_452: Tstrata_types_EvalError;
t_452 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t7b97bd8aec032247(), v_420);
r_470 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_452)) };
}
}
}
r_473 = r_470;
}
_ => {
let mut t_443: Tstrata_types_EvalError;
t_443 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t7b97bd8aec032247(), v_420);
r_473 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_443)) };
}
}
}
r_474 = r_473;
}
r_477 = r_474;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_475: Arc<String>;
let mut t_476: Tstrata_types_EvalError;
v_475 = __f0;
t_476 = Tstrata_types_EvalError { f_0: v_475 };
r_477 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_476)) };
}
_ => {
__nm_trap();
}
}
}
r_480 = r_477;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_478: Arc<String>;
let mut t_479: Tstrata_types_EvalError;
v_478 = __f0;
t_479 = Tstrata_types_EvalError { f_0: v_478 };
r_480 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_479)) };
}
_ => {
__nm_trap();
}
}
}
r_482 = r_480;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_481: Tstrata_types_EvalError;
v_481 = __f0;
r_482 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_481)) };
}
_ => {
__nm_trap();
}
}
}
r_484 = r_482;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_483: Tstrata_types_EvalError;
v_483 = __f0;
r_484 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_483)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_484;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o12(mut v_505: Tstrata_types_ArithOp, mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut r_821: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_505;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_821 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o13(v_506, a1, v_507);
}
__nm_Tstrata_types_ArithOp::C1 => {
r_821 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o14(v_506, a1, v_507);
}
__nm_Tstrata_types_ArithOp::C2 => {
r_821 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o15(v_506, a1, v_507);
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_821;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o13(mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_508: Tstrata_types_Result_862bda5f;
let mut r_625: Tstrata_types_Result_862bda5f;
let mut r_821: Tstrata_types_Result_862bda5f;
t_508 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_506, a1.clone());
{ let __nm_s = t_508;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_509: Tstrata_types_Value;
let mut t_510: Tstrata_types_Result_862bda5f;
let mut r_623: Tstrata_types_Result_862bda5f;
v_509 = __f0;
t_510 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_507, a1);
{ let __nm_s = t_510;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_511: Tstrata_types_Value;
let mut r_518: u8;
let mut r_525: u8;
let mut t_526: u8;
let mut r_621: Tstrata_types_Result_862bda5f;
v_511 = __f0;
{ let __nm_s = v_509.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_518 = 1u8;
}
_ => {
r_518 = 0u8;
}
}
}
{ let __nm_s = v_511.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_525 = 1u8;
}
_ => {
r_525 = 0u8;
}
}
}
t_526 = ((r_518) | (r_525));
if (t_526) != 0 {
r_621 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_620: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_509.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_620 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_529: i64;
let mut r_570: Tstrata_types_Result_862bda5f;
v_529 = __f0.clone();
{ let __nm_s = v_511.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_570 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_532: i64;
let mut t_533: Tstrata_types_Result_bbb79185;
let mut r_561: Tstrata_types_Result_862bda5f;
v_532 = __f0.clone();
t_533 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_529);
{ let __nm_s = t_533;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_534: i64;
let mut t_535: Tstrata_types_Result_bbb79185;
let mut r_559: Tstrata_types_Result_862bda5f;
v_534 = __f0;
t_535 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_532);
{ let __nm_s = t_535;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_536: i64;
let mut t_537: Big;
let mut t_538: Big;
let mut t_539: Big;
let mut t_540: Big;
let mut t_541: u8;
let mut t_542: Big;
let mut t_543: Big;
let mut t_544: Big;
let mut t_545: Big;
let mut t_546: u8;
let mut t_547: u8;
let mut r_552: Tstd_Option_960e8fd3;
let mut t_553: Tstrata_types_Result_bbb79185;
let mut r_557: Tstrata_types_Result_862bda5f;
v_536 = __f0;
t_537 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_538 = __nm_bofs(((v_534) as i128));
t_539 = __nm_bofs(((v_536) as i128));
t_540 = __nm_badd(t_538, t_539);
t_541 = __nm_ble(t_537, t_540);
t_542 = __nm_bofs(((v_534) as i128));
t_543 = __nm_bofs(((v_536) as i128));
t_544 = __nm_badd(t_542, t_543);
t_545 = Big::S(9223372036854775807i64);
t_546 = __nm_ble(t_544, t_545);
t_547 = ((t_541) & (t_546));
if (t_547) != 0 {
let mut t_548: Big;
let mut t_549: Big;
let mut t_550: Big;
let mut t_551: i64;
t_548 = __nm_bofs(((v_534) as i128));
t_549 = __nm_bofs(((v_536) as i128));
t_550 = __nm_badd(t_548, t_549);
if (((__nm_blt(t_550.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_550.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_551 = ((__nm_btos(t_550)) as i64);
r_552 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_551)) };
} else {
r_552 = __nm_c1b702981a87e507f();
}
t_553 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_552);
{ let __nm_s = t_553;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_554: i64;
let mut t_555: Tstrata_types_Value;
v_554 = __f0;
t_555 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_554)) };
r_557 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_555)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_556: Tstrata_types_EvalError;
v_556 = __f0;
r_557 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_556)) };
}
_ => {
__nm_trap();
}
}
}
r_559 = r_557;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_558: Tstrata_types_EvalError;
v_558 = __f0;
r_559 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_558)) };
}
_ => {
__nm_trap();
}
}
}
r_561 = r_559;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_560: Tstrata_types_EvalError;
v_560 = __f0;
r_561 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_560)) };
}
_ => {
__nm_trap();
}
}
}
r_570 = r_561;
}
_ => {
let mut t_531: Tstrata_types_EvalError;
t_531 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tbeebe9748c706a7f(), v_511);
r_570 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_531)) };
}
}
}
r_620 = r_570;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_573: i64;
let mut r_615: Tstrata_types_Result_862bda5f;
v_573 = __f0.clone();
{ let __nm_s = v_511.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_577: i64;
let mut t_578: Tstrata_types_Result_bbb79185;
let mut r_606: Tstrata_types_Result_862bda5f;
v_577 = __f0.clone();
t_578 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_573);
{ let __nm_s = t_578;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_579: i64;
let mut t_580: Tstrata_types_Result_bbb79185;
let mut r_604: Tstrata_types_Result_862bda5f;
v_579 = __f0;
t_580 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_577);
{ let __nm_s = t_580;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_581: i64;
let mut t_582: Big;
let mut t_583: Big;
let mut t_584: Big;
let mut t_585: Big;
let mut t_586: u8;
let mut t_587: Big;
let mut t_588: Big;
let mut t_589: Big;
let mut t_590: Big;
let mut t_591: u8;
let mut t_592: u8;
let mut r_597: Tstd_Option_960e8fd3;
let mut t_598: Tstrata_types_Result_bbb79185;
let mut r_602: Tstrata_types_Result_862bda5f;
v_581 = __f0;
t_582 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_583 = __nm_bofs(((v_579) as i128));
t_584 = __nm_bofs(((v_581) as i128));
t_585 = __nm_badd(t_583, t_584);
t_586 = __nm_ble(t_582, t_585);
t_587 = __nm_bofs(((v_579) as i128));
t_588 = __nm_bofs(((v_581) as i128));
t_589 = __nm_badd(t_587, t_588);
t_590 = Big::S(9223372036854775807i64);
t_591 = __nm_ble(t_589, t_590);
t_592 = ((t_586) & (t_591));
if (t_592) != 0 {
let mut t_593: Big;
let mut t_594: Big;
let mut t_595: Big;
let mut t_596: i64;
t_593 = __nm_bofs(((v_579) as i128));
t_594 = __nm_bofs(((v_581) as i128));
t_595 = __nm_badd(t_593, t_594);
if (((__nm_blt(t_595.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_595.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_596 = ((__nm_btos(t_595)) as i64);
r_597 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_596)) };
} else {
r_597 = __nm_c1b702981a87e507f();
}
t_598 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_597);
{ let __nm_s = t_598;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_599: i64;
let mut t_600: Tstrata_types_Value;
v_599 = __f0;
t_600 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_599)) };
r_602 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_600)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_601: Tstrata_types_EvalError;
v_601 = __f0;
r_602 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_601)) };
}
_ => {
__nm_trap();
}
}
}
r_604 = r_602;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_603: Tstrata_types_EvalError;
v_603 = __f0;
r_604 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_603)) };
}
_ => {
__nm_trap();
}
}
}
r_606 = r_604;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_605: Tstrata_types_EvalError;
v_605 = __f0;
r_606 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_605)) };
}
_ => {
__nm_trap();
}
}
}
r_615 = r_606;
}
_ => {
let mut t_574: Tstrata_types_EvalError;
t_574 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tbeebe9748c706a7f(), v_511);
r_615 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_574)) };
}
}
}
r_620 = r_615;
}
_ => {
let mut t_528: Tstrata_types_EvalError;
t_528 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tbeebe9748c706a7f(), v_509);
r_620 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_528)) };
}
}
}
r_621 = r_620;
}
r_623 = r_621;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_622: Tstrata_types_EvalError;
v_622 = __f0;
r_623 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_622)) };
}
_ => {
__nm_trap();
}
}
}
r_625 = r_623;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_624: Tstrata_types_EvalError;
v_624 = __f0;
r_625 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_624)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_625;
return r_821;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o14(mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_626: Tstrata_types_Result_862bda5f;
let mut r_743: Tstrata_types_Result_862bda5f;
let mut r_821: Tstrata_types_Result_862bda5f;
t_626 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_506, a1.clone());
{ let __nm_s = t_626;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_627: Tstrata_types_Value;
let mut t_628: Tstrata_types_Result_862bda5f;
let mut r_741: Tstrata_types_Result_862bda5f;
v_627 = __f0;
t_628 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_507, a1);
{ let __nm_s = t_628;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_629: Tstrata_types_Value;
let mut r_636: u8;
let mut r_643: u8;
let mut t_644: u8;
let mut r_739: Tstrata_types_Result_862bda5f;
v_629 = __f0;
{ let __nm_s = v_627.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_636 = 1u8;
}
_ => {
r_636 = 0u8;
}
}
}
{ let __nm_s = v_629.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_643 = 1u8;
}
_ => {
r_643 = 0u8;
}
}
}
t_644 = ((r_636) | (r_643));
if (t_644) != 0 {
r_739 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_738: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_627.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_738 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_647: i64;
let mut r_688: Tstrata_types_Result_862bda5f;
v_647 = __f0.clone();
{ let __nm_s = v_629.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_688 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_650: i64;
let mut t_651: Tstrata_types_Result_bbb79185;
let mut r_679: Tstrata_types_Result_862bda5f;
v_650 = __f0.clone();
t_651 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_647);
{ let __nm_s = t_651;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_652: i64;
let mut t_653: Tstrata_types_Result_bbb79185;
let mut r_677: Tstrata_types_Result_862bda5f;
v_652 = __f0;
t_653 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_650);
{ let __nm_s = t_653;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_654: i64;
let mut t_655: Big;
let mut t_656: Big;
let mut t_657: Big;
let mut t_658: Big;
let mut t_659: u8;
let mut t_660: Big;
let mut t_661: Big;
let mut t_662: Big;
let mut t_663: Big;
let mut t_664: u8;
let mut t_665: u8;
let mut r_670: Tstd_Option_960e8fd3;
let mut t_671: Tstrata_types_Result_bbb79185;
let mut r_675: Tstrata_types_Result_862bda5f;
v_654 = __f0;
t_655 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_656 = __nm_bofs(((v_652) as i128));
t_657 = __nm_bofs(((v_654) as i128));
t_658 = __nm_bsub(t_656, t_657);
t_659 = __nm_ble(t_655, t_658);
t_660 = __nm_bofs(((v_652) as i128));
t_661 = __nm_bofs(((v_654) as i128));
t_662 = __nm_bsub(t_660, t_661);
t_663 = Big::S(9223372036854775807i64);
t_664 = __nm_ble(t_662, t_663);
t_665 = ((t_659) & (t_664));
if (t_665) != 0 {
let mut t_666: Big;
let mut t_667: Big;
let mut t_668: Big;
let mut t_669: i64;
t_666 = __nm_bofs(((v_652) as i128));
t_667 = __nm_bofs(((v_654) as i128));
t_668 = __nm_bsub(t_666, t_667);
if (((__nm_blt(t_668.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_668.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_669 = ((__nm_btos(t_668)) as i64);
r_670 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_669)) };
} else {
r_670 = __nm_c1b702981a87e507f();
}
t_671 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_670);
{ let __nm_s = t_671;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_672: i64;
let mut t_673: Tstrata_types_Value;
v_672 = __f0;
t_673 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_672)) };
r_675 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_673)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_674: Tstrata_types_EvalError;
v_674 = __f0;
r_675 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_674)) };
}
_ => {
__nm_trap();
}
}
}
r_677 = r_675;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_676: Tstrata_types_EvalError;
v_676 = __f0;
r_677 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_676)) };
}
_ => {
__nm_trap();
}
}
}
r_679 = r_677;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_678: Tstrata_types_EvalError;
v_678 = __f0;
r_679 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_678)) };
}
_ => {
__nm_trap();
}
}
}
r_688 = r_679;
}
_ => {
let mut t_649: Tstrata_types_EvalError;
t_649 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t3b8cd80840d11ba8(), v_629);
r_688 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_649)) };
}
}
}
r_738 = r_688;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_691: i64;
let mut r_733: Tstrata_types_Result_862bda5f;
v_691 = __f0.clone();
{ let __nm_s = v_629.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_695: i64;
let mut t_696: Tstrata_types_Result_bbb79185;
let mut r_724: Tstrata_types_Result_862bda5f;
v_695 = __f0.clone();
t_696 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_691);
{ let __nm_s = t_696;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_697: i64;
let mut t_698: Tstrata_types_Result_bbb79185;
let mut r_722: Tstrata_types_Result_862bda5f;
v_697 = __f0;
t_698 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_695);
{ let __nm_s = t_698;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_699: i64;
let mut t_700: Big;
let mut t_701: Big;
let mut t_702: Big;
let mut t_703: Big;
let mut t_704: u8;
let mut t_705: Big;
let mut t_706: Big;
let mut t_707: Big;
let mut t_708: Big;
let mut t_709: u8;
let mut t_710: u8;
let mut r_715: Tstd_Option_960e8fd3;
let mut t_716: Tstrata_types_Result_bbb79185;
let mut r_720: Tstrata_types_Result_862bda5f;
v_699 = __f0;
t_700 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_701 = __nm_bofs(((v_697) as i128));
t_702 = __nm_bofs(((v_699) as i128));
t_703 = __nm_bsub(t_701, t_702);
t_704 = __nm_ble(t_700, t_703);
t_705 = __nm_bofs(((v_697) as i128));
t_706 = __nm_bofs(((v_699) as i128));
t_707 = __nm_bsub(t_705, t_706);
t_708 = Big::S(9223372036854775807i64);
t_709 = __nm_ble(t_707, t_708);
t_710 = ((t_704) & (t_709));
if (t_710) != 0 {
let mut t_711: Big;
let mut t_712: Big;
let mut t_713: Big;
let mut t_714: i64;
t_711 = __nm_bofs(((v_697) as i128));
t_712 = __nm_bofs(((v_699) as i128));
t_713 = __nm_bsub(t_711, t_712);
if (((__nm_blt(t_713.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_713.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_714 = ((__nm_btos(t_713)) as i64);
r_715 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_714)) };
} else {
r_715 = __nm_c1b702981a87e507f();
}
t_716 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_715);
{ let __nm_s = t_716;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_717: i64;
let mut t_718: Tstrata_types_Value;
v_717 = __f0;
t_718 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_717)) };
r_720 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_718)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_719: Tstrata_types_EvalError;
v_719 = __f0;
r_720 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_719)) };
}
_ => {
__nm_trap();
}
}
}
r_722 = r_720;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_721: Tstrata_types_EvalError;
v_721 = __f0;
r_722 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_721)) };
}
_ => {
__nm_trap();
}
}
}
r_724 = r_722;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_723: Tstrata_types_EvalError;
v_723 = __f0;
r_724 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_723)) };
}
_ => {
__nm_trap();
}
}
}
r_733 = r_724;
}
_ => {
let mut t_692: Tstrata_types_EvalError;
t_692 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t3b8cd80840d11ba8(), v_629);
r_733 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_692)) };
}
}
}
r_738 = r_733;
}
_ => {
let mut t_646: Tstrata_types_EvalError;
t_646 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t3b8cd80840d11ba8(), v_627);
r_738 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_646)) };
}
}
}
r_739 = r_738;
}
r_741 = r_739;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_740: Tstrata_types_EvalError;
v_740 = __f0;
r_741 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_740)) };
}
_ => {
__nm_trap();
}
}
}
r_743 = r_741;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_742: Tstrata_types_EvalError;
v_742 = __f0;
r_743 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_742)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_743;
return r_821;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o15(mut v_506: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_507: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_744: Tstrata_types_Result_862bda5f;
let mut r_820: Tstrata_types_Result_862bda5f;
let mut r_821: Tstrata_types_Result_862bda5f;
t_744 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_506, a1.clone());
{ let __nm_s = t_744;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_745: Tstrata_types_Value;
let mut t_746: Tstrata_types_Result_862bda5f;
let mut r_818: Tstrata_types_Result_862bda5f;
v_745 = __f0;
t_746 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_507, a1);
{ let __nm_s = t_746;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_747: Tstrata_types_Value;
let mut r_754: u8;
let mut r_761: u8;
let mut t_762: u8;
let mut r_816: Tstrata_types_Result_862bda5f;
v_747 = __f0;
{ let __nm_s = v_745.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_754 = 1u8;
}
_ => {
r_754 = 0u8;
}
}
}
{ let __nm_s = v_747.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_761 = 1u8;
}
_ => {
r_761 = 0u8;
}
}
}
t_762 = ((r_754) | (r_761));
if (t_762) != 0 {
r_816 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_815: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_745.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_815 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_765: i64;
let mut r_806: Tstrata_types_Result_862bda5f;
v_765 = __f0.clone();
{ let __nm_s = v_747.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_806 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_768: i64;
let mut t_769: Tstrata_types_Result_bbb79185;
let mut r_797: Tstrata_types_Result_862bda5f;
v_768 = __f0.clone();
t_769 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_765);
{ let __nm_s = t_769;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_770: i64;
let mut t_771: Tstrata_types_Result_bbb79185;
let mut r_795: Tstrata_types_Result_862bda5f;
v_770 = __f0;
t_771 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_768);
{ let __nm_s = t_771;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_772: i64;
let mut t_773: Big;
let mut t_774: Big;
let mut t_775: Big;
let mut t_776: Big;
let mut t_777: u8;
let mut t_778: Big;
let mut t_779: Big;
let mut t_780: Big;
let mut t_781: Big;
let mut t_782: u8;
let mut t_783: u8;
let mut r_788: Tstd_Option_960e8fd3;
let mut t_789: Tstrata_types_Result_bbb79185;
let mut r_793: Tstrata_types_Result_862bda5f;
v_772 = __f0;
t_773 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_774 = __nm_bofs(((v_770) as i128));
t_775 = __nm_bofs(((v_772) as i128));
t_776 = __nm_bmul(t_774, t_775);
t_777 = __nm_ble(t_773, t_776);
t_778 = __nm_bofs(((v_770) as i128));
t_779 = __nm_bofs(((v_772) as i128));
t_780 = __nm_bmul(t_778, t_779);
t_781 = Big::S(9223372036854775807i64);
t_782 = __nm_ble(t_780, t_781);
t_783 = ((t_777) & (t_782));
if (t_783) != 0 {
let mut t_784: Big;
let mut t_785: Big;
let mut t_786: Big;
let mut t_787: i64;
t_784 = __nm_bofs(((v_770) as i128));
t_785 = __nm_bofs(((v_772) as i128));
t_786 = __nm_bmul(t_784, t_785);
if (((__nm_blt(t_786.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_786.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_787 = ((__nm_btos(t_786)) as i64);
r_788 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_787)) };
} else {
r_788 = __nm_c1b702981a87e507f();
}
t_789 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_788);
{ let __nm_s = t_789;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_790: i64;
let mut t_791: Tstrata_types_Value;
v_790 = __f0;
t_791 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_790)) };
r_793 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_791)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_792: Tstrata_types_EvalError;
v_792 = __f0;
r_793 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_792)) };
}
_ => {
__nm_trap();
}
}
}
r_795 = r_793;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_794: Tstrata_types_EvalError;
v_794 = __f0;
r_795 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_794)) };
}
_ => {
__nm_trap();
}
}
}
r_797 = r_795;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_796: Tstrata_types_EvalError;
v_796 = __f0;
r_797 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_796)) };
}
_ => {
__nm_trap();
}
}
}
r_806 = r_797;
}
_ => {
let mut t_767: Tstrata_types_EvalError;
t_767 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tb9da67b8d20cad93(), v_747);
r_806 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_767)) };
}
}
}
r_815 = r_806;
}
_ => {
let mut t_764: Tstrata_types_EvalError;
t_764 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tb9da67b8d20cad93(), v_745);
r_815 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_764)) };
}
}
}
r_816 = r_815;
}
r_818 = r_816;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_817: Tstrata_types_EvalError;
v_817 = __f0;
r_818 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_817)) };
}
_ => {
__nm_trap();
}
}
}
r_820 = r_818;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_819: Tstrata_types_EvalError;
v_819 = __f0;
r_820 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_819)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_820;
return r_821;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o16(mut v_822: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_823: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_824: Tstrata_types_Result_862bda5f;
let mut r_900: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_824 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_822, a1.clone());
{ let __nm_s = t_824;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_825: Tstrata_types_Value;
let mut t_826: Tstrata_types_Result_862bda5f;
let mut r_898: Tstrata_types_Result_862bda5f;
v_825 = __f0;
t_826 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_823, a1);
{ let __nm_s = t_826;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_827: Tstrata_types_Value;
let mut r_834: u8;
let mut r_841: u8;
let mut t_842: u8;
let mut r_896: Tstrata_types_Result_862bda5f;
v_827 = __f0;
{ let __nm_s = v_825.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_834 = 1u8;
}
_ => {
r_834 = 0u8;
}
}
}
{ let __nm_s = v_827.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_841 = 1u8;
}
_ => {
r_841 = 0u8;
}
}
}
t_842 = ((r_834) | (r_841));
if (t_842) != 0 {
r_896 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_895: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_825.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_895 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_849: i64;
let mut r_890: Tstrata_types_Result_862bda5f;
v_849 = __f0.clone();
{ let __nm_s = v_827.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_890 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_856: i64;
let mut t_857: Tstrata_types_Result_bbb79185;
let mut r_885: Tstrata_types_Result_862bda5f;
v_856 = __f0.clone();
t_857 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_856);
{ let __nm_s = t_857;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_858: i64;
let mut t_859: Tstrata_types_Result_bbb79185;
let mut r_883: Tstrata_types_Result_862bda5f;
v_858 = __f0;
t_859 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_849);
{ let __nm_s = t_859;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_860: i64;
let mut t_861: Big;
let mut t_862: Big;
let mut t_863: Big;
let mut t_864: Big;
let mut t_865: u8;
let mut t_866: Big;
let mut t_867: Big;
let mut t_868: Big;
let mut t_869: Big;
let mut t_870: u8;
let mut t_871: u8;
let mut r_876: Tstd_Option_960e8fd3;
let mut t_877: Tstrata_types_Result_bbb79185;
let mut r_881: Tstrata_types_Result_862bda5f;
v_860 = __f0;
t_861 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_862 = __nm_bofs(((v_858) as i128));
t_863 = __nm_bofs(((v_860) as i128));
t_864 = __nm_bsub(t_862, t_863);
t_865 = __nm_ble(t_861, t_864);
t_866 = __nm_bofs(((v_858) as i128));
t_867 = __nm_bofs(((v_860) as i128));
t_868 = __nm_bsub(t_866, t_867);
t_869 = Big::S(9223372036854775807i64);
t_870 = __nm_ble(t_868, t_869);
t_871 = ((t_865) & (t_870));
if (t_871) != 0 {
let mut t_872: Big;
let mut t_873: Big;
let mut t_874: Big;
let mut t_875: i64;
t_872 = __nm_bofs(((v_858) as i128));
t_873 = __nm_bofs(((v_860) as i128));
t_874 = __nm_bsub(t_872, t_873);
if (((__nm_blt(t_874.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_874.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_875 = ((__nm_btos(t_874)) as i64);
r_876 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_875)) };
} else {
r_876 = __nm_c1b702981a87e507f();
}
t_877 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_876);
{ let __nm_s = t_877;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_878: i64;
let mut t_879: Tstrata_types_Value;
v_878 = __f0;
t_879 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_878)) };
r_881 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_879)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_880: Tstrata_types_EvalError;
v_880 = __f0;
r_881 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_880)) };
}
_ => {
__nm_trap();
}
}
}
r_883 = r_881;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_882: Tstrata_types_EvalError;
v_882 = __f0;
r_883 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_882)) };
}
_ => {
__nm_trap();
}
}
}
r_885 = r_883;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_884: Tstrata_types_EvalError;
v_884 = __f0;
r_885 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_884)) };
}
_ => {
__nm_trap();
}
}
}
r_890 = r_885;
}
_ => {
let mut t_851: Tstrata_types_EvalError;
t_851 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t0975288d0e7b577e(), v_827);
r_890 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_851)) };
}
}
}
r_895 = r_890;
}
_ => {
let mut t_844: Tstrata_types_EvalError;
t_844 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t0975288d0e7b577e(), v_825);
r_895 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_844)) };
}
}
}
r_896 = r_895;
}
r_898 = r_896;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_897: Tstrata_types_EvalError;
v_897 = __f0;
r_898 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_897)) };
}
_ => {
__nm_trap();
}
}
}
r_900 = r_898;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_899: Tstrata_types_EvalError;
v_899 = __f0;
r_900 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_899)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_900;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o17(mut v_901: Tstrata_types_DurationUnit, mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut r_1026: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_901;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_1026 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o18(v_902, a1);
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_1026 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o19(v_902, a1);
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_1026 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o20(v_902, a1);
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_1026;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o18(mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_903: Tstrata_types_Result_862bda5f;
let mut r_943: Tstrata_types_Result_862bda5f;
let mut r_1026: Tstrata_types_Result_862bda5f;
t_903 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_902, a1);
{ let __nm_s = t_903;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_904: Tstrata_types_Value;
let mut r_941: Tstrata_types_Result_862bda5f;
v_904 = __f0;
{ let __nm_s = v_904.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_941 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_907: i64;
let mut t_908: Tstrata_types_Result_bbb79185;
let mut r_932: Tstrata_types_Result_862bda5f;
v_907 = __f0.clone();
t_908 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_907);
{ let __nm_s = t_908;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_909: i64;
let mut t_910: Big;
let mut t_911: Big;
let mut t_912: Big;
let mut t_913: Big;
let mut t_914: u8;
let mut t_915: Big;
let mut t_916: Big;
let mut t_917: Big;
let mut t_918: Big;
let mut t_919: u8;
let mut t_920: u8;
let mut r_925: Tstd_Option_960e8fd3;
let mut t_926: Tstrata_types_Result_bbb79185;
let mut r_930: Tstrata_types_Result_862bda5f;
v_909 = __f0;
t_910 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_911 = __nm_bofs(((v_909) as i128));
t_912 = Big::S(86400000i64);
t_913 = __nm_bmul(t_911, t_912);
t_914 = __nm_ble(t_910, t_913);
t_915 = __nm_bofs(((v_909) as i128));
t_916 = Big::S(86400000i64);
t_917 = __nm_bmul(t_915, t_916);
t_918 = Big::S(9223372036854775807i64);
t_919 = __nm_ble(t_917, t_918);
t_920 = ((t_914) & (t_919));
if (t_920) != 0 {
let mut t_921: Big;
let mut t_922: Big;
let mut t_923: Big;
let mut t_924: i64;
t_921 = __nm_bofs(((v_909) as i128));
t_922 = Big::S(86400000i64);
t_923 = __nm_bmul(t_921, t_922);
if (((__nm_blt(t_923.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_923.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_924 = ((__nm_btos(t_923)) as i64);
r_925 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_924)) };
} else {
r_925 = __nm_c1b702981a87e507f();
}
t_926 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_925);
{ let __nm_s = t_926;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_927: i64;
let mut t_928: Tstrata_types_Value;
v_927 = __f0;
t_928 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_927)) };
r_930 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_928)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_929: Tstrata_types_EvalError;
v_929 = __f0;
r_930 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_929)) };
}
_ => {
__nm_trap();
}
}
}
r_932 = r_930;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_931: Tstrata_types_EvalError;
v_931 = __f0;
r_932 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_931)) };
}
_ => {
__nm_trap();
}
}
}
r_941 = r_932;
}
_ => {
let mut t_906: Tstrata_types_EvalError;
t_906 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_teb79b8839102eddf(), v_904);
r_941 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_906)) };
}
}
}
r_943 = r_941;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_942: Tstrata_types_EvalError;
v_942 = __f0;
r_943 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_942)) };
}
_ => {
__nm_trap();
}
}
}
r_1026 = r_943;
return r_1026;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o19(mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_944: Tstrata_types_Result_862bda5f;
let mut r_984: Tstrata_types_Result_862bda5f;
let mut r_1026: Tstrata_types_Result_862bda5f;
t_944 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_902, a1);
{ let __nm_s = t_944;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_945: Tstrata_types_Value;
let mut r_982: Tstrata_types_Result_862bda5f;
v_945 = __f0;
{ let __nm_s = v_945.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_982 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_948: i64;
let mut t_949: Tstrata_types_Result_bbb79185;
let mut r_973: Tstrata_types_Result_862bda5f;
v_948 = __f0.clone();
t_949 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_948);
{ let __nm_s = t_949;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_950: i64;
let mut t_951: Big;
let mut t_952: Big;
let mut t_953: Big;
let mut t_954: Big;
let mut t_955: u8;
let mut t_956: Big;
let mut t_957: Big;
let mut t_958: Big;
let mut t_959: Big;
let mut t_960: u8;
let mut t_961: u8;
let mut r_966: Tstd_Option_960e8fd3;
let mut t_967: Tstrata_types_Result_bbb79185;
let mut r_971: Tstrata_types_Result_862bda5f;
v_950 = __f0;
t_951 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_952 = __nm_bofs(((v_950) as i128));
t_953 = Big::S(3600000i64);
t_954 = __nm_bmul(t_952, t_953);
t_955 = __nm_ble(t_951, t_954);
t_956 = __nm_bofs(((v_950) as i128));
t_957 = Big::S(3600000i64);
t_958 = __nm_bmul(t_956, t_957);
t_959 = Big::S(9223372036854775807i64);
t_960 = __nm_ble(t_958, t_959);
t_961 = ((t_955) & (t_960));
if (t_961) != 0 {
let mut t_962: Big;
let mut t_963: Big;
let mut t_964: Big;
let mut t_965: i64;
t_962 = __nm_bofs(((v_950) as i128));
t_963 = Big::S(3600000i64);
t_964 = __nm_bmul(t_962, t_963);
if (((__nm_blt(t_964.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_964.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_965 = ((__nm_btos(t_964)) as i64);
r_966 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_965)) };
} else {
r_966 = __nm_c1b702981a87e507f();
}
t_967 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_966);
{ let __nm_s = t_967;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_968: i64;
let mut t_969: Tstrata_types_Value;
v_968 = __f0;
t_969 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_968)) };
r_971 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_969)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_970: Tstrata_types_EvalError;
v_970 = __f0;
r_971 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_970)) };
}
_ => {
__nm_trap();
}
}
}
r_973 = r_971;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_972: Tstrata_types_EvalError;
v_972 = __f0;
r_973 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_972)) };
}
_ => {
__nm_trap();
}
}
}
r_982 = r_973;
}
_ => {
let mut t_947: Tstrata_types_EvalError;
t_947 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tfcf780d655761898(), v_945);
r_982 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_947)) };
}
}
}
r_984 = r_982;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_983: Tstrata_types_EvalError;
v_983 = __f0;
r_984 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_983)) };
}
_ => {
__nm_trap();
}
}
}
r_1026 = r_984;
return r_1026;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o2(mut v_84: Tstrata_types_CmpOp, mut v_85: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_86: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut r_147: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_87: Tstrata_types_Result_862bda5f;
let mut r_94: Tstrata_types_Result_862bda5f;
t_87 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_88: Tstrata_types_Value;
let mut t_89: Tstrata_types_Result_862bda5f;
let mut r_92: Tstrata_types_Result_862bda5f;
v_88 = __f0;
t_89 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_90: Tstrata_types_Value;
v_90 = __f0;
r_92 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_88, v_90, 1u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_91: Tstrata_types_EvalError;
v_91 = __f0;
r_92 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_93: Tstrata_types_EvalError;
v_93 = __f0;
r_94 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_94;
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_95: Tstrata_types_Result_862bda5f;
let mut r_102: Tstrata_types_Result_862bda5f;
t_95 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_96: Tstrata_types_Value;
let mut t_97: Tstrata_types_Result_862bda5f;
let mut r_100: Tstrata_types_Result_862bda5f;
v_96 = __f0;
t_97 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_98: Tstrata_types_Value;
v_98 = __f0;
r_100 = k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u(v_96, v_98, 0u8);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_99: Tstrata_types_EvalError;
v_99 = __f0;
r_100 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_100;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_101: Tstrata_types_EvalError;
v_101 = __f0;
r_102 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_102;
}
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_103: Tstrata_types_Result_862bda5f;
let mut r_113: Tstrata_types_Result_862bda5f;
t_103 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_104: Tstrata_types_Value;
let mut t_105: Tstrata_types_Result_862bda5f;
let mut r_111: Tstrata_types_Result_862bda5f;
v_104 = __f0;
t_105 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_106: Tstrata_types_Value;
let mut t_109: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_106 = __f0;
t_109 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_107(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_111 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_104, v_106, t_109);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_110: Tstrata_types_EvalError;
v_110 = __f0;
r_111 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_112: Tstrata_types_EvalError;
v_112 = __f0;
r_113 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_113;
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_114: Tstrata_types_Result_862bda5f;
let mut r_124: Tstrata_types_Result_862bda5f;
t_114 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_115: Tstrata_types_Value;
let mut t_116: Tstrata_types_Result_862bda5f;
let mut r_122: Tstrata_types_Result_862bda5f;
v_115 = __f0;
t_116 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_117: Tstrata_types_Value;
let mut t_120: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_117 = __f0;
t_120 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_118(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_122 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_115, v_117, t_120);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_121: Tstrata_types_EvalError;
v_121 = __f0;
r_122 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_123: Tstrata_types_EvalError;
v_123 = __f0;
r_124 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_123)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_124;
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_125: Tstrata_types_Result_862bda5f;
let mut r_135: Tstrata_types_Result_862bda5f;
t_125 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_126: Tstrata_types_Value;
let mut t_127: Tstrata_types_Result_862bda5f;
let mut r_133: Tstrata_types_Result_862bda5f;
v_126 = __f0;
t_127 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_128: Tstrata_types_Value;
let mut t_131: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_128 = __f0;
t_131 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_129(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_133 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_126, v_128, t_131);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_132: Tstrata_types_EvalError;
v_132 = __f0;
r_133 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_133;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_134: Tstrata_types_EvalError;
v_134 = __f0;
r_135 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_135;
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_136: Tstrata_types_Result_862bda5f;
let mut r_146: Tstrata_types_Result_862bda5f;
t_136 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_85, a1.clone());
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_137: Tstrata_types_Value;
let mut t_138: Tstrata_types_Result_862bda5f;
let mut r_144: Tstrata_types_Result_862bda5f;
v_137 = __f0;
t_138 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_86, a1);
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_139: Tstrata_types_Value;
let mut t_142: Arc<dyn Fn(Tstd_Ordering) -> u8>;
v_139 = __f0;
t_142 = { (Arc::new(move |_a0: Tstd_Ordering| -> u8 { k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_l_140(_a0) }) as Arc<dyn Fn(Tstd_Ordering) -> u8>) };
r_144 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(v_137, v_139, t_142);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_143: Tstrata_types_EvalError;
v_143 = __f0;
r_144 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_144;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_145: Tstrata_types_EvalError;
v_145 = __f0;
r_146 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_145)) };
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
r_1109 = r_147;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o20(mut v_902: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_985: Tstrata_types_Result_862bda5f;
let mut r_1025: Tstrata_types_Result_862bda5f;
let mut r_1026: Tstrata_types_Result_862bda5f;
t_985 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_902, a1);
{ let __nm_s = t_985;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_986: Tstrata_types_Value;
let mut r_1023: Tstrata_types_Result_862bda5f;
v_986 = __f0;
{ let __nm_s = v_986.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1023 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_989: i64;
let mut t_990: Tstrata_types_Result_bbb79185;
let mut r_1014: Tstrata_types_Result_862bda5f;
v_989 = __f0.clone();
t_990 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_989);
{ let __nm_s = t_990;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_991: i64;
let mut t_992: Big;
let mut t_993: Big;
let mut t_994: Big;
let mut t_995: Big;
let mut t_996: u8;
let mut t_997: Big;
let mut t_998: Big;
let mut t_999: Big;
let mut t_1000: Big;
let mut t_1001: u8;
let mut t_1002: u8;
let mut r_1007: Tstd_Option_960e8fd3;
let mut t_1008: Tstrata_types_Result_bbb79185;
let mut r_1012: Tstrata_types_Result_862bda5f;
v_991 = __f0;
t_992 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee();
t_993 = __nm_bofs(((v_991) as i128));
t_994 = Big::S(60000i64);
t_995 = __nm_bmul(t_993, t_994);
t_996 = __nm_ble(t_992, t_995);
t_997 = __nm_bofs(((v_991) as i128));
t_998 = Big::S(60000i64);
t_999 = __nm_bmul(t_997, t_998);
t_1000 = Big::S(9223372036854775807i64);
t_1001 = __nm_ble(t_999, t_1000);
t_1002 = ((t_996) & (t_1001));
if (t_1002) != 0 {
let mut t_1003: Big;
let mut t_1004: Big;
let mut t_1005: Big;
let mut t_1006: i64;
t_1003 = __nm_bofs(((v_991) as i128));
t_1004 = Big::S(60000i64);
t_1005 = __nm_bmul(t_1003, t_1004);
if (((__nm_blt(t_1005.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1005.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_1006 = ((__nm_btos(t_1005)) as i64);
r_1007 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1006)) };
} else {
r_1007 = __nm_c1b702981a87e507f();
}
t_1008 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c(r_1007);
{ let __nm_s = t_1008;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbb79185::C0(__f0) => {
let mut v_1009: i64;
let mut t_1010: Tstrata_types_Value;
v_1009 = __f0;
t_1010 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_1009)) };
r_1012 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1010)) };
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1011: Tstrata_types_EvalError;
v_1011 = __f0;
r_1012 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1011)) };
}
_ => {
__nm_trap();
}
}
}
r_1014 = r_1012;
}
__nm_Tstrata_types_Result_bbb79185::C1(__f0) => {
let mut v_1013: Tstrata_types_EvalError;
v_1013 = __f0;
r_1014 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1013)) };
}
_ => {
__nm_trap();
}
}
}
r_1023 = r_1014;
}
_ => {
let mut t_988: Tstrata_types_EvalError;
t_988 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t016f98a9635c7c33(), v_986);
r_1023 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_988)) };
}
}
}
r_1025 = r_1023;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1024: Tstrata_types_EvalError;
v_1024 = __f0;
r_1025 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1024)) };
}
_ => {
__nm_trap();
}
}
}
r_1026 = r_1025;
return r_1026;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o21(mut v_1027: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_1028: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_1029: Tstrata_types_Result_862bda5f;
let mut r_1083: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_1029 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1027, a1.clone());
{ let __nm_s = t_1029;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1030: Tstrata_types_Value;
let mut t_1031: Tstrata_types_Result_862bda5f;
let mut r_1081: Tstrata_types_Result_862bda5f;
v_1030 = __f0;
t_1031 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1028, a1);
{ let __nm_s = t_1031;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1032: Tstrata_types_Value;
let mut r_1039: u8;
let mut r_1046: u8;
let mut t_1047: u8;
let mut r_1079: Tstrata_types_Result_862bda5f;
v_1032 = __f0;
{ let __nm_s = v_1030.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1039 = 1u8;
}
_ => {
r_1039 = 0u8;
}
}
}
{ let __nm_s = v_1032.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1046 = 1u8;
}
_ => {
r_1046 = 0u8;
}
}
}
t_1047 = ((r_1039) | (r_1046));
if (t_1047) != 0 {
r_1079 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_1078: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_1030.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1078 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1052: Arc<String>;
let mut r_1071: Tstrata_types_Result_862bda5f;
v_1052 = __f0.clone();
{ let __nm_s = v_1032.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1071 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1057: Arc<String>;
let mut t_1058: Big;
let mut t_1059: Arc<String>;
let mut t_1060: Big;
let mut t_1061: u8;
let mut r_1064: Tstrata_types_Result_862bda5f;
v_1057 = __f0.clone();
t_1058 = k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(0u8);
t_1059 = __nm_cat(v_1052.clone(), &*{v_1057.as_str()});
t_1060 = __nm_bofu(((__nm_sblen(&*{t_1059})) as u128));
t_1061 = __nm_blt(t_1058, t_1060);
if (t_1061) != 0 {
r_1064 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f();
} else {
let mut t_1062: Arc<String>;
let mut t_1063: Tstrata_types_Value;
t_1062 = __nm_cat(v_1052, &*{v_1057});
t_1063 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1062)) };
r_1064 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1063)) };
}
r_1071 = r_1064;
}
_ => {
let mut t_1054: Tstrata_types_EvalError;
t_1054 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t5ecffb9a4a99476b(), v_1032);
r_1071 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1054)) };
}
}
}
r_1078 = r_1071;
}
_ => {
let mut t_1049: Tstrata_types_EvalError;
t_1049 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t5ecffb9a4a99476b(), v_1030);
r_1078 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1049)) };
}
}
}
r_1079 = r_1078;
}
r_1081 = r_1079;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1080: Tstrata_types_EvalError;
v_1080 = __f0;
r_1081 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1080)) };
}
_ => {
__nm_trap();
}
}
}
r_1083 = r_1081;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1082: Tstrata_types_EvalError;
v_1082 = __f0;
r_1083 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1082)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_1083;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o22(mut v_1084: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_1085: Tstrata_types_Result_862bda5f;
let mut r_1108: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_1085 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_1084, a1);
{ let __nm_s = t_1085;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_1086: Tstrata_types_Value;
let mut r_1106: Tstrata_types_Result_862bda5f;
v_1086 = __f0;
{ let __nm_s = v_1086.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_1106 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_1087: u8;
let mut r_1088: Arc<String>;
let mut t_1089: Tstrata_types_Value;
v_1087 = __f0.clone();
if (v_1087) != 0 {
r_1088 = __nm_t604a7d77e9238547();
} else {
r_1088 = __nm_tb4fa2cc3b3605c12();
}
t_1089 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_1088)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1089)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_1090: i64;
let mut t_1091: Big;
let mut t_1092: Arc<String>;
let mut t_1093: Tstrata_types_Value;
v_1090 = __f0.clone();
t_1091 = __nm_bofs(((v_1090) as i128));
t_1092 = __nm_bdec(t_1091);
t_1093 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1092)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1093)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_1094: Arc<String>;
let mut t_1095: Tstrata_types_Value;
v_1094 = __f0.clone();
t_1095 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_1094)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1095)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_1096: i64;
let mut t_1097: Big;
let mut t_1098: Arc<String>;
let mut t_1099: Tstrata_types_Value;
v_1096 = __f0.clone();
t_1097 = __nm_bofs(((v_1096) as i128));
t_1098 = __nm_bdec(t_1097);
t_1099 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1098)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1099)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_1100: Tstrata_types_RecordId;
let mut t_1101: Big;
let mut t_1102: Arc<String>;
let mut t_1103: Tstrata_types_Value;
v_1100 = __f0.clone();
t_1101 = __nm_bofu(((v_1100.f_0) as u128));
t_1102 = __nm_bdec(t_1101);
t_1103 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1102)) };
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_1103)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut t_1105: Tstrata_types_EvalError;
t_1105 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t147bb94a94d87089(), v_1086);
r_1106 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_1105)) };
}
_ => {
__nm_trap();
}
}
}
r_1108 = r_1106;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_1107: Tstrata_types_EvalError;
v_1107 = __f0;
r_1108 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_1107)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_1108;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o3(mut v_148: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_149: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_150: Tstrata_types_Result_862bda5f;
let mut r_192: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_150 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_148, a1.clone());
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_151: Tstrata_types_Value;
let mut t_152: Tstrata_types_Result_862bda5f;
let mut r_190: Tstrata_types_Result_862bda5f;
v_151 = __f0;
t_152 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_149, a1);
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_153: Tstrata_types_Value;
let mut r_160: u8;
let mut r_167: u8;
let mut t_168: u8;
let mut r_188: Tstrata_types_Result_862bda5f;
v_153 = __f0;
{ let __nm_s = v_151.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_160 = 1u8;
}
_ => {
r_160 = 0u8;
}
}
}
{ let __nm_s = v_153.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_167 = 1u8;
}
_ => {
r_167 = 0u8;
}
}
}
t_168 = ((r_160) | (r_167));
if (t_168) != 0 {
r_188 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_187: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_153.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_187 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_179: Arc<Vec<Tstrata_types_Value>>;
let mut t_180: u8;
let mut t_182: u64;
let mut t_183: u64;
let mut t_186: Tstrata_types_Value;
v_179 = __f0.clone();
t_180 = 0u8;
t_182 = 0u64;
t_183 = (v_179.len() as u64);
'l_L_184: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut t_181: Tstrata_types_Value;
let mut t_185: u8;
if ((((t_182) >= (t_183)) as u8)) != 0 {
break 'l_L_184;
} else {
}
t_181 = v_179[__nm_ix(t_182)].clone();
t_185 = k_strata_types_Value_eq_f48447d0_u(t_181, v_151.clone());
t_180 = ((t_180) | (t_185));
t_182 = (t_182).wrapping_add(1u64);
}
t_186 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_180)) };
r_187 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_186)) };
}
_ => {
let mut t_170: Tstrata_types_EvalError;
t_170 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t7e15593219a5c010(), v_153);
r_187 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_170)) };
}
}
}
r_188 = r_187;
}
r_190 = r_188;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_189: Tstrata_types_EvalError;
v_189 = __f0;
r_190 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_189)) };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_190;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_191: Tstrata_types_EvalError;
v_191 = __f0;
r_192 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_191)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_192;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o4(mut v_206: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_207: Tstrata_types_Result_862bda5f;
let mut r_228: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_207 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_206, a1);
{ let __nm_s = t_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_208: Tstrata_types_Value;
let mut r_226: Tstrata_types_Result_862bda5f;
v_208 = __f0;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_226 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_213: Arc<String>;
let mut t_214: Arc<Vec<u32>>;
let mut t_215: Big;
let mut t_216: i64;
let mut t_217: Tstrata_types_Value;
v_213 = __f0.clone();
t_214 = k_std_str_chars_34ebed42(v_213);
t_215 = __nm_bofu(((({t_214}.len() as u64)) as u128));
if (((__nm_blt(t_215.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_215.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_216 = ((__nm_btos(t_215)) as i64);
t_217 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_216)) };
r_226 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_217)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_222: Arc<Vec<Tstrata_types_Value>>;
let mut t_223: Big;
let mut t_224: i64;
let mut t_225: Tstrata_types_Value;
v_222 = __f0.clone();
t_223 = __nm_bofu(((({v_222}.len() as u64)) as u128));
if (((__nm_blt(t_223.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_223.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.eval", &*{"i64 out of range"});
} else {
}
t_224 = ((__nm_btos(t_223)) as i64);
t_225 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_224)) };
r_226 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_225)) };
}
_ => {
let mut t_210: Tstrata_types_EvalError;
t_210 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tdaa18e78549b2fe7(), v_208);
r_226 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_210)) };
}
}
}
r_228 = r_226;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_227: Tstrata_types_EvalError;
v_227 = __f0;
r_228 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_227)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_228;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o5(mut v_229: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_230: Tstrata_types_Result_862bda5f;
let mut r_247: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_230 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_229, a1);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_231: Tstrata_types_Value;
let mut r_245: Tstrata_types_Result_862bda5f;
v_231 = __f0;
{ let __nm_s = v_231.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_245 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Tstrata_types_Value;
v_236 = __f0.clone();
t_237 = k_std_str_to_lowercase_dad1948f(v_236);
t_238 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_237)) };
r_245 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_238)) };
}
_ => {
let mut t_233: Tstrata_types_EvalError;
t_233 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t36dcc78845bf56a2(), v_231);
r_245 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_233)) };
}
}
}
r_247 = r_245;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_246: Tstrata_types_EvalError;
v_246 = __f0;
r_247 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_246)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_247;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o6(mut v_248: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_249: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_250: Tstrata_types_Result_862bda5f;
let mut r_305: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_250 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_248, a1.clone());
{ let __nm_s = t_250;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_251: Tstrata_types_Value;
let mut t_252: Tstrata_types_Result_862bda5f;
let mut r_303: Tstrata_types_Result_862bda5f;
v_251 = __f0;
t_252 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_249, a1);
{ let __nm_s = t_252;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_253: Tstrata_types_Value;
let mut r_260: u8;
let mut r_267: u8;
let mut t_268: u8;
let mut r_301: Tstrata_types_Result_862bda5f;
v_253 = __f0;
{ let __nm_s = v_251.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_260 = 1u8;
}
_ => {
r_260 = 0u8;
}
}
}
{ let __nm_s = v_253.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_267 = 1u8;
}
_ => {
r_267 = 0u8;
}
}
}
t_268 = ((r_260) | (r_267));
if (t_268) != 0 {
r_301 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_300: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_251.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_300 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_273: Arc<String>;
let mut r_287: Tstrata_types_Result_862bda5f;
v_273 = __f0.clone();
{ let __nm_s = v_253;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_287 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_278: Arc<String>;
let mut t_279: u8;
let mut t_280: Tstrata_types_Value;
v_278 = __f0;
t_279 = k_std_str_contains_d3ca5232_u(v_273, v_278);
t_280 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_279)) };
r_287 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_280)) };
}
_ => {
let mut t_275: Tstrata_types_EvalError;
t_275 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t4baf4c15162fbb2b(), v_251);
r_287 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_275)) };
}
}
}
r_300 = r_287;
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_292: Arc<Vec<Tstrata_types_Value>>;
let mut t_293: u8;
let mut t_295: u64;
let mut t_296: u64;
let mut t_299: Tstrata_types_Value;
v_292 = __f0.clone();
t_293 = 0u8;
t_295 = 0u64;
t_296 = (v_292.len() as u64);
'l_L_297: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.eval");
let mut t_294: Tstrata_types_Value;
let mut t_298: u8;
if ((((t_295) >= (t_296)) as u8)) != 0 {
break 'l_L_297;
} else {
}
t_294 = v_292[__nm_ix(t_295)].clone();
t_298 = k_strata_types_Value_eq_f48447d0_u(t_294, v_253.clone());
t_293 = ((t_293) | (t_298));
t_295 = (t_295).wrapping_add(1u64);
}
t_299 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_293)) };
r_300 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_299)) };
}
_ => {
let mut t_270: Tstrata_types_EvalError;
t_270 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t4baf4c15162fbb2b(), v_251);
r_300 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_270)) };
}
}
}
r_301 = r_300;
}
r_303 = r_301;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_302: Tstrata_types_EvalError;
v_302 = __f0;
r_303 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_302)) };
}
_ => {
__nm_trap();
}
}
}
r_305 = r_303;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_304: Tstrata_types_EvalError;
v_304 = __f0;
r_305 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_305;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o7(mut v_306: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env, mut v_307: Tstrata_types_Expr) -> Tstrata_types_Result_862bda5f {
let mut t_308: Tstrata_types_Result_862bda5f;
let mut r_357: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_308 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_306, a1.clone());
{ let __nm_s = t_308;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_309: Tstrata_types_Value;
let mut t_310: Tstrata_types_Result_862bda5f;
let mut r_355: Tstrata_types_Result_862bda5f;
v_309 = __f0;
t_310 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_307, a1);
{ let __nm_s = t_310;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_311: Tstrata_types_Value;
let mut r_318: u8;
let mut r_325: u8;
let mut t_326: u8;
let mut r_353: Tstrata_types_Result_862bda5f;
v_311 = __f0;
{ let __nm_s = v_309.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_318 = 1u8;
}
_ => {
r_318 = 0u8;
}
}
}
{ let __nm_s = v_311.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_325 = 1u8;
}
_ => {
r_325 = 0u8;
}
}
}
t_326 = ((r_318) | (r_325));
if (t_326) != 0 {
r_353 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
} else {
let mut r_352: Tstrata_types_Result_862bda5f;
{ let __nm_s = v_309.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_352 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_331: Arc<String>;
let mut r_345: Tstrata_types_Result_862bda5f;
v_331 = __f0.clone();
{ let __nm_s = v_311;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_345 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_336: Arc<String>;
let mut t_337: u8;
let mut t_338: Tstrata_types_Value;
v_336 = __f0;
t_337 = k_std_str_starts_with_27c40306_u(v_331, v_336);
t_338 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_337)) };
r_345 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_338)) };
}
_ => {
let mut t_333: Tstrata_types_EvalError;
t_333 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tf8052105d22ab7c5(), v_309);
r_345 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_333)) };
}
}
}
r_352 = r_345;
}
_ => {
let mut t_328: Tstrata_types_EvalError;
t_328 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tf8052105d22ab7c5(), v_309);
r_352 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_328)) };
}
}
}
r_353 = r_352;
}
r_355 = r_353;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_354: Tstrata_types_EvalError;
v_354 = __f0;
r_355 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_354)) };
}
_ => {
__nm_trap();
}
}
}
r_357 = r_355;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_356: Tstrata_types_EvalError;
v_356 = __f0;
r_357 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_357;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o8(mut v_358: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_359: Tstrata_types_Result_862bda5f;
let mut r_376: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_359 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_358, a1);
{ let __nm_s = t_359;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_360: Tstrata_types_Value;
let mut r_374: Tstrata_types_Result_862bda5f;
v_360 = __f0;
{ let __nm_s = v_360.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_374 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_365: Arc<String>;
let mut t_366: u8;
let mut t_367: Tstrata_types_Value;
v_365 = __f0.clone();
t_366 = k_strata_kernel_model_core_tenant_rule_lan_138d018c(v_365);
t_367 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_366)) };
r_374 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_367)) };
}
_ => {
let mut t_362: Tstrata_types_EvalError;
t_362 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t525b8a727ecb8f16(), v_360);
r_374 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_362)) };
}
}
}
r_376 = r_374;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_375: Tstrata_types_EvalError;
v_375 = __f0;
r_376 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_375)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_376;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_o9(mut v_377: Tstrata_types_Expr, mut a1: Tstrata_kernel_model_core_tenant_rule_language_Env) -> Tstrata_types_Result_862bda5f {
let mut t_378: Tstrata_types_Result_862bda5f;
let mut r_395: Tstrata_types_Result_862bda5f;
let mut r_1109: Tstrata_types_Result_862bda5f;
t_378 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(v_377, a1);
{ let __nm_s = t_378;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_379: Tstrata_types_Value;
let mut r_393: Tstrata_types_Result_862bda5f;
v_379 = __f0;
{ let __nm_s = v_379.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_393 = k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd();
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_384: Arc<String>;
let mut t_385: i64;
let mut t_386: Tstrata_types_Value;
v_384 = __f0.clone();
t_385 = k_strata_kernel_model_core_tenant_rule_lan_f87ea597(v_384);
t_386 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_385)) };
r_393 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_386)) };
}
_ => {
let mut t_381: Tstrata_types_EvalError;
t_381 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_tc010e61e87718a88(), v_379);
r_393 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_381)) };
}
}
}
r_395 = r_393;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_394: Tstrata_types_EvalError;
v_394 = __f0;
r_395 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_394)) };
}
_ => {
__nm_trap();
}
}
}
r_1109 = r_395;
return r_1109;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_8b60def1(mut a0: u32) -> u8 {
return k_std_char_is_emoji_b0a07d4f(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62(mut a0: i64) -> Tstrata_types_Result_bbb79185 {
let mut x_0: Big;
let mut t_1: i64;
let mut x_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: Tstrata_types_Result_bbb79185;
x_0 = __nm_bofs(((a0) as i128));
t_1 = k_strata_kernel_model_core_tenant_rule_lan_a8ad84eb(0u8);
x_2 = __nm_bofs(((t_1) as i128));
t_3 = __nm_bneg(x_2.clone());
t_4 = __nm_ble(t_3, x_0.clone());
t_5 = __nm_ble(x_0, x_2);
t_6 = ((t_4) & (t_5));
if (t_6) != 0 {
r_7 = Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C0(a0)) };
} else {
r_7 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368();
}
return r_7;
}

fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368__nm_init() -> Tstrata_types_Result_bbb79185 {
let mut t_0: Tstrata_types_EvalError;
t_0 = Tstrata_types_EvalError { f_0: __nm_t2279f79158ea7472() };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368() -> Tstrata_types_Result_bbb79185 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368, k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f(mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_bf59562b {
let mut r_50: Tstrata_types_Result_bf59562b;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut r_7: Tstrata_types_Result_bf59562b;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_7 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_3)) };
}
_ => {
r_7 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
}
}
r_50 = r_7;
}
_ => {
r_50 = k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9();
}
}
}
return r_50;
}

fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_te88e93ef3437097d())) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9, k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_a8ad84eb(mut a0: u8) -> i64 {
return (9007199254740991u64 as i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_b643c33d(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_base_30ed1578(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c(mut a0: Tstd_Option_960e8fd3) -> Tstrata_types_Result_bbb79185 {
let mut r_1: Tstrata_types_Result_bbb79185;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_1 = k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982();
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_0: i64;
v_0 = __f0;
r_1 = k_strata_kernel_model_core_tenant_rule_lan_99b29a62(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982__nm_init() -> Tstrata_types_Result_bbb79185 {
let mut t_0: Tstrata_types_EvalError;
t_0 = Tstrata_types_EvalError { f_0: __nm_t2279f79158ea7472() };
return Tstrata_types_Result_bbb79185 { v: Arc::new(__nm_Tstrata_types_Result_bbb79185::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982() -> Tstrata_types_Result_bbb79185 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982, k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_bbe06315(mut a0: Tstrata_types_Scope) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = __nm_ta79dc0c08fc9336b();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = __nm_tdc08fd4b33c93f1e();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = __nm_t258a1e4b80338236();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value) -> Tstrata_types_Result_f9bc265d {
let mut r_6: u8;
let mut r_26: Tstrata_types_Result_f9bc265d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
if (r_6) != 0 {
r_26 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
} else {
let mut r_13: u8;
let mut r_25: Tstrata_types_Result_f9bc265d;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = 1u8;
}
_ => {
r_13 = 0u8;
}
}
}
if (r_13) != 0 {
r_25 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474();
} else {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut t_17: u8;
let mut r_24: Tstrata_types_Result_f9bc265d;
t_14 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0.clone());
t_15 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1.clone());
t_16 = __nm_seq(&*{t_14}, &*{t_15});
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_EvalError;
t_18 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a0);
t_19 = __nm_cat(__nm_te075a63141d4228c(), &*{t_18});
t_20 = __nm_cat(t_19, &*{" with a "});
t_21 = k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(a1);
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = Tstrata_types_EvalError { f_0: t_22 };
r_24 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_23)) };
} else {
r_24 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551();
}
r_25 = r_24;
}
r_26 = r_25;
}
return r_26;
}

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551__nm_init() -> Tstrata_types_Result_f9bc265d {
return Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(1u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551() -> Tstrata_types_Result_f9bc265d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551, k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474__nm_init() -> Tstrata_types_Result_f9bc265d {
return Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(0u8)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474() -> Tstrata_types_Result_f9bc265d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474, k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(mut a0: Tstrata_types_Expr) -> Arc<String> {
let mut r_164: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(v_0, __nm_t3776096e9733584b());
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_1: Tstrata_types_Scope;
let mut v_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
v_1 = __f0;
v_2 = __f1;
t_3 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_1);
t_4 = __nm_cat(t_3, &*{"."});
r_164 = __nm_cat(t_4, &*{v_2});
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_5: Tstrata_types_Scope;
let mut v_6: Arc<String>;
let mut v_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
t_8 = k_strata_kernel_model_core_tenant_rule_lan_bbe06315(v_5);
t_9 = __nm_cat(t_8, &*{"."});
t_10 = __nm_cat(t_9, &*{v_6});
t_11 = __nm_cat(t_10, &*{"."});
r_164 = __nm_cat(t_11, &*{v_7});
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_12: Arc<String>;
v_12 = __f0;
r_164 = __nm_cat(__nm_tb9e0216f5f77d9cd(), &*{v_12});
}
__nm_Tstrata_types_Expr::C4 => {
r_164 = __nm_t9fa5a261ab02946c();
}
__nm_Tstrata_types_Expr::C5 => {
r_164 = __nm_tc53076276e0c0460();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_13: Tstrata_types_RoleId;
let mut t_14: Arc<String>;
v_13 = __f0;
t_14 = __nm_cat(__nm_ta1c644921e38110b(), &*{v_13.f_0});
r_164 = __nm_cat(t_14, &*{")"});
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_15: Tstrata_types_Expr;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
v_15 = __f0;
t_16 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_15);
t_17 = __nm_cat(__nm_t7b7e6b232f3ae025(), &*{t_16});
r_164 = __nm_cat(t_17, &*{")"});
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_18: Arc<Vec<Tstrata_types_Expr>>;
v_18 = __f0;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_18, __nm_t5260650a9abd9bde(), __nm_t604a7d77e9238547(), __nm_t3776096e9733584b());
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Expr>>;
v_19 = __f0;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_0089b44b_u(v_19, __nm_t7067a6eec88c27b9(), __nm_tb4fa2cc3b3605c12(), __nm_t3776096e9733584b());
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_20: Tstrata_types_CmpOp;
let mut v_21: Tstrata_types_Expr;
let mut v_22: Tstrata_types_Expr;
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o0(v_20, v_21, v_22);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_54: Tstrata_types_Expr;
let mut v_55: Tstrata_types_Expr;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
v_54 = __f0;
v_55 = __f1;
t_56 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_54);
t_57 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_56});
t_58 = __nm_cat(t_57, &*{" in "});
t_59 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_55);
t_60 = __nm_cat(t_58, &*{t_59});
r_164 = __nm_cat(t_60, &*{")"});
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_61: Tstrata_types_Expr;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
v_61 = __f0;
t_62 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_61);
t_63 = __nm_cat(__nm_t7d2744876416b8ae(), &*{t_62});
r_164 = __nm_cat(t_63, &*{")"});
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_64: Tstrata_types_Expr;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
v_64 = __f0;
t_65 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_64);
t_66 = __nm_cat(__nm_tf1328dece72f67ae(), &*{t_65});
r_164 = __nm_cat(t_66, &*{")"});
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_67: Tstrata_types_Expr;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
v_67 = __f0;
t_68 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_67);
t_69 = __nm_cat(__nm_t77ad6e5353d9880e(), &*{t_68});
r_164 = __nm_cat(t_69, &*{")"});
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_70: Tstrata_types_Expr;
let mut v_71: Tstrata_types_Expr;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
v_70 = __f0;
v_71 = __f1;
t_72 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70);
t_73 = __nm_cat(__nm_t5cb69644eea3cb65(), &*{t_72});
t_74 = __nm_cat(t_73, &*{", "});
t_75 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_71);
t_76 = __nm_cat(t_74, &*{t_75});
r_164 = __nm_cat(t_76, &*{")"});
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_77: Tstrata_types_Expr;
let mut v_78: Tstrata_types_Expr;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
v_77 = __f0;
v_78 = __f1;
t_79 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_77);
t_80 = __nm_cat(__nm_t20cda1a2a283c406(), &*{t_79});
t_81 = __nm_cat(t_80, &*{", "});
t_82 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_78);
t_83 = __nm_cat(t_81, &*{t_82});
r_164 = __nm_cat(t_83, &*{")"});
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_84: Tstrata_types_Expr;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
v_84 = __f0;
t_85 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_84);
t_86 = __nm_cat(__nm_t60265979e9b68a26(), &*{t_85});
r_164 = __nm_cat(t_86, &*{")"});
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_87: Tstrata_types_Expr;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
v_87 = __f0;
t_88 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_87);
t_89 = __nm_cat(__nm_t5360e10c02f30dc2(), &*{t_88});
r_164 = __nm_cat(t_89, &*{")"});
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_90: Tstrata_types_Expr;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
v_90 = __f0;
t_91 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_90);
t_92 = __nm_cat(__nm_td908d1a805aa0d75(), &*{t_91});
r_164 = __nm_cat(t_92, &*{")"});
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_93: Tstrata_types_Expr;
let mut v_94: Tstrata_types_Expr;
let mut v_95: Tstrata_types_Expr;
let mut v_96: Tstrata_types_Expr;
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
v_96 = __f3;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o1(v_93, v_94, v_95, v_96);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_108: Tstrata_types_Expr;
let mut v_109: Tstrata_types_Expr;
let mut v_110: Tstrata_types_Expr;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
v_108 = __f0;
v_109 = __f1;
v_110 = __f2;
t_111 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_108);
t_112 = __nm_cat(__nm_t3a17d52cd659c0ac(), &*{t_111});
t_113 = __nm_cat(t_112, &*{", "});
t_114 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_109);
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = __nm_cat(t_115, &*{", "});
t_117 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_110);
t_118 = __nm_cat(t_116, &*{t_117});
r_164 = __nm_cat(t_118, &*{")"});
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_119: Tstrata_types_ArithOp;
let mut v_120: Tstrata_types_Expr;
let mut v_121: Tstrata_types_Expr;
v_119 = __f0;
v_120 = __f1;
v_121 = __f2;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o2(v_119, v_120, v_121);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_138: Tstrata_types_Expr;
let mut v_139: Tstrata_types_Expr;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
v_138 = __f0;
v_139 = __f1;
t_140 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_138);
t_141 = __nm_cat(__nm_t8e18b6d102b7559f(), &*{t_140});
t_142 = __nm_cat(t_141, &*{", "});
t_143 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_139);
t_144 = __nm_cat(t_142, &*{t_143});
r_164 = __nm_cat(t_144, &*{")"});
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_145: Tstrata_types_DurationUnit;
let mut v_146: Tstrata_types_Expr;
v_145 = __f0;
v_146 = __f1;
r_164 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o3(v_145, v_146);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_154: Tstrata_types_Expr;
let mut v_155: Tstrata_types_Expr;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
v_154 = __f0;
v_155 = __f1;
t_156 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_154);
t_157 = __nm_cat(__nm_t79790f7b5ae47301(), &*{t_156});
t_158 = __nm_cat(t_157, &*{", "});
t_159 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_155);
t_160 = __nm_cat(t_158, &*{t_159});
r_164 = __nm_cat(t_160, &*{")"});
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_161: Tstrata_types_Expr;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
v_161 = __f0;
t_162 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_161);
t_163 = __nm_cat(__nm_t995e708dbd48dbac(), &*{t_162});
r_164 = __nm_cat(t_163, &*{")"});
}
_ => {
__nm_trap();
}
}
}
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o0(mut v_20: Tstrata_types_CmpOp, mut v_21: Tstrata_types_Expr, mut v_22: Tstrata_types_Expr) -> Arc<String> {
let mut r_53: Arc<String>;
let mut r_164: Arc<String>;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_23 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_24 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_23});
t_25 = __nm_cat(t_24, &*{" == "});
t_26 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_27 = __nm_cat(t_25, &*{t_26});
r_53 = __nm_cat(t_27, &*{")"});
}
__nm_Tstrata_types_CmpOp::C1 => {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_28 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_29 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_28});
t_30 = __nm_cat(t_29, &*{" != "});
t_31 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_32 = __nm_cat(t_30, &*{t_31});
r_53 = __nm_cat(t_32, &*{")"});
}
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
t_33 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_34 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_33});
t_35 = __nm_cat(t_34, &*{" < "});
t_36 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_37 = __nm_cat(t_35, &*{t_36});
r_53 = __nm_cat(t_37, &*{")"});
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
t_38 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_39 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_38});
t_40 = __nm_cat(t_39, &*{" <= "});
t_41 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_42 = __nm_cat(t_40, &*{t_41});
r_53 = __nm_cat(t_42, &*{")"});
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
t_43 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_44 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_43});
t_45 = __nm_cat(t_44, &*{" > "});
t_46 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_47 = __nm_cat(t_45, &*{t_46});
r_53 = __nm_cat(t_47, &*{")"});
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_48 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_21);
t_49 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_48});
t_50 = __nm_cat(t_49, &*{" >= "});
t_51 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_22);
t_52 = __nm_cat(t_50, &*{t_51});
r_53 = __nm_cat(t_52, &*{")"});
}
_ => {
__nm_trap();
}
}
}
r_164 = r_53;
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o1(mut v_93: Tstrata_types_Expr, mut v_94: Tstrata_types_Expr, mut v_95: Tstrata_types_Expr, mut v_96: Tstrata_types_Expr) -> Arc<String> {
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut r_164: Arc<String>;
t_97 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_93);
t_98 = __nm_cat(__nm_tc03d9f88b4b8fd69(), &*{t_97});
t_99 = __nm_cat(t_98, &*{", "});
t_100 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_94);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = __nm_cat(t_101, &*{", "});
t_103 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_95);
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_104, &*{", "});
t_106 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_96);
t_107 = __nm_cat(t_105, &*{t_106});
r_164 = __nm_cat(t_107, &*{")"});
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o2(mut v_119: Tstrata_types_ArithOp, mut v_120: Tstrata_types_Expr, mut v_121: Tstrata_types_Expr) -> Arc<String> {
let mut r_137: Arc<String>;
let mut r_164: Arc<String>;
{ let __nm_s = v_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
t_122 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_120);
t_123 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_122});
t_124 = __nm_cat(t_123, &*{" + "});
t_125 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_126 = __nm_cat(t_124, &*{t_125});
r_137 = __nm_cat(t_126, &*{")"});
}
__nm_Tstrata_types_ArithOp::C1 => {
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
t_127 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_120);
t_128 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_127});
t_129 = __nm_cat(t_128, &*{" - "});
t_130 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_131 = __nm_cat(t_129, &*{t_130});
r_137 = __nm_cat(t_131, &*{")"});
}
__nm_Tstrata_types_ArithOp::C2 => {
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
t_132 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_120);
t_133 = __nm_cat(__nm_t945abf4c7178574f(), &*{t_132});
t_134 = __nm_cat(t_133, &*{" * "});
t_135 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_121);
t_136 = __nm_cat(t_134, &*{t_135});
r_137 = __nm_cat(t_136, &*{")"});
}
_ => {
__nm_trap();
}
}
}
r_164 = r_137;
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8_o3(mut v_145: Tstrata_types_DurationUnit, mut v_146: Tstrata_types_Expr) -> Arc<String> {
let mut r_153: Arc<String>;
let mut r_164: Arc<String>;
{ let __nm_s = v_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
t_147 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_146);
t_148 = __nm_cat(__nm_t1e384b53d9f9f063(), &*{t_147});
r_153 = __nm_cat(t_148, &*{")"});
}
__nm_Tstrata_types_DurationUnit::C1 => {
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
t_149 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_146);
t_150 = __nm_cat(__nm_t385bf7f3e66b4eba(), &*{t_149});
r_153 = __nm_cat(t_150, &*{")"});
}
__nm_Tstrata_types_DurationUnit::C2 => {
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
t_151 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_146);
t_152 = __nm_cat(__nm_taf8b082d79710d8e(), &*{t_151});
r_153 = __nm_cat(t_152, &*{")"});
}
_ => {
__nm_trap();
}
}
}
r_164 = r_153;
return r_164;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u(mut a0: Tstrata_types_Scope, mut a1: Arc<String>) -> Tstd_Option_4876a7a4 {
let mut r_30: Tstd_Option_4876a7a4;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
_ => {
let mut t_0: u8;
let mut r_9: Tstd_Option_4876a7a4;
t_0 = __nm_seq(&*{a1.as_str()}, &*{"$id"});
if (t_0) != 0 {
r_9 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e();
} else {
let mut t_1: u8;
let mut r_8: Tstd_Option_4876a7a4;
t_1 = __nm_seq(&*{a1.as_str()}, &*{"$version"});
if (t_1) != 0 {
r_8 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece();
} else {
let mut t_2: u8;
let mut r_7: Tstd_Option_4876a7a4;
t_2 = __nm_seq(&*{a1.as_str()}, &*{"$created_by"});
if (t_2) != 0 {
r_7 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d();
} else {
let mut t_3: u8;
let mut r_6: Tstd_Option_4876a7a4;
t_3 = __nm_seq(&*{a1.as_str()}, &*{"$created_at"});
if (t_3) != 0 {
r_6 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
let mut t_4: u8;
let mut r_5: Tstd_Option_4876a7a4;
t_4 = __nm_seq(&*{a1}, &*{"$updated_at"});
if (t_4) != 0 {
r_5 = k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504();
} else {
r_5 = __nm_c0b211b0b6b0d61b4();
}
r_6 = r_5;
}
r_7 = r_6;
}
r_8 = r_7;
}
r_9 = r_8;
}
r_30 = r_9;
}
}
}
return r_30;
}

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c849d5159edbca3dc();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c3c38e3731f53ecd3();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_ca4031d6280991d54();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504__nm_init)) }

fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d__nm_init() -> Tstd_Option_4876a7a4 {
let mut t_0: Tstrata_types_Shape;
t_0 = __nm_c0d1130738e181488();
return Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C1(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d, k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_dcc1812c(mut a0: Tstrata_types_Value) -> Arc<String> {
let mut r_6: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = __nm_t77413b11a83af426();
}
__nm_Tstrata_types_Value::C1(__f0) => {
r_6 = __nm_t370f94ec1a1f27dc();
}
__nm_Tstrata_types_Value::C2(__f0) => {
r_6 = __nm_t9dc9fd89e92834aa();
}
__nm_Tstrata_types_Value::C3(__f0) => {
r_6 = __nm_ta59d23c59408040f();
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_6 = __nm_t74fc3d2cefeeff3c();
}
__nm_Tstrata_types_Value::C5(__f0) => {
r_6 = __nm_tc4522a444aceff5b();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = __nm_td0d85b739f0d7558();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value, mut a2: Arc<dyn Fn(Tstd_Ordering) -> u8>) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Result_f9bc265d;
let mut r_72: Tstrata_types_Result_862bda5f;
t_0 = k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_1: u8;
let mut r_70: Tstrata_types_Result_862bda5f;
v_1 = __f0;
if (v_1) != 0 {
let mut r_69: Tstrata_types_Result_862bda5f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_5: i64;
let mut r_24: Tstrata_types_Result_862bda5f;
v_5 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_9: i64;
let mut t_10: u8;
let mut r_13: Tstd_Ordering;
let mut t_14: u8;
let mut t_15: Tstrata_types_Value;
v_9 = __f0;
t_10 = (((v_5) < (v_9)) as u8);
if (t_10) != 0 {
r_13 = __nm_c4406cf77e749bec8();
} else {
let mut t_11: u8;
let mut r_12: Tstd_Ordering;
t_11 = (((v_5) == (v_9)) as u8);
if (t_11) != 0 {
r_12 = __nm_cd61bfcc30a3c7c2a();
} else {
r_12 = __nm_c63b58db0ea682dc4();
}
r_13 = r_12;
}
t_14 = (&*(a2))(r_13);
t_15 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_14)) };
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_15)) };
}
_ => {
let mut t_6: Tstrata_types_EvalError;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_24 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_6)) };
}
}
}
r_69 = r_24;
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_25: Arc<String>;
let mut r_44: Tstrata_types_Result_862bda5f;
v_25 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: u8;
let mut r_35: Tstd_Ordering;
let mut t_36: u8;
let mut t_37: Tstrata_types_Value;
v_31 = __f0;
t_32 = __nm_slt(&*{v_25.as_str()}, &*{v_31.as_str()});
if (t_32) != 0 {
r_35 = __nm_c4406cf77e749bec8();
} else {
let mut t_33: u8;
let mut r_34: Tstd_Ordering;
t_33 = __nm_seq(&*{v_25}, &*{v_31});
if (t_33) != 0 {
r_34 = __nm_cd61bfcc30a3c7c2a();
} else {
r_34 = __nm_c63b58db0ea682dc4();
}
r_35 = r_34;
}
t_36 = (&*(a2))(r_35);
t_37 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_36)) };
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_37)) };
}
_ => {
let mut t_26: Tstrata_types_EvalError;
t_26 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_44 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_26)) };
}
}
}
r_69 = r_44;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_45: i64;
let mut r_64: Tstrata_types_Result_862bda5f;
v_45 = __f0.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_53: i64;
let mut t_54: u8;
let mut r_57: Tstd_Ordering;
let mut t_58: u8;
let mut t_59: Tstrata_types_Value;
v_53 = __f0;
t_54 = (((v_45) < (v_53)) as u8);
if (t_54) != 0 {
r_57 = __nm_c4406cf77e749bec8();
} else {
let mut t_55: u8;
let mut r_56: Tstd_Ordering;
t_55 = (((v_45) == (v_53)) as u8);
if (t_55) != 0 {
r_56 = __nm_cd61bfcc30a3c7c2a();
} else {
r_56 = __nm_c63b58db0ea682dc4();
}
r_57 = r_56;
}
t_58 = (&*(a2))(r_57);
t_59 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(t_58)) };
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_59)) };
}
_ => {
let mut t_46: Tstrata_types_EvalError;
t_46 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_64 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_46)) };
}
}
}
r_69 = r_64;
}
_ => {
let mut t_2: Tstrata_types_EvalError;
t_2 = k_strata_kernel_model_core_tenant_rule_lan_428319ed_u(__nm_t85b8a7c4413c1b38(), a0);
r_69 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_2)) };
}
}
}
r_70 = r_69;
} else {
r_70 = k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7();
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_71: Tstrata_types_EvalError;
v_71 = __f0;
r_72 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
return r_72;
}

fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7() -> Tstrata_types_Result_862bda5f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7, k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_ecc8bafc(mut a0: u8) -> Big {
return Big::S(4096i64);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f44d439f(mut a0: u32) -> u8 {
return k_std_char_is_emoji_modifier_680df2aa(a0);
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(mut a0: Tstrata_types_Value, mut a1: Arc<String>) -> Arc<String> {
let mut r_53: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_53 = __nm_cat(a1, &*{"null"});
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut r_1: Arc<String>;
v_0 = __f0;
if (v_0) != 0 {
r_1 = __nm_t604a7d77e9238547();
} else {
r_1 = __nm_tb4fa2cc3b3605c12();
}
r_53 = __nm_cat(a1, &*{r_1});
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_2: i64;
let mut t_3: Big;
let mut t_4: Arc<String>;
v_2 = __f0;
t_3 = __nm_bofs(((v_2) as i128));
t_4 = __nm_bdec(t_3);
r_53 = __nm_cat(a1, &*{t_4});
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<Vec<u32>>;
let mut t_8: Arc<String>;
let mut t_10: u64;
let mut t_11: u64;
let mut t_26: Arc<String>;
v_5 = __f0;
t_6 = __nm_cat(a1, &*{"'"});
t_7 = k_std_str_chars_34ebed42(v_5);
t_8 = __nm_t3776096e9733584b();
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
let mut t_9: u32;
let mut x_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut r_25: Arc<String>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
x_13 = k_std_char_code_b1b749bb(t_9);
t_14 = Big::S(39i64);
t_15 = __nm_beq(x_13.clone(), t_14);
if (t_15) != 0 {
r_25 = __nm_t5048edee0aab0de5();
} else {
let mut t_16: Big;
let mut t_17: u8;
let mut r_24: Arc<String>;
t_16 = Big::S(92i64);
t_17 = __nm_beq(x_13.clone(), t_16);
if (t_17) != 0 {
r_24 = __nm_t15cf6f3eb0b2d6d0();
} else {
let mut t_18: Big;
let mut t_19: u8;
let mut r_23: Arc<String>;
t_18 = Big::S(10i64);
t_19 = __nm_beq(x_13, t_18);
if (t_19) != 0 {
r_23 = __nm_tf7b28048d9c03414();
} else {
let mut t_20: Arc<Vec<Big>>;
let mut t_21: Big;
let mut t_22: Arc<Vec<Big>>;
t_20 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09();
t_21 = k_std_char_code_b1b749bb(t_9);
t_22 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.model_core.tenant_rule_language.write_value", &mut __t, __v); __t };
r_23 = k_std_unicode_encode_7dd1ca56(t_22);
}
r_24 = r_23;
}
r_25 = r_24;
}
t_8 = __nm_cat(t_8, &*{r_25});
t_10 = (t_10).wrapping_add(1u64);
}
t_26 = __nm_cat(t_6, &*{t_8});
r_53 = __nm_cat(t_26, &*{"'"});
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_27: i64;
let mut t_28: Arc<String>;
let mut t_29: Big;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
v_27 = __f0;
t_28 = __nm_cat(a1, &*{"time("});
t_29 = __nm_bofs(((v_27) as i128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(t_28, &*{t_30});
r_53 = __nm_cat(t_31, &*{")"});
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_32: Tstrata_types_RecordId;
let mut t_33: Arc<String>;
let mut t_34: Big;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
v_32 = __f0;
t_33 = __nm_cat(a1, &*{"ref("});
t_34 = __nm_bofu(((v_32.f_0) as u128));
t_35 = __nm_bdec(t_34);
t_36 = __nm_cat(t_33, &*{t_35});
r_53 = __nm_cat(t_36, &*{")"});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_37: Arc<Vec<Tstrata_types_Value>>;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Arc<Vec<Big>>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_44: u64;
let mut t_45: u64;
v_37 = __f0;
t_38 = Big::S(0i64);
t_39 = __nm_bofu((((v_37.len() as u64)) as u128));
t_40 = k_std_array_range_b5e8a0dd_u(t_38, t_39);
t_41 = __nm_cat(a1, &*{"["});
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.model_core.tenant_rule_language.write_value");
let mut t_43: Big;
let mut t_47: Big;
let mut t_48: Tstrata_types_Value;
let mut t_49: Big;
let mut t_50: u8;
let mut r_51: Arc<String>;
let mut t_52: Arc<String>;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
t_47 = __nm_bofu((((v_37.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.write_value", &*{"array: out of bounds"});
} else {
}
t_48 = v_37[__nm_ix(((__nm_btos(t_43.clone())) as u64))].clone();
t_49 = Big::S(0i64);
t_50 = __nm_beq(t_43, t_49);
if (t_50) != 0 {
r_51 = __nm_t3776096e9733584b();
} else {
r_51 = __nm_t5903b5e6bc15b8ed();
}
t_52 = __nm_cat(t_42, &*{r_51});
t_42 = k_strata_kernel_model_core_tenant_rule_lan_f713735d_u(t_48, t_52);
t_44 = (t_44).wrapping_add(1u64);
}
r_53 = __nm_cat(t_42, &*{"]"});
}
_ => {
__nm_trap();
}
}
}
return r_53;
}

fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09, k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09__nm_init)) }

pub fn k_strata_kernel_model_core_tenant_rule_lan_f87ea597(mut a0: Arc<String>) -> i64 {
let mut t_0: Big;
t_0 = k_std_str_grapheme_count_2b5b6d92(a0);
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.model_core.tenant_rule_language.graphemes", &*{"i64 out of range"});
} else {
}
return ((__nm_btos(t_0)) as i64);
}

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Principal, mut a3: Tstd_Set_a4e5261e, mut a4: Tstd_Option_28e54c83) -> Tstrata_kernel_query_plan_Collector {
let mut r_2: Tstd_Set_284063f7;
let mut x_3: Tstd_Set_284063f7;
let mut t_4: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_5: Tstd_Set_284063f7;
let mut t_7: u64;
let mut t_8: u64;
let mut x_23: Tstd_Set_284063f7;
let mut r_54: Tstd_Set_284063f7;
let mut x_55: Tstd_Set_284063f7;
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_57: Tstd_Option_c840c1c2;
let mut r_67: Tstd_Set_284063f7;
let mut x_68: Tstd_Set_284063f7;
let mut t_69: Tstd_Set_434a496e;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_2 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Tstd_Set_284063f7;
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
let mut t_6: Tstrata_types_PolicyDef;
let mut r_12: u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_14: u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_16: Tstrata_types_Action;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut r_22: Tstd_Set_284063f7;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_10: Tstrata_types_ObjectTypeId;
v_10 = __f0;
r_12 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_10, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_12 = 1u8;
}
_ => {
r_12 = 0u8;
}
}
}
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_14 = k_std_set_has_4580e789_u(t_13, a3.clone(), t_6.f_1);
t_15 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_16 = __nm_cd8553772cad69445();
t_17 = k_std_set_has_996aac9e_u(t_15, t_6.f_3, t_16);
t_18 = ((t_14) & (t_17));
t_19 = ((r_12) & (t_18));
if (t_19) != 0 {
let mut r_21: Tstd_Set_284063f7;
{ let __nm_s = t_6.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_21 = t_5;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_20: Tstrata_types_Expr;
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
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_24: Tstrata_types_PrincipalId;
let mut t_27: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_28: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_29: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_30: Tstd_Set_284063f7;
let mut t_32: u64;
let mut t_33: u64;
v_24 = __f0;
t_27 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_28 = k_strata_kernel_scoped_of_8d431571_u(a0.clone(), v_24);
t_29 = k_std_array_filter_718768e5_u(t_27, t_28);
t_30 = x_23;
t_32 = 0u64;
t_33 = (t_29.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
let mut t_31: Tstrata_types_ScopedRole;
let mut x_35: Tstd_Set_284063f7;
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_37: Tstd_Set_284063f7;
let mut t_39: u64;
let mut t_40: u64;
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
let mut t_38: Tstrata_types_PolicyDef;
let mut r_44: u8;
let mut t_45: u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_47: Tstrata_types_Action;
let mut t_48: u8;
let mut t_49: u8;
let mut t_50: u8;
let mut r_53: Tstd_Set_284063f7;
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_36[__nm_ix(t_39)].clone();
{ let __nm_s = t_38.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_42: Tstrata_types_ObjectTypeId;
v_42 = __f0;
r_44 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_42, a1.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_44 = 1u8;
}
_ => {
r_44 = 0u8;
}
}
}
t_45 = k_strata_types_RoleId_eq_72a603d0_u(t_38.f_1, t_31.f_1.clone());
t_46 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_47 = __nm_cd8553772cad69445();
t_48 = k_std_set_has_996aac9e_u(t_46, t_38.f_3, t_47);
t_49 = ((t_45) & (t_48));
t_50 = ((r_44) & (t_49));
if (t_50) != 0 {
let mut r_52: Tstd_Set_284063f7;
{ let __nm_s = t_38.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_52 = t_37;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_51: Tstrata_types_Expr;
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
r_54 = x_23;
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
let mut v_58: Tstrata_types_ObjectTypeDef;
let mut t_59: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_60: Tstd_Set_284063f7;
let mut t_62: u64;
let mut t_63: u64;
v_58 = __f0;
t_59 = k_std_map_values_e3472a93(v_58.f_2);
t_60 = x_55;
t_62 = 0u64;
t_63 = (t_59.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.query_plan.Collector.new");
let mut t_61: Tstrata_types_FieldDef;
let mut r_66: Tstd_Set_284063f7;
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
let mut v_65: Tstrata_types_Expr;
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

pub fn k_strata_kernel_query_plan_Collector_new_006d22ae_u_l_25(mut cp_26: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_26);
}

pub fn k_strata_kernel_query_plan_Collector_note_83fba374_u(mut a0: Tstrata_kernel_query_plan_Collector, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Record) -> Tstrata_kernel_query_plan_Collector {
let mut t_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_c840c1c2;
let mut r_34: Tstrata_kernel_query_plan_Collector;
t_0 = a1.f_0.f_5;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, t_0.f_1, a2.f_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_34 = a0;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_3: Tstrata_types_ObjectTypeDef;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Tstd_Set_434a496e;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0;
t_4 = k_std_set_elements_d9bfcab4(a0.f_0.clone());
t_5 = a0.f_1;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Collector.note");
let mut t_6: Arc<String>;
let mut t_10: Tstrata_types_Result_b389dc1d;
let mut r_33: Tstd_Set_434a496e;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_6);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_11: Tstrata_types_FieldId;
let mut t_12: Tstrata_types_Value;
let mut r_31: Tstd_Set_434a496e;
v_11 = __f0;
t_12 = k_strata_kernel_state_Record_get_4ef205d7_u(a2.clone(), v_11.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_17: Tstrata_types_RecordId;
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_19: Tstd_Option_0e9265c3;
let mut r_29: Tstd_Set_434a496e;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_57f6cd71_u(t_18, v_3.f_2.clone(), v_11);
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_29 = t_5;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_20: Tstrata_types_FieldDef;
let mut t_21: Tstd_Option_7c596d00;
let mut r_28: Tstd_Set_434a496e;
v_20 = __f0;
t_21 = k_strata_kernel_types_FieldType_ref_target_01044950(v_20.f_2);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_28 = t_5;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_22: Tstd_Tuple3_80823475;
let mut r_27: Tstd_Set_434a496e;
v_22 = __f0;
if (v_22.f_2) != 0 {
r_27 = t_5;
} else {
let mut x_23: Tstrata_types_StateNeed;
let mut t_24: u8;
let mut r_26: Tstd_Set_434a496e;
x_23 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_22.f_0, v_17)) };
t_24 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a1.f_1.clone(), x_23.clone());
if (t_24) != 0 {
r_26 = t_5;
} else {
let mut t_25: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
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
_ => {
r_31 = t_5;
}
}
}
r_33 = r_31;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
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

pub fn k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(mut a0: u8) -> Big {
return Big::S(16i64);
}

pub fn k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(mut a0: u8) -> u32 {
let mut t_0: u32;
t_0 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
return (8u32).wrapping_mul(t_0);
}

pub fn k_strata_kernel_query_plan_Operand_eq_96c2e664(mut a0: Tstrata_kernel_query_plan_Operand) -> Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_query_plan_Operand| -> u8 { k_strata_kernel_query_plan_Operand_eq_96c2e664_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_Operand) -> u8>) };
}

pub fn k_strata_kernel_query_plan_Operand_eq_96c2e664_l_0(mut cp_1: Tstrata_kernel_query_plan_Operand, mut a0: Tstrata_kernel_query_plan_Operand) -> u8 {
return k_strata_kernel_query_plan_Operand_eq_96c2e664_u(cp_1, a0);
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

pub fn k_strata_kernel_query_plan_Reader_absorb_72f586a4_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Result_c4a3b3f7, mut a3: Arc<dyn Fn(u8) -> u8>) -> Tstd_Tuple2_ce3ae208 {
let mut r_43: Tstd_Tuple2_ce3ae208;
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_43 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
let mut v_0: Tstrata_kernel_query_plan_Collector;
let mut r_42: Tstd_Tuple2_ce3ae208;
v_0 = __f0.clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
r_42 = Tstd_Tuple2_ce3ae208 { f_0: a2, f_1: a0 };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_2: Tstrata_types_DomainError;
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: u8;
let mut r_34: u8;
let mut t_35: u8;
let mut r_41: Tstd_Tuple2_ce3ae208;
v_2 = __f0.clone();
t_3 = __nm_c565af3e4c61071da();
t_4 = k_strata_types_ErrorKind_eq_2f326402_u(v_2.f_0, t_3);
{ let __nm_s = v_2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_5: Tstrata_types_StateNeed;
let mut r_33: u8;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
r_33 = 1u8;
}
_ => {
r_33 = 0u8;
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
let mut t_36: u8;
let mut t_37: Tstrata_types_Result_c4a3b3f7;
let mut t_38: Tstrata_kernel_query_plan_Collector;
let mut t_39: Tstd_Option_ff2f1b3a;
let mut t_40: Tstrata_kernel_query_plan_Reader;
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
let mut r_43: Tstd_Tuple2_f9962bfe;
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_43 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
let mut v_0: Tstrata_kernel_query_plan_Collector;
let mut r_42: Tstd_Tuple2_f9962bfe;
v_0 = __f0.clone();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
r_42 = Tstd_Tuple2_f9962bfe { f_0: a2, f_1: a0 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_2: Tstrata_types_DomainError;
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: u8;
let mut r_34: u8;
let mut t_35: u8;
let mut r_41: Tstd_Tuple2_f9962bfe;
v_2 = __f0.clone();
t_3 = __nm_c565af3e4c61071da();
t_4 = k_strata_types_ErrorKind_eq_2f326402_u(v_2.f_0, t_3);
{ let __nm_s = v_2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_5: Tstrata_types_StateNeed;
let mut r_33: u8;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
r_33 = 1u8;
}
_ => {
r_33 = 0u8;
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
let mut t_36: Tstrata_types_Record;
let mut t_37: Tstrata_types_Result_41d419d2;
let mut t_38: Tstrata_kernel_query_plan_Collector;
let mut t_39: Tstd_Option_ff2f1b3a;
let mut t_40: Tstrata_kernel_query_plan_Reader;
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
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstd_Option_7793767e;
let mut t_2: u32;
let mut t_3: u32;
let mut t_4: Tstrata_types_StateNeed;
let mut t_5: Tstrata_types_Result_ead41353;
let mut r_21: Tstrata_types_Result_ead41353;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a3)) };
t_1 = __nm_c630012048abeb1e2();
t_2 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_3 = (t_2).wrapping_add(1u32);
t_4 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C7(a1, a2, t_0, __nm_t6bb5503a21e16070(), 0u8, t_1, t_3)) };
t_5 = k_strata_kernel_query_plan_fetch_c93eca5f_u(a0.f_0, t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_6: Arc<Vec<Tstrata_types_Record>>;
let mut t_7: u32;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_19: Tstrata_types_Result_ead41353;
v_6 = __f0;
t_7 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_8 = __nm_bofu(((t_7) as u128));
t_9 = __nm_bofu((((v_6.len() as u64)) as u128));
t_10 = __nm_blt(t_8, t_9);
if (t_10) != 0 {
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: u32;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_DomainError;
t_11 = __nm_cbc40585e8246c5b5();
t_12 = k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(0u8);
t_13 = __nm_bofu(((t_12) as u128));
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(__nm_t0564d40907a81a20(), &*{t_14});
t_16 = __nm_cat(__nm_t4f5409aadd269e7c(), &*{a4});
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, t_17);
r_19 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_18)) };
} else {
r_19 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_6)) };
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_20: Tstrata_types_DomainError;
v_20 = __f0;
r_21 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_TreeDef, mut a3: Tstd_Option_05b8896e, mut a4: u32) -> Tstd_Tuple2_17d1bb08 {
let mut r_8: Tstrata_types_Result_48a6c641;
let mut r_125: Tstd_Tuple2_17d1bb08;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
r_8 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017();
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_0: Tstrata_types_PageCursor;
let mut r_7: Tstrata_types_Result_48a6c641;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut v_3: u32;
let mut t_4: Big;
v_3 = __f0;
t_4 = __nm_bofu(((v_3) as u128));
r_7 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C0(t_4)) };
}
_ => {
let mut t_2: Tstrata_types_DomainError;
t_2 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
r_7 = Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C1(t_2)) };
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
let mut v_9: Big;
v_9 = __f0;
r_125 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_o0(a0, a2, a1, a4, v_9);
}
__nm_Tstrata_types_Result_48a6c641::C1(__f0) => {
let mut v_123: Tstrata_types_DomainError;
let mut t_124: Tstrata_types_Result_05a9ac21;
v_123 = __f0;
t_124 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_123)) };
r_125 = Tstd_Tuple2_17d1bb08 { f_0: t_124, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_125;
}

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c__nm_init() -> Tstrata_types_Result_05a9ac21 {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
let mut t_1: Arc<Vec<u32>>;
let mut t_2: Tstd_Option_05b8896e;
let mut t_3: Tstd_Tuple3_e033cffc;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = Arc::new(Vec::<u32>::new());
t_2 = __nm_c4c7638dc76247297();
t_3 = Tstd_Tuple3_e033cffc { f_0: t_0, f_1: t_1, f_2: t_2 };
return Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_3)) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c() -> Tstrata_types_Result_05a9ac21 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c, k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c__nm_init)) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1__nm_init() -> Tstrata_types_Result_7c8f0d18 {
let mut t_0: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_94ed71ff>::new());
return Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1() -> Tstrata_types_Result_7c8f0d18 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1, k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1__nm_init)) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017__nm_init() -> Tstrata_types_Result_48a6c641 {
let mut t_0: Big;
t_0 = Big::S(0i64);
return Tstrata_types_Result_48a6c641 { v: Arc::new(__nm_Tstrata_types_Result_48a6c641::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017() -> Tstrata_types_Result_48a6c641 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017, k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017__nm_init)) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12__nm_init() -> Arc<Vec<Tstrata_types_RecordId>> {
return Arc::new(Vec::<Tstrata_types_RecordId>::new());
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12() -> Arc<Vec<Tstrata_types_RecordId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12, k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12__nm_init)) }

fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec__nm_init() -> Arc<Vec<Tstd_Tuple2_94ed71ff>> {
return Arc::new(Vec::<Tstd_Tuple2_94ed71ff>::new());
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec() -> Arc<Vec<Tstd_Tuple2_94ed71ff>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec, k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec__nm_init)) }

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_74(mut a0: Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record {
return a0.f_0;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_81(mut a0: Tstd_Tuple2_94ed71ff) -> u32 {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_o0(mut a0: Tstrata_kernel_query_plan_Reader, mut a2: Tstrata_types_TreeDef, mut a1: Tstrata_types_QueryDef, mut a4: u32, mut v_9: Big) -> Tstd_Tuple2_17d1bb08 {
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_c822ccc5;
let mut r_122: Tstd_Tuple2_17d1bb08;
let mut r_125: Tstd_Tuple2_17d1bb08;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_ede6dc89_u(t_10, a0.f_3.clone(), a2.f_1.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_12: Tstrata_types_Result_05a9ac21;
t_12 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_122 = Tstd_Tuple2_17d1bb08 { f_0: t_12, f_1: a0 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_13: Tstrata_types_Value;
let mut r_121: Tstd_Tuple2_17d1bb08;
v_13 = __f0;
{ let __nm_s = v_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
let mut t_14: Tstrata_types_Result_05a9ac21;
t_14 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_121 = Tstd_Tuple2_17d1bb08 { f_0: t_14, f_1: a0 };
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_47: Tstrata_types_RecordId;
let mut t_48: Tstrata_types_Result_b389dc1d;
let mut r_112: Tstd_Tuple2_17d1bb08;
v_47 = __f0.clone();
t_48 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2.f_0.clone());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_49: Tstrata_types_FieldId;
let mut t_50: Tstrata_types_Result_0fb4ac60;
let mut r_106: Tstd_Tuple2_17d1bb08;
v_49 = __f0;
t_50 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.f_0.clone(), a1.f_1.clone(), v_47.clone());
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_51: Tstd_Option_f8e46209;
let mut r_103: Tstd_Tuple2_17d1bb08;
v_51 = __f0;
{ let __nm_s = v_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_52: Tstrata_types_Result_05a9ac21;
t_52 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_103 = Tstd_Tuple2_17d1bb08 { f_0: t_52, f_1: a0 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_53: Tstrata_types_Record;
let mut t_54: Tstd_Tuple2_ce3ae208;
let mut r_102: Tstd_Tuple2_17d1bb08;
v_53 = __f0;
t_54 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(a0, v_53);
{ let __nm_s = t_54.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_55: u8;
let mut r_99: Tstd_Tuple2_17d1bb08;
v_55 = __f0;
if (v_55) != 0 {
let mut t_56: u8;
let mut r_64: Tstd_Tuple2_59943b88;
let mut r_97: Tstd_Tuple2_17d1bb08;
t_56 = (((a2.f_2.clone()) == (0u32)) as u8);
if (t_56) != 0 {
let mut t_57: Tstrata_types_Result_7c8f0d18;
t_57 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1();
r_64 = Tstd_Tuple2_59943b88 { f_0: t_57, f_1: t_54.f_1 };
} else {
let mut t_58: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_59: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_60: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_61: Tstd_Set_bfa29576;
let mut t_62: Tstd_Set_bfa29576;
let mut t_63: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
t_58 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12();
t_59 = { let mut __t = t_58; let __v = v_47.clone(); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut __t, __v); __t };
t_60 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_61 = k_std_set_empty_dda9c184();
t_62 = k_std_set_insert_52a42234_u(t_60, t_61, v_47);
t_63 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec();
r_64 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(v_49, a2.f_2, a2.f_0, a1.f_2, a1.f_1, 1u32, t_59, t_62, t_63, t_54.f_1);
}
{ let __nm_s = r_64.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7c8f0d18::C0(__f0) => {
let mut v_65: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
let mut x_66: Big;
let mut t_67: Big;
let mut t_68: Big;
let mut x_69: Big;
let mut x_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut x_73: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
let mut t_75: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>;
let mut t_76: Arc<Vec<Tstrata_types_Record>>;
let mut t_77: u64;
let mut t_78: u64;
let mut x_80: Arc<Vec<Tstrata_types_Record>>;
let mut t_82: Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>;
let mut t_83: Arc<Vec<u32>>;
let mut t_84: u64;
let mut t_85: u64;
let mut x_87: Arc<Vec<u32>>;
let mut t_88: u8;
let mut r_91: Tstd_Option_05b8896e;
let mut x_92: Tstd_Option_05b8896e;
let mut t_93: Tstd_Tuple3_e033cffc;
let mut t_94: Tstrata_types_Result_05a9ac21;
v_65 = __f0;
x_66 = __nm_bofu((((v_65.len() as u64)) as u128));
t_67 = __nm_bofu(((a4) as u128));
t_68 = __nm_badd(v_9.clone(), t_67);
x_69 = k_std_int_min_dc475d91_u(x_66.clone(), t_68);
x_70 = k_std_int_min_dc475d91_u(v_9, x_66.clone());
t_71 = __nm_bsub(x_69.clone(), x_70.clone());
t_72 = __nm_bofu((((v_65.len() as u64)) as u128));
if (((__nm_blt(x_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), x_70.clone())) | (__nm_blt(__nm_bsub(t_72.clone(), x_70.clone()), t_71.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*{"array: out of bounds"});
} else {
}
x_73 = __nm_arr_slice("strata.kernel.query_plan.Reader.descendants", v_65, ((__nm_btos(x_70)) as u64), ((__nm_btos(t_71)) as u64));
t_75 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> Tstrata_types_Record { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_74(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> Tstrata_types_Record>) };
t_76 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_77 = 0u64;
t_78 = (x_73.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
{ let __v = (&*(t_75.clone()))(x_73[__nm_ix(t_77)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_76, __v); }
t_77 = (t_77).wrapping_add(1u64);
}
x_80 = t_76;
t_82 = { (Arc::new(move |_a0: Tstd_Tuple2_94ed71ff| -> u32 { k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_l_81(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_94ed71ff) -> u32>) };
t_83 = Arc::new(Vec::<u32>::new());
t_84 = 0u64;
t_85 = (x_73.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants");
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
{ let __v = (&*(t_82.clone()))(x_73[__nm_ix(t_84)].clone()); __nm_push("strata.kernel.query_plan.Reader.descendants", &mut t_83, __v); }
t_84 = (t_84).wrapping_add(1u64);
}
x_87 = t_83;
t_88 = __nm_blt(x_69.clone(), x_66);
if (t_88) != 0 {
let mut t_89: u32;
let mut t_90: Tstrata_types_PageCursor;
if (((__nm_blt(x_69.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_69.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.descendants", &*{"u32 out of range"});
} else {
}
t_89 = ((__nm_btos(x_69)) as u32);
t_90 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_89)) };
r_91 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_90)) };
} else {
r_91 = __nm_c4c7638dc76247297();
}
x_92 = r_91;
t_93 = Tstd_Tuple3_e033cffc { f_0: x_80, f_1: x_87, f_2: x_92 };
t_94 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C0(t_93)) };
r_97 = Tstd_Tuple2_17d1bb08 { f_0: t_94, f_1: r_64.f_1 };
}
__nm_Tstrata_types_Result_7c8f0d18::C1(__f0) => {
let mut v_95: Tstrata_types_DomainError;
let mut t_96: Tstrata_types_Result_05a9ac21;
v_95 = __f0;
t_96 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_95)) };
r_97 = Tstd_Tuple2_17d1bb08 { f_0: t_96, f_1: r_64.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
} else {
let mut t_98: Tstrata_types_Result_05a9ac21;
t_98 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c();
r_99 = Tstd_Tuple2_17d1bb08 { f_0: t_98, f_1: t_54.f_1 };
}
r_102 = r_99;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_100: Tstrata_types_DomainError;
let mut t_101: Tstrata_types_Result_05a9ac21;
v_100 = __f0;
t_101 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_100)) };
r_102 = Tstd_Tuple2_17d1bb08 { f_0: t_101, f_1: t_54.f_1 };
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
r_106 = r_103;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_104: Tstrata_types_DomainError;
let mut t_105: Tstrata_types_Result_05a9ac21;
v_104 = __f0;
t_105 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(v_104)) };
r_106 = Tstd_Tuple2_17d1bb08 { f_0: t_105, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_106;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_107: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_108: Tstrata_types_ErrorKind;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_DomainError;
let mut t_111: Tstrata_types_Result_05a9ac21;
v_107 = __f0;
t_108 = __nm_cbc40585e8246c5b5();
t_109 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_107);
t_110 = k_strata_kernel_intent_DomainError_new_996df661_u(t_108, t_109);
t_111 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_110)) };
r_112 = Tstd_Tuple2_17d1bb08 { f_0: t_111, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_112;
}
_ => {
let mut t_16: Tstrata_types_ErrorKind;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
let mut t_22: Tstrata_types_Result_05a9ac21;
t_16 = __nm_cbc40585e8246c5b5();
t_17 = k_strata_kernel_debug_types_Value_e585e563(v_13);
t_18 = __nm_cat(__nm_t58c8a9722fc546a8(), &*{t_17});
t_19 = __nm_cat(a2.f_1, &*{t_18});
t_20 = __nm_cat(__nm_tafe937620bd1256f(), &*{t_19});
t_21 = k_strata_kernel_intent_DomainError_new_996df661_u(t_16, t_20);
t_22 = Tstrata_types_Result_05a9ac21 { v: Arc::new(__nm_Tstrata_types_Result_05a9ac21::C1(t_21)) };
r_121 = Tstd_Tuple2_17d1bb08 { f_0: t_22, f_1: a0 };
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
r_125 = r_122;
return r_125;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u(mut a0: Tstrata_types_FieldId, mut a1: u32, mut a2: Arc<String>, mut a3: Tstd_Option_28e54c83, mut a4: Tstrata_types_ObjectTypeId, mut a5: u32, mut a6: Arc<Vec<Tstrata_types_RecordId>>, mut a7: Tstd_Set_bfa29576, mut a8: Arc<Vec<Tstd_Tuple2_94ed71ff>>, mut a9: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_59943b88 {
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
let mut t_0: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_1: Tstd_Tuple3_1269ca4c;
let mut t_2: Tstrata_types_Result_9e232d0a;
let mut t_3: Tstd_Tuple2_0c6e025a;
let mut t_4: Tstd_Tuple2_0c6e025a;
let mut t_6: u64;
let mut t_7: u64;
let mut r_122: Tstd_Tuple2_59943b88;
t_0 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7();
t_1 = Tstd_Tuple3_1269ca4c { f_0: a7, f_1: a8, f_2: t_0 };
t_2 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_1)) };
t_3 = Tstd_Tuple2_0c6e025a { f_0: t_2, f_1: a9 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (a6.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
let mut t_5: Tstrata_types_RecordId;
let mut r_61: Tstd_Tuple2_0c6e025a;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a6[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
r_61 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_o0(t_4, a4.clone(), a0.clone(), t_5, a2.clone(), a3.clone(), a5);
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
r_61 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_61;
t_6 = (t_6).wrapping_add(1u64);
}
{ let __nm_s = t_4.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
let mut v_62: Tstd_Tuple3_1269ca4c;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: u8;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: u8;
let mut t_69: u8;
let mut r_119: Tstd_Tuple2_59943b88;
v_62 = __f0.clone();
t_63 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_64 = __nm_bofu((((v_62.f_1.len() as u64)) as u128));
t_65 = __nm_blt(t_63, t_64);
t_66 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_67 = k_std_set_size_df07b284(v_62.f_0.clone());
t_68 = __nm_blt(t_66, t_67);
t_69 = ((t_65) | (t_68));
if (t_69) != 0 {
let mut t_70: Tstrata_types_ErrorKind;
let mut t_71: Big;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_types_DomainError;
let mut t_76: Tstrata_types_Result_7c8f0d18;
t_70 = __nm_cbc40585e8246c5b5();
t_71 = k_strata_kernel_limits_MAX_TREE_NODES_e851182a(0u8);
t_72 = __nm_bdec(t_71);
t_73 = __nm_cat(t_72, &*{" records"});
t_74 = __nm_cat(__nm_t144efb3e57b7f4b1(), &*{t_73});
t_75 = k_strata_kernel_intent_DomainError_new_996df661_u(t_70, t_74);
t_76 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(t_75)) };
r_119 = Tstd_Tuple2_59943b88 { f_0: t_76, f_1: t_4.f_1 };
} else {
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: u8;
let mut r_118: Tstd_Tuple2_59943b88;
t_77 = __nm_bofu((((v_62.f_2.len() as u64)) as u128));
t_78 = Big::S(0i64);
t_79 = __nm_beq(t_77, t_78);
if (t_79) != 0 {
let mut t_80: Tstrata_types_Result_7c8f0d18;
t_80 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(v_62.f_1)) };
r_118 = Tstd_Tuple2_59943b88 { f_0: t_80, f_1: t_4.f_1 };
} else {
let mut t_81: u8;
let mut r_117: Tstd_Tuple2_59943b88;
t_81 = (((a5) == (a1)) as u8);
if (t_81) != 0 {
r_117 = k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_o1(v_62, t_4, a4, a0, a2, a1);
} else {
let mut t_116: u32;
let mut tcp_a0: Tstrata_types_FieldId;
let mut tcp_a1: u32;
let mut tcp_a2: Arc<String>;
let mut tcp_a3: Tstd_Option_28e54c83;
let mut tcp_a4: Tstrata_types_ObjectTypeId;
let mut tcp_a5: u32;
let mut tcp_a6: Arc<Vec<Tstrata_types_RecordId>>;
let mut tcp_a7: Tstd_Set_bfa29576;
let mut tcp_a8: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
let mut tcp_a9: Tstrata_kernel_query_plan_Reader;
t_116 = (a5).wrapping_add(1u32);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_116;
tcp_a6 = v_62.f_2;
tcp_a7 = v_62.f_0;
tcp_a8 = v_62.f_1;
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
r_118 = r_117;
}
r_119 = r_118;
}
r_122 = r_119;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
let mut v_120: Tstrata_types_DomainError;
let mut t_121: Tstrata_types_Result_7c8f0d18;
v_120 = __f0.clone();
t_121 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_120)) };
r_122 = Tstd_Tuple2_59943b88 { f_0: t_121, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_122;
}
}

fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7__nm_init() -> Arc<Vec<Tstrata_types_RecordId>> {
return Arc::new(Vec::<Tstrata_types_RecordId>::new());
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7() -> Arc<Vec<Tstrata_types_RecordId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7, k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7__nm_init)) }

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_o0(mut t_4: Tstd_Tuple2_0c6e025a, mut a4: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId, mut t_5: Tstrata_types_RecordId, mut a2: Arc<String>, mut a3: Tstd_Option_28e54c83, mut a5: u32) -> Tstd_Tuple2_0c6e025a {
let mut t_10: Tstrata_types_Result_ead41353;
let mut r_59: Tstd_Tuple2_0c6e025a;
let mut r_61: Tstd_Tuple2_0c6e025a;
t_10 = k_strata_kernel_query_plan_Reader_children_5096d487_u(t_4.f_1.clone(), a4, a0, t_5, a2.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Record>>;
let mut t_12: Tstd_Tuple2_0c6e025a;
let mut t_14: u64;
let mut t_15: u64;
v_11 = __f0;
t_12 = t_4;
t_14 = 0u64;
t_15 = (v_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
let mut t_13: Tstrata_types_Record;
let mut r_56: Tstd_Tuple2_0c6e025a;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_11[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
let mut v_17: Tstd_Tuple3_1269ca4c;
let mut t_18: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_19: u8;
let mut r_54: Tstd_Tuple2_0c6e025a;
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_19 = k_std_set_has_4921f2be_u(t_18, v_17.f_0.clone(), t_13.f_0.clone());
if (t_19) != 0 {
let mut t_20: Tstrata_types_ErrorKind;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_DomainError;
let mut t_24: Tstrata_types_Result_9e232d0a;
t_20 = __nm_cbc40585e8246c5b5();
t_21 = __nm_cat(a2.clone(), &*{" form a cycle"});
t_22 = __nm_cat(__nm_t14d884f2d85b50b6(), &*{t_21});
t_23 = k_strata_kernel_intent_DomainError_new_996df661_u(t_20, t_22);
t_24 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(t_23)) };
r_54 = Tstd_Tuple2_0c6e025a { f_0: t_24, f_1: t_12.f_1 };
} else {
let mut t_25: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut x_26: Tstd_Set_bfa29576;
let mut t_27: Tstd_Tuple2_ce3ae208;
let mut r_53: Tstd_Tuple2_0c6e025a;
t_25 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_26 = k_std_set_insert_52a42234_u(t_25, v_17.f_0, t_13.f_0.clone());
t_27 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_12.f_1, t_13.clone());
{ let __nm_s = t_27.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_28: u8;
let mut r_50: Tstd_Tuple2_0c6e025a;
v_28 = __f0;
if (v_28) != 0 {
let mut t_29: Tstd_Tuple2_ce3ae208;
let mut r_47: Tstd_Tuple2_0c6e025a;
t_29 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(t_27.f_1, a3.clone(), t_13.clone());
{ let __nm_s = t_29.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_30: u8;
let mut r_44: Tstd_Tuple2_0c6e025a;
v_30 = __f0;
if (v_30) != 0 {
let mut t_31: Tstd_Tuple2_f9962bfe;
let mut r_40: Tstd_Tuple2_0c6e025a;
t_31 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_29.f_1, t_13.clone());
{ let __nm_s = t_31.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_32: Tstrata_types_Record;
let mut t_33: Tstd_Tuple2_94ed71ff;
let mut t_34: Arc<Vec<Tstd_Tuple2_94ed71ff>>;
let mut t_35: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_36: Tstd_Tuple3_1269ca4c;
let mut t_37: Tstrata_types_Result_9e232d0a;
v_32 = __f0;
t_33 = Tstd_Tuple2_94ed71ff { f_0: v_32, f_1: a5 };
t_34 = { let mut __t = v_17.f_1; let __v = t_33; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_35 = { let mut __t = v_17.f_2; let __v = t_13.f_0; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_36 = Tstd_Tuple3_1269ca4c { f_0: x_26, f_1: t_34, f_2: t_35 };
t_37 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_36)) };
r_40 = Tstd_Tuple2_0c6e025a { f_0: t_37, f_1: t_31.f_1 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_38: Tstrata_types_DomainError;
let mut t_39: Tstrata_types_Result_9e232d0a;
v_38 = __f0;
t_39 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_38)) };
r_40 = Tstd_Tuple2_0c6e025a { f_0: t_39, f_1: t_31.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_40;
} else {
let mut t_41: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_42: Tstd_Tuple3_1269ca4c;
let mut t_43: Tstrata_types_Result_9e232d0a;
t_41 = { let mut __t = v_17.f_2; let __v = t_13.f_0; __nm_push("strata.kernel.query_plan.Reader.descendants/loop0", &mut __t, __v); __t };
t_42 = Tstd_Tuple3_1269ca4c { f_0: x_26, f_1: v_17.f_1, f_2: t_41 };
t_43 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_42)) };
r_44 = Tstd_Tuple2_0c6e025a { f_0: t_43, f_1: t_29.f_1 };
}
r_47 = r_44;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_45: Tstrata_types_DomainError;
let mut t_46: Tstrata_types_Result_9e232d0a;
v_45 = __f0;
t_46 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_45)) };
r_47 = Tstd_Tuple2_0c6e025a { f_0: t_46, f_1: t_29.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_47;
} else {
let mut t_48: Tstd_Tuple3_1269ca4c;
let mut t_49: Tstrata_types_Result_9e232d0a;
t_48 = Tstd_Tuple3_1269ca4c { f_0: x_26, f_1: v_17.f_1, f_2: v_17.f_2 };
t_49 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_48)) };
r_50 = Tstd_Tuple2_0c6e025a { f_0: t_49, f_1: t_27.f_1 };
}
r_53 = r_50;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_51: Tstrata_types_DomainError;
let mut t_52: Tstrata_types_Result_9e232d0a;
v_51 = __f0;
t_52 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_51)) };
r_53 = Tstd_Tuple2_0c6e025a { f_0: t_52, f_1: t_27.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
r_56 = t_12;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_56;
t_14 = (t_14).wrapping_add(1u64);
}
r_59 = t_12;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_57: Tstrata_types_DomainError;
let mut t_58: Tstrata_types_Result_9e232d0a;
v_57 = __f0;
t_58 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_57)) };
r_59 = Tstd_Tuple2_0c6e025a { f_0: t_58, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_59;
return r_61;
}

pub fn k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_o1(mut v_62: Tstd_Tuple3_1269ca4c, mut t_4: Tstd_Tuple2_0c6e025a, mut a4: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId, mut a2: Arc<String>, mut a1: u32) -> Tstd_Tuple2_59943b88 {
let mut t_82: Tstd_Tuple3_1269ca4c;
let mut t_83: Tstrata_types_Result_9e232d0a;
let mut t_84: Tstd_Tuple2_0c6e025a;
let mut t_85: Tstd_Tuple2_0c6e025a;
let mut t_87: u64;
let mut t_88: u64;
let mut r_115: Tstd_Tuple2_59943b88;
let mut r_117: Tstd_Tuple2_59943b88;
t_82 = Tstd_Tuple3_1269ca4c { f_0: v_62.f_0, f_1: v_62.f_1.clone(), f_2: v_62.f_2.clone() };
t_83 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C0(t_82)) };
t_84 = Tstd_Tuple2_0c6e025a { f_0: t_83, f_1: t_4.f_1 };
t_85 = t_84;
t_87 = 0u64;
t_88 = (v_62.f_2.len() as u64);
'l_L_89: loop {
__nm_tick("strata.kernel.query_plan.Reader.descendants/loop0");
let mut t_86: Tstrata_types_RecordId;
let mut r_110: Tstd_Tuple2_0c6e025a;
if ((((t_87) >= (t_88)) as u8)) != 0 {
break 'l_L_89;
} else {
}
t_86 = v_62.f_2[__nm_ix(t_87)].clone();
{ let __nm_s = t_85.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
let mut t_91: Tstrata_types_Result_ead41353;
let mut r_108: Tstd_Tuple2_0c6e025a;
t_91 = k_strata_kernel_query_plan_Reader_children_5096d487_u(t_85.f_1.clone(), a4.clone(), a0.clone(), t_86, a2.clone());
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_92: Arc<Vec<Tstrata_types_Record>>;
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: u8;
let mut r_105: Tstd_Tuple2_0c6e025a;
v_92 = __f0;
t_93 = __nm_bofu(((({v_92}.len() as u64)) as u128));
t_94 = Big::S(0i64);
t_95 = __nm_beq(t_93, t_94);
if (t_95) != 0 {
r_105 = t_85;
} else {
let mut t_96: Tstrata_types_ErrorKind;
let mut t_97: Big;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_types_DomainError;
let mut t_104: Tstrata_types_Result_9e232d0a;
t_96 = __nm_cbc40585e8246c5b5();
t_97 = __nm_bofu(((a1) as u128));
t_98 = __nm_bdec(t_97);
t_99 = __nm_cat(t_98, &*{" levels"});
t_100 = __nm_cat(__nm_t0b5c76170b30dd0a(), &*{t_99});
t_101 = __nm_cat(a2.clone(), &*{t_100});
t_102 = __nm_cat(__nm_t21ff3a8b81f5b0ab(), &*{t_101});
t_103 = k_strata_kernel_intent_DomainError_new_996df661_u(t_96, t_102);
t_104 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(t_103)) };
r_105 = Tstd_Tuple2_0c6e025a { f_0: t_104, f_1: t_85.f_1 };
}
r_108 = r_105;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_106: Tstrata_types_DomainError;
let mut t_107: Tstrata_types_Result_9e232d0a;
v_106 = __f0;
t_107 = Tstrata_types_Result_9e232d0a { v: Arc::new(__nm_Tstrata_types_Result_9e232d0a::C1(v_106)) };
r_108 = Tstd_Tuple2_0c6e025a { f_0: t_107, f_1: t_85.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
r_110 = t_85;
}
_ => {
__nm_trap();
}
}
}
t_85 = r_110;
t_87 = (t_87).wrapping_add(1u64);
}
{ let __nm_s = t_85.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9e232d0a::C0(__f0) => {
let mut t_112: Tstrata_types_Result_7c8f0d18;
t_112 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C0(v_62.f_1)) };
r_115 = Tstd_Tuple2_59943b88 { f_0: t_112, f_1: t_85.f_1 };
}
__nm_Tstrata_types_Result_9e232d0a::C1(__f0) => {
let mut v_113: Tstrata_types_DomainError;
let mut t_114: Tstrata_types_Result_7c8f0d18;
v_113 = __f0;
t_114 = Tstrata_types_Result_7c8f0d18 { v: Arc::new(__nm_Tstrata_types_Result_7c8f0d18::C1(v_113)) };
r_115 = Tstd_Tuple2_59943b88 { f_0: t_114, f_1: t_85.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
return r_117;
}

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstd_Option_28e54c83, mut a2: Tstrata_types_Record) -> Tstrata_types_Result_c4a3b3f7 {
let mut x_0: Tstrata_types_Timestamp;
let mut x_1: Tstrata_types_Principal;
let mut r_20: Tstrata_types_Result_c4a3b3f7;
x_0 = a0.f_1.f_3.clone();
x_1 = a0.f_1.f_1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_20 = k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut t_3: Tstd_Option_f8e46209;
let mut t_4: Tstd_Option_f8e46209;
let mut t_5: Tstd_Option_f8e46209;
let mut t_6: Tstd_Option_af2ab5ca;
let mut x_7: Tstrata_kernel_expr_Env;
let mut t_8: Tstrata_types_Result_f9bc265d;
let mut r_19: Tstrata_types_Result_c4a3b3f7;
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
let mut v_9: u8;
v_9 = __f0;
r_19 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_9)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_10: Tstrata_types_EvalError;
let mut t_11: Tstd_Option_6699705b;
let mut r_18: Tstrata_types_Result_c4a3b3f7;
v_10 = __f0;
t_11 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_2, x_7);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_12: Arc<String>;
let mut t_13: u8;
let mut r_16: Tstrata_types_Result_c4a3b3f7;
t_12 = k_strata_kernel_expr_ANCESTOR_REFUSAL_9c3f75b1(0u8);
t_13 = k_std_str_starts_with_27c40306_u(v_10.f_0.clone(), t_12);
if (t_13) != 0 {
let mut t_14: Tstrata_types_ErrorKind;
let mut t_15: Tstrata_types_DomainError;
t_14 = __nm_cbc40585e8246c5b5();
t_15 = k_strata_kernel_intent_DomainError_new_996df661_u(t_14, v_10.f_0);
r_16 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_15)) };
} else {
r_16 = k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae();
}
r_18 = r_16;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_17: Tstrata_types_DomainError;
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

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04, k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04__nm_init)) }

fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae, k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae__nm_init)) }

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a4: Arc<Vec<Tstd_Tuple2_eb5678cb>>, mut a5: Tstrata_kernel_query_plan_Start, mut a6: u32) -> Tstd_Tuple2_00b809ce {
let mut t_5: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream>;
let mut t_6: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
let mut t_7: u64;
let mut t_8: u64;
let mut t_10: Arc<Vec<Tstrata_types_Record>>;
let mut t_11: Big;
let mut t_12: u32;
let mut t_13: Tstd_Option_7793767e;
let mut t_14: Tstd_Option_7793767e;
let mut t_15: Tstd_Option_7793767e;
let mut t_16: Tstd_Tuple6_f3d756e4;
let mut t_17: Tstd_Tuple2_e26fc650;
let mut r_140: Tstd_Tuple2_00b809ce;
t_5 = { let __c0 = a5.clone(); (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_kernel_query_plan_Stream { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream>) };
t_6 = Arc::new(Vec::<Tstrata_kernel_query_plan_Stream>::new());
t_7 = 0u64;
t_8 = (a4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(a4[__nm_ix(t_7)].clone()); __nm_push("strata.kernel.query_plan.Reader.index", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
t_10 = k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1();
t_11 = Big::S(0i64);
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_11.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index", &*{"u32 out of range"});
} else {
}
t_12 = ((__nm_btos(t_11)) as u32);
t_13 = __nm_c630012048abeb1e2();
t_14 = __nm_c630012048abeb1e2();
t_15 = __nm_c630012048abeb1e2();
t_16 = Tstd_Tuple6_f3d756e4 { f_0: t_6, f_1: t_10, f_2: t_12, f_3: t_13, f_4: t_14, f_5: t_15 };
t_17 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u(a6, a3.clone(), a1.clone(), t_16, a0);
{ let __nm_s = t_17.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_819c7092::C0(__f0) => {
let mut v_18: Tstd_Tuple2_5333032e;
v_18 = __f0.clone();
r_140 = k_strata_kernel_query_plan_Reader_index_26451b77_u_o0(v_18, t_17, a3, a1, a2, a5, a6);
}
__nm_Tstrata_types_Result_819c7092::C1(__f0) => {
let mut v_138: Tstrata_types_DomainError;
let mut t_139: Tstrata_types_Result_b82adcc2;
v_138 = __f0.clone();
t_139 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(v_138)) };
r_140 = Tstd_Tuple2_00b809ce { f_0: t_139, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_140;
}

fn k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1() -> Arc<Vec<Tstrata_types_Record>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1, k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1__nm_init)) }

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_0(mut cp_1: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_kernel_query_plan_Stream {
let mut t_2: Tstd_Option_7793767e;
let mut t_3: Arc<Vec<Tstrata_types_Record>>;
let mut t_4: Big;
t_2 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_1, a0.f_0.clone());
t_3 = k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1();
t_4 = Big::S(0i64);
return Tstrata_kernel_query_plan_Stream { f_0: a0.f_0, f_1: a0.f_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: 0u8 };
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_123(mut cp_124: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut r_128: Tstrata_types_PageCursor;
{ let __nm_s = cp_124.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_128 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
_ => {
r_128 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
}
}
return r_128;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_43(mut cp_44: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut r_48: Tstrata_types_PageCursor;
{ let __nm_s = cp_44.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_48 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
_ => {
r_48 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
}
}
return r_48;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_76(mut cp_77: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut r_81: Tstrata_types_PageCursor;
{ let __nm_s = cp_77.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_81 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
_ => {
r_81 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
}
}
return r_81;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_l_99(mut cp_100: Tstrata_kernel_query_plan_IndexPlan, mut a0: Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor {
let mut r_104: Tstrata_types_PageCursor;
{ let __nm_s = cp_100.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_104 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(a0.f_1)) };
}
_ => {
r_104 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C2(a0)) };
}
}
}
return r_104;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_o0(mut v_18: Tstd_Tuple2_5333032e, mut t_17: Tstd_Tuple2_e26fc650, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a5: Tstrata_kernel_query_plan_Start, mut a6: u32) -> Tstd_Tuple2_00b809ce {
let mut r_137: Tstd_Tuple2_00b809ce;
let mut r_140: Tstd_Tuple2_00b809ce;
{ let __nm_s = v_18.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_End::C0 => {
let mut t_19: Arc<Vec<Tstrata_types_Record>>;
let mut t_20: Tstd_Option_05b8896e;
let mut t_21: Tstd_Tuple2_40a9dfb6;
let mut t_22: Tstrata_types_Result_b82adcc2;
t_19 = v_18.f_1.f_1;
t_20 = __nm_c4c7638dc76247297();
t_21 = Tstd_Tuple2_40a9dfb6 { f_0: t_19, f_1: t_20 };
t_22 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_21)) };
r_137 = Tstd_Tuple2_00b809ce { f_0: t_22, f_1: t_17.f_1 };
}
__nm_Tstrata_kernel_query_plan_End::C1 => {
r_137 = k_strata_kernel_query_plan_Reader_index_26451b77_u_o1(v_18, t_17, a3);
}
__nm_Tstrata_kernel_query_plan_End::C2 => {
r_137 = k_strata_kernel_query_plan_Reader_index_26451b77_u_o2(v_18, t_17, a3, a1, a2, a5, a6);
}
_ => {
__nm_trap();
}
}
}
r_140 = r_137;
return r_140;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_o1(mut v_18: Tstd_Tuple2_5333032e, mut t_17: Tstd_Tuple2_e26fc650, mut a3: Tstrata_kernel_query_plan_IndexPlan) -> Tstd_Tuple2_00b809ce {
let mut t_23: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
let mut t_24: u8;
let mut t_26: u64;
let mut t_27: u64;
let mut r_55: Tstd_Tuple2_00b809ce;
let mut r_137: Tstd_Tuple2_00b809ce;
t_23 = v_18.f_1.f_0.clone();
t_24 = 1u8;
t_26 = 0u64;
t_27 = (t_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
let mut t_25: Tstrata_kernel_query_plan_Stream;
let mut t_29: Big;
let mut t_30: u8;
let mut t_31: u8;
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_23[__nm_ix(t_26)].clone();
t_29 = __nm_bofu(((({t_25.f_3}.len() as u64)) as u128));
t_30 = __nm_ble(t_29, t_25.f_4);
t_31 = ((t_25.f_5) & (t_30));
t_24 = ((t_24) & (t_31));
t_26 = (t_26).wrapping_add(1u64);
}
if (t_24) != 0 {
let mut t_32: Arc<Vec<Tstrata_types_Record>>;
let mut t_33: Tstd_Option_05b8896e;
let mut t_34: Tstd_Tuple2_40a9dfb6;
let mut t_35: Tstrata_types_Result_b82adcc2;
t_32 = v_18.f_1.f_1;
t_33 = __nm_c4c7638dc76247297();
t_34 = Tstd_Tuple2_40a9dfb6 { f_0: t_32, f_1: t_33 };
t_35 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_34)) };
r_55 = Tstd_Tuple2_00b809ce { f_0: t_35, f_1: t_17.f_1 };
} else {
let mut t_36: Tstd_Option_7793767e;
let mut r_54: Tstd_Tuple2_00b809ce;
t_36 = v_18.f_1.f_5.clone();
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
let mut t_37: Arc<Vec<Tstrata_types_Record>>;
let mut t_38: Tstd_Option_05b8896e;
let mut t_39: Tstd_Tuple2_40a9dfb6;
let mut t_40: Tstrata_types_Result_b82adcc2;
t_37 = v_18.f_1.f_1;
t_38 = __nm_c4c7638dc76247297();
t_39 = Tstd_Tuple2_40a9dfb6 { f_0: t_37, f_1: t_38 };
t_40 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_39)) };
r_54 = Tstd_Tuple2_00b809ce { f_0: t_40, f_1: t_17.f_1 };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_41: Tstrata_types_IndexPosition;
let mut t_42: Arc<Vec<Tstrata_types_Record>>;
let mut t_49: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>;
let mut t_50: Tstrata_types_PageCursor;
let mut t_51: Tstd_Option_05b8896e;
let mut t_52: Tstd_Tuple2_40a9dfb6;
let mut t_53: Tstrata_types_Result_b82adcc2;
v_41 = __f0;
t_42 = v_18.f_1.f_1;
t_49 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_43(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_50 = (&*(t_49))(v_41);
t_51 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_50)) };
t_52 = Tstd_Tuple2_40a9dfb6 { f_0: t_42, f_1: t_51 };
t_53 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_52)) };
r_54 = Tstd_Tuple2_00b809ce { f_0: t_53, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
r_137 = r_55;
return r_137;
}

pub fn k_strata_kernel_query_plan_Reader_index_26451b77_u_o2(mut v_18: Tstd_Tuple2_5333032e, mut t_17: Tstd_Tuple2_e26fc650, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a5: Tstrata_kernel_query_plan_Start, mut a6: u32) -> Tstd_Tuple2_00b809ce {
let mut t_56: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
let mut t_57: u8;
let mut t_59: u64;
let mut t_60: u64;
let mut r_136: Tstd_Tuple2_00b809ce;
let mut r_137: Tstd_Tuple2_00b809ce;
t_56 = v_18.f_1.f_0.clone();
t_57 = 1u8;
t_59 = 0u64;
t_60 = (t_56.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.query_plan.Reader.index");
let mut t_58: Tstrata_kernel_query_plan_Stream;
let mut t_62: Big;
let mut t_63: u8;
let mut t_64: u8;
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = t_56[__nm_ix(t_59)].clone();
t_62 = __nm_bofu(((({t_58.f_3}.len() as u64)) as u128));
t_63 = __nm_ble(t_62, t_58.f_4);
t_64 = ((t_58.f_5) & (t_63));
t_57 = ((t_57) & (t_64));
t_59 = (t_59).wrapping_add(1u64);
}
if (t_57) != 0 {
let mut t_65: Arc<Vec<Tstrata_types_Record>>;
let mut t_66: Tstd_Option_05b8896e;
let mut t_67: Tstd_Tuple2_40a9dfb6;
let mut t_68: Tstrata_types_Result_b82adcc2;
t_65 = v_18.f_1.f_1;
t_66 = __nm_c4c7638dc76247297();
t_67 = Tstd_Tuple2_40a9dfb6 { f_0: t_65, f_1: t_66 };
t_68 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_67)) };
r_136 = Tstd_Tuple2_00b809ce { f_0: t_68, f_1: t_17.f_1 };
} else {
let mut r_135: Tstd_Tuple2_00b809ce;
{ let __nm_s = a3.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
let mut t_69: Tstd_Option_7793767e;
let mut r_87: Tstd_Tuple2_00b809ce;
t_69 = v_18.f_1.f_3.clone();
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
let mut t_70: Arc<Vec<Tstrata_types_Record>>;
let mut t_71: Tstd_Option_05b8896e;
let mut t_72: Tstd_Tuple2_40a9dfb6;
let mut t_73: Tstrata_types_Result_b82adcc2;
t_70 = v_18.f_1.f_1;
t_71 = __nm_c4c7638dc76247297();
t_72 = Tstd_Tuple2_40a9dfb6 { f_0: t_70, f_1: t_71 };
t_73 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_72)) };
r_87 = Tstd_Tuple2_00b809ce { f_0: t_73, f_1: t_17.f_1 };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_74: Tstrata_types_IndexPosition;
let mut t_75: Arc<Vec<Tstrata_types_Record>>;
let mut t_82: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>;
let mut t_83: Tstrata_types_PageCursor;
let mut t_84: Tstd_Option_05b8896e;
let mut t_85: Tstd_Tuple2_40a9dfb6;
let mut t_86: Tstrata_types_Result_b82adcc2;
v_74 = __f0;
t_75 = v_18.f_1.f_1;
t_82 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_76(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_83 = (&*(t_82))(v_74);
t_84 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_83)) };
t_85 = Tstd_Tuple2_40a9dfb6 { f_0: t_75, f_1: t_84 };
t_86 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_85)) };
r_87 = Tstd_Tuple2_00b809ce { f_0: t_86, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_87;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
let mut t_89: Tstd_Option_7793767e;
let mut r_110: Tstd_Tuple2_00b809ce;
t_89 = v_18.f_1.f_4.clone();
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
let mut t_90: Tstd_Option_ff2f1b3a;
let mut r_96: Tstd_Tuple2_00b809ce;
t_90 = t_17.f_1.f_4.clone();
{ let __nm_s = t_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_96 = k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(t_17.f_1, a1, a2, a3, a5, a6);
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
let mut t_92: Arc<Vec<Tstrata_types_Record>>;
let mut t_93: Tstd_Option_05b8896e;
let mut t_94: Tstd_Tuple2_40a9dfb6;
let mut t_95: Tstrata_types_Result_b82adcc2;
t_92 = v_18.f_1.f_1;
t_93 = __nm_c4c7638dc76247297();
t_94 = Tstd_Tuple2_40a9dfb6 { f_0: t_92, f_1: t_93 };
t_95 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_94)) };
r_96 = Tstd_Tuple2_00b809ce { f_0: t_95, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_96;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_97: Tstrata_types_IndexPosition;
let mut t_98: Arc<Vec<Tstrata_types_Record>>;
let mut t_105: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>;
let mut t_106: Tstrata_types_PageCursor;
let mut t_107: Tstd_Option_05b8896e;
let mut t_108: Tstd_Tuple2_40a9dfb6;
let mut t_109: Tstrata_types_Result_b82adcc2;
v_97 = __f0;
t_98 = v_18.f_1.f_1;
t_105 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_99(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_106 = (&*(t_105))(v_97);
t_107 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_106)) };
t_108 = Tstd_Tuple2_40a9dfb6 { f_0: t_98, f_1: t_107 };
t_109 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_108)) };
r_110 = Tstd_Tuple2_00b809ce { f_0: t_109, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_110;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut t_113: Tstd_Option_7793767e;
let mut r_134: Tstd_Tuple2_00b809ce;
t_113 = v_18.f_1.f_4.clone();
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
let mut t_114: Tstd_Option_ff2f1b3a;
let mut r_120: Tstd_Tuple2_00b809ce;
t_114 = t_17.f_1.f_4.clone();
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ff2f1b3a::C0 => {
r_120 = k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(t_17.f_1, a1, a2, a3, a5, a6);
}
__nm_Tstd_Option_ff2f1b3a::C1(__f0) => {
let mut t_116: Arc<Vec<Tstrata_types_Record>>;
let mut t_117: Tstd_Option_05b8896e;
let mut t_118: Tstd_Tuple2_40a9dfb6;
let mut t_119: Tstrata_types_Result_b82adcc2;
t_116 = v_18.f_1.f_1;
t_117 = __nm_c4c7638dc76247297();
t_118 = Tstd_Tuple2_40a9dfb6 { f_0: t_116, f_1: t_117 };
t_119 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_118)) };
r_120 = Tstd_Tuple2_00b809ce { f_0: t_119, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_134 = r_120;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_121: Tstrata_types_IndexPosition;
let mut t_122: Arc<Vec<Tstrata_types_Record>>;
let mut t_129: Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>;
let mut t_130: Tstrata_types_PageCursor;
let mut t_131: Tstd_Option_05b8896e;
let mut t_132: Tstd_Tuple2_40a9dfb6;
let mut t_133: Tstrata_types_Result_b82adcc2;
v_121 = __f0;
t_122 = v_18.f_1.f_1;
t_129 = { let __c0 = a3; (Arc::new(move |_a0: Tstrata_types_IndexPosition| -> Tstrata_types_PageCursor { k_strata_kernel_query_plan_Reader_index_26451b77_u_l_123(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_IndexPosition) -> Tstrata_types_PageCursor>) };
t_130 = (&*(t_129))(v_121);
t_131 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_130)) };
t_132 = Tstd_Tuple2_40a9dfb6 { f_0: t_122, f_1: t_131 };
t_133 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_132)) };
r_134 = Tstd_Tuple2_00b809ce { f_0: t_133, f_1: t_17.f_1 };
}
_ => {
__nm_trap();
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
}
r_137 = r_136;
return r_137;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u(mut a0: u32, mut a1: Tstrata_kernel_query_plan_IndexPlan, mut a2: Tstrata_types_QueryDef, mut a3: Tstd_Tuple6_f3d756e4, mut a4: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_e26fc650 {
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
let mut t_0: Tstrata_types_Result_475e6759;
let mut t_1: Tstrata_types_Result_475e6759;
let mut t_3: u64;
let mut t_4: u64;
let mut x_37: Tstrata_types_Result_475e6759;
let mut r_150: Tstd_Tuple2_e26fc650;
t_0 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a3.f_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
let mut t_2: Tstrata_kernel_query_plan_Stream;
let mut r_36: Tstrata_types_Result_475e6759;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a3.f_0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_475e6759::C0(__f0) => {
let mut v_6: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
v_6 = __f0.clone();
r_36 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o0(t_2, a2.clone(), a1.clone(), a4.clone(), v_6);
}
__nm_Tstrata_types_Result_475e6759::C1(__f0) => {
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
let mut v_38: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
let mut t_39: Tstd_Option_fe180200;
let mut t_40: Big;
let mut t_41: Tstd_Tuple2_acd9b332;
let mut t_42: Tstd_Tuple2_acd9b332;
let mut t_44: u64;
let mut t_45: u64;
let mut x_79: Tstd_Tuple2_acd9b332;
let mut r_147: Tstd_Tuple2_e26fc650;
v_38 = __f0;
t_39 = __nm_c9f673f5a2a69a1cd();
t_40 = Big::S(0i64);
t_41 = Tstd_Tuple2_acd9b332 { f_0: t_39, f_1: t_40 };
t_42 = t_41;
t_44 = 0u64;
t_45 = (v_38.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.query_plan.Reader.index/loop0");
let mut t_43: Tstrata_kernel_query_plan_Stream;
let mut t_47: Big;
let mut x_48: Big;
let mut t_49: Big;
let mut t_50: u8;
let mut r_78: Tstd_Tuple2_acd9b332;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = v_38[__nm_ix(t_44)].clone();
t_47 = Big::S(1i64);
x_48 = __nm_badd(t_42.f_1.clone(), t_47);
t_49 = __nm_bofu((((t_43.f_3.len() as u64)) as u128));
t_50 = __nm_ble(t_49, t_43.f_4.clone());
if (t_50) != 0 {
r_78 = Tstd_Tuple2_acd9b332 { f_0: t_42.f_0, f_1: x_48 };
} else {
r_78 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o1(t_42, x_48, v_38.clone(), t_43, a1.clone());
}
t_42 = r_78;
t_44 = (t_44).wrapping_add(1u64);
}
x_79 = t_42;
{ let __nm_s = x_79.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_147 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o2(v_38, a3, a4);
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_84: Big;
let mut t_85: Big;
let mut t_86: Tstrata_kernel_query_plan_Stream;
let mut t_87: Big;
let mut x_88: Tstrata_types_Record;
let mut t_89: Big;
let mut x_90: Big;
let mut t_91: Tstrata_kernel_query_plan_Stream;
let mut t_92: Big;
let mut x_93: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
let mut x_94: Tstrata_types_IndexPosition;
let mut t_95: Big;
let mut t_96: u32;
let mut x_97: u32;
let mut x_98: Tstd_Option_7793767e;
let mut t_99: Tstd_Tuple2_ce3ae208;
let mut r_146: Tstd_Tuple2_e26fc650;
v_84 = __f0;
t_85 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(v_84.clone(), Big::S(0i64))) | (__nm_ble(t_85, v_84.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"array: out of bounds"});
} else {
}
t_86 = v_38[__nm_ix(((__nm_btos(v_84.clone())) as u64))].clone();
t_87 = __nm_bofu((((t_86.f_3.len() as u64)) as u128));
if (((__nm_blt(t_86.f_4.clone(), Big::S(0i64))) | (__nm_ble(t_87, t_86.f_4.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"array: out of bounds"});
} else {
}
x_88 = t_86.f_3[__nm_ix(((__nm_btos(t_86.f_4.clone())) as u64))].clone();
t_89 = Big::S(1i64);
x_90 = __nm_badd(t_86.f_4, t_89);
t_91 = Tstrata_kernel_query_plan_Stream { f_0: t_86.f_0, f_1: t_86.f_1, f_2: t_86.f_2, f_3: t_86.f_3, f_4: x_90, f_5: t_86.f_5 };
t_92 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(v_84.clone(), Big::S(0i64))) | (__nm_ble(t_92, v_84.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"array: out of bounds"});
} else {
}
x_93 = { let mut __t = v_38; let __i = __nm_ix(((__nm_btos(v_84)) as u64)); let __v = t_91; __nm_set("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __i, __v); __t };
x_94 = k_strata_kernel_query_plan_position_9d25ac82_u(a1.clone(), x_88.clone());
t_95 = Big::S(1i64);
if (((__nm_blt(t_95.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_95.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"u32 out of range"});
} else {
}
t_96 = ((__nm_btos(t_95)) as u32);
x_97 = (a3.f_2).wrapping_add(t_96);
x_98 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_94.clone())) };
t_99 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(a4, x_88.clone());
{ let __nm_s = t_99.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_100: u8;
let mut r_143: Tstd_Tuple2_e26fc650;
let mut tcp_a0: u32;
let mut tcp_a1: Tstrata_kernel_query_plan_IndexPlan;
let mut tcp_a2: Tstrata_types_QueryDef;
let mut tcp_a3: Tstd_Tuple6_f3d756e4;
let mut tcp_a4: Tstrata_kernel_query_plan_Reader;
v_100 = __f0.clone();
if (v_100) != 0 {
let mut x_101: Tstd_Option_7793767e;
let mut t_102: Tstd_Tuple2_f9962bfe;
let mut r_135: Tstd_Tuple2_e26fc650;
x_101 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_94.clone())) };
t_102 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_99.f_1, x_88);
{ let __nm_s = t_102.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_103: Tstrata_types_Record;
let mut t_104: Tstd_Tuple2_ce3ae208;
let mut r_132: Tstd_Tuple2_e26fc650;
v_103 = __f0;
t_104 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(t_102.f_1, a2.f_2.clone(), v_103.clone());
{ let __nm_s = t_104.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_105: u8;
let mut r_129: Tstd_Tuple2_e26fc650;
v_105 = __f0.clone();
if (v_105) != 0 {
let mut x_106: Arc<Vec<Tstrata_types_Record>>;
let mut t_107: Tstd_Option_7793767e;
let mut x_108: Tstd_Tuple6_f3d756e4;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: u8;
let mut r_121: Tstd_Tuple2_e26fc650;
x_106 = { let mut __t = a3.f_1; let __v = v_103; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
t_107 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(x_94)) };
x_108 = Tstd_Tuple6_f3d756e4 { f_0: x_93, f_1: x_106.clone(), f_2: x_97, f_3: x_98, f_4: x_101, f_5: t_107 };
t_109 = __nm_bofu(((({x_106}.len() as u64)) as u128));
t_110 = __nm_bofu(((a0) as u128));
t_111 = __nm_beq(t_109, t_110);
if (t_111) != 0 {
r_121 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o3(x_108, t_104);
} else {
let mut t_115: u32;
let mut t_116: u8;
let mut r_120: Tstd_Tuple2_e26fc650;
t_115 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_116 = (((x_97) >= (t_115)) as u8);
if (t_116) != 0 {
r_120 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o4(x_108, t_104);
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_108;
tcp_a4 = t_104.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_121 = r_120;
}
r_129 = r_121;
} else {
let mut x_122: Tstd_Tuple6_f3d756e4;
let mut t_123: u32;
let mut t_124: u8;
let mut r_128: Tstd_Tuple2_e26fc650;
x_122 = Tstd_Tuple6_f3d756e4 { f_0: x_93, f_1: a3.f_1, f_2: x_97, f_3: x_98, f_4: x_101, f_5: a3.f_5 };
t_123 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_124 = (((x_97) >= (t_123)) as u8);
if (t_124) != 0 {
r_128 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o5(x_122, t_104);
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_122;
tcp_a4 = t_104.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_129 = r_128;
}
r_132 = r_129;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_130: Tstrata_types_DomainError;
let mut t_131: Tstrata_types_Result_819c7092;
v_130 = __f0.clone();
t_131 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_130)) };
r_132 = Tstd_Tuple2_e26fc650 { f_0: t_131, f_1: t_104.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_132;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_133: Tstrata_types_DomainError;
let mut t_134: Tstrata_types_Result_819c7092;
v_133 = __f0;
t_134 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_133)) };
r_135 = Tstd_Tuple2_e26fc650 { f_0: t_134, f_1: t_102.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_135;
} else {
let mut x_136: Tstd_Tuple6_f3d756e4;
let mut t_137: u32;
let mut t_138: u8;
let mut r_142: Tstd_Tuple2_e26fc650;
x_136 = Tstd_Tuple6_f3d756e4 { f_0: x_93, f_1: a3.f_1, f_2: x_97, f_3: x_98, f_4: a3.f_4, f_5: a3.f_5 };
t_137 = k_strata_kernel_query_plan_MAX_PLAN_CANDID_f845d731(0u8);
t_138 = (((x_97) >= (t_137)) as u8);
if (t_138) != 0 {
r_142 = k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o6(x_136, t_99);
} else {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_136;
tcp_a4 = t_99.f_1;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_143 = r_142;
}
r_146 = r_143;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_144: Tstrata_types_DomainError;
let mut t_145: Tstrata_types_Result_819c7092;
v_144 = __f0.clone();
t_145 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_144)) };
r_146 = Tstd_Tuple2_e26fc650 { f_0: t_145, f_1: t_99.f_1 };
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
r_150 = r_147;
}
__nm_Tstrata_types_Result_475e6759::C1(__f0) => {
let mut v_148: Tstrata_types_DomainError;
let mut t_149: Tstrata_types_Result_819c7092;
v_148 = __f0;
t_149 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C1(v_148)) };
r_150 = Tstd_Tuple2_e26fc650 { f_0: t_149, f_1: a4 };
}
_ => {
__nm_trap();
}
}
}
return r_150;
}
}

fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3__nm_init() -> Tstrata_types_Result_475e6759 {
let mut t_0: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_query_plan_Stream>::new());
return Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3() -> Tstrata_types_Result_475e6759 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3, k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3__nm_init)) }

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o0(mut t_2: Tstrata_kernel_query_plan_Stream, mut a2: Tstrata_types_QueryDef, mut a1: Tstrata_kernel_query_plan_IndexPlan, mut a4: Tstrata_kernel_query_plan_Reader, mut v_6: Arc<Vec<Tstrata_kernel_query_plan_Stream>>) -> Tstrata_types_Result_475e6759 {
let mut t_7: Big;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut r_34: Tstrata_types_Result_475e6759;
let mut r_36: Tstrata_types_Result_475e6759;
t_7 = __nm_bofu((((t_2.f_3.len() as u64)) as u128));
t_8 = __nm_ble(t_7, t_2.f_4.clone());
t_9 = ((t_2.f_5.clone()) ^ (1u8));
t_10 = ((t_8) & (t_9));
if (t_10) != 0 {
let mut t_11: Tstrata_types_StateNeed;
let mut t_12: Tstrata_types_Result_ead41353;
let mut r_32: Tstrata_types_Result_475e6759;
t_11 = k_strata_kernel_query_plan_index_need_2cca5f07_u(a2, a1.clone(), t_2.f_0.clone(), t_2.f_1.clone(), t_2.f_2.clone());
t_12 = k_strata_kernel_query_plan_fetch_c93eca5f_u(a4.f_0, t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_13: Arc<Vec<Tstrata_types_Record>>;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_23: Tstd_Option_7793767e;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: u32;
let mut t_27: Big;
let mut t_28: u8;
let mut t_29: Tstrata_kernel_query_plan_Stream;
let mut t_30: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
v_13 = __f0;
t_14 = Big::S(0i64);
t_15 = __nm_bofu((((v_13.len() as u64)) as u128));
t_16 = __nm_blt(t_14, t_15);
if (t_16) != 0 {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Record;
let mut t_22: Tstrata_types_IndexPosition;
t_17 = __nm_bofu((((v_13.len() as u64)) as u128));
t_18 = Big::S(1i64);
t_19 = __nm_bsub(t_17, t_18);
t_20 = __nm_bofu((((v_13.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"array: out of bounds"});
} else {
}
t_21 = v_13[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
t_22 = k_strata_kernel_query_plan_position_9d25ac82_u(a1, t_21);
r_23 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_22)) };
} else {
r_23 = t_2.f_2;
}
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((v_13.len() as u64)) as u128));
t_26 = k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(0u8);
t_27 = __nm_bofu(((t_26) as u128));
t_28 = __nm_blt(t_25, t_27);
t_29 = Tstrata_kernel_query_plan_Stream { f_0: t_2.f_0, f_1: t_2.f_1, f_2: r_23, f_3: v_13, f_4: t_24, f_5: t_28 };
t_30 = { let mut __t = v_6; let __v = t_29; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
r_32 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_30)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_31: Tstrata_types_DomainError;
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
let mut t_33: Arc<Vec<Tstrata_kernel_query_plan_Stream>>;
t_33 = { let mut __t = v_6; let __v = t_2; __nm_push("strata.kernel.query_plan.Reader.index/loop0", &mut __t, __v); __t };
r_34 = Tstrata_types_Result_475e6759 { v: Arc::new(__nm_Tstrata_types_Result_475e6759::C0(t_33)) };
}
r_36 = r_34;
return r_36;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o1(mut t_42: Tstd_Tuple2_acd9b332, mut x_48: Big, mut v_38: Arc<Vec<Tstrata_kernel_query_plan_Stream>>, mut t_43: Tstrata_kernel_query_plan_Stream, mut a1: Tstrata_kernel_query_plan_IndexPlan) -> Tstd_Tuple2_acd9b332 {
let mut r_77: Tstd_Tuple2_acd9b332;
let mut r_78: Tstd_Tuple2_acd9b332;
{ let __nm_s = t_42.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_51: Tstd_Option_fe180200;
t_51 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_42.f_1)) };
r_77 = Tstd_Tuple2_acd9b332 { f_0: t_51, f_1: x_48 };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_kernel_query_plan_Stream;
let mut t_55: Big;
let mut x_56: Tstrata_types_Record;
let mut t_57: Big;
let mut x_58: Tstrata_types_Record;
let mut r_74: u8;
let mut r_76: Tstd_Tuple2_acd9b332;
v_52 = __f0.clone();
t_53 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(v_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, v_52.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"array: out of bounds"});
} else {
}
t_54 = {v_38}[__nm_ix(((__nm_btos(v_52)) as u64))].clone();
t_55 = __nm_bofu((((t_54.f_3.len() as u64)) as u128));
if (((__nm_blt(t_54.f_4.clone(), Big::S(0i64))) | (__nm_ble(t_55, t_54.f_4.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"array: out of bounds"});
} else {
}
x_56 = {t_54.f_3}[__nm_ix(((__nm_btos(t_54.f_4)) as u64))].clone();
t_57 = __nm_bofu((((t_43.f_3.len() as u64)) as u128));
if (((__nm_blt(t_43.f_4.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_43.f_4.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.index/loop0", &*{"array: out of bounds"});
} else {
}
x_58 = {t_43.f_3}[__nm_ix(((__nm_btos(t_43.f_4)) as u64))].clone();
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
let mut t_59: u64;
let mut t_60: u64;
t_59 = x_58.f_0.f_0;
t_60 = x_56.f_0.f_0;
r_74 = (((t_59) < (t_60)) as u8);
}
_ => {
let mut t_62: Tstrata_types_Value;
let mut t_63: Tstrata_types_Value;
let mut t_64: u8;
let mut t_65: Tstd_Ordering;
let mut r_66: u8;
t_62 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_56.clone());
t_63 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a1.clone(), x_58.clone());
t_64 = k_strata_kernel_query_plan_PlanOrder_desce_8c7f64cd(a1.f_2);
t_65 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(t_62, x_56.f_0, t_63, x_58.f_0, t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_66 = 1u8;
}
_ => {
r_66 = 0u8;
}
}
}
r_74 = r_66;
}
}
}
if (r_74) != 0 {
let mut t_75: Tstd_Option_fe180200;
t_75 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_42.f_1)) };
r_76 = Tstd_Tuple2_acd9b332 { f_0: t_75, f_1: x_48 };
} else {
r_76 = Tstd_Tuple2_acd9b332 { f_0: t_42.f_0, f_1: x_48 };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_78 = r_77;
return r_78;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o2(mut v_38: Arc<Vec<Tstrata_kernel_query_plan_Stream>>, mut a3: Tstd_Tuple6_f3d756e4, mut a4: Tstrata_kernel_query_plan_Reader) -> Tstd_Tuple2_e26fc650 {
let mut t_80: Tstrata_kernel_query_plan_End;
let mut t_81: Tstd_Tuple6_f3d756e4;
let mut t_82: Tstd_Tuple2_5333032e;
let mut t_83: Tstrata_types_Result_819c7092;
let mut r_147: Tstd_Tuple2_e26fc650;
t_80 = __nm_c9bd4ad998a21d944();
t_81 = Tstd_Tuple6_f3d756e4 { f_0: v_38, f_1: a3.f_1, f_2: a3.f_2, f_3: a3.f_3, f_4: a3.f_4, f_5: a3.f_5 };
t_82 = Tstd_Tuple2_5333032e { f_0: t_80, f_1: t_81 };
t_83 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_82)) };
r_147 = Tstd_Tuple2_e26fc650 { f_0: t_83, f_1: a4 };
return r_147;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o3(mut x_108: Tstd_Tuple6_f3d756e4, mut t_104: Tstd_Tuple2_ce3ae208) -> Tstd_Tuple2_e26fc650 {
let mut t_112: Tstrata_kernel_query_plan_End;
let mut t_113: Tstd_Tuple2_5333032e;
let mut t_114: Tstrata_types_Result_819c7092;
let mut r_121: Tstd_Tuple2_e26fc650;
t_112 = __nm_cf16e0cad431f522d();
t_113 = Tstd_Tuple2_5333032e { f_0: t_112, f_1: x_108 };
t_114 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_113)) };
r_121 = Tstd_Tuple2_e26fc650 { f_0: t_114, f_1: t_104.f_1 };
return r_121;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o4(mut x_108: Tstd_Tuple6_f3d756e4, mut t_104: Tstd_Tuple2_ce3ae208) -> Tstd_Tuple2_e26fc650 {
let mut t_117: Tstrata_kernel_query_plan_End;
let mut t_118: Tstd_Tuple2_5333032e;
let mut t_119: Tstrata_types_Result_819c7092;
let mut r_120: Tstd_Tuple2_e26fc650;
t_117 = __nm_c0b013b4f828b2743();
t_118 = Tstd_Tuple2_5333032e { f_0: t_117, f_1: x_108 };
t_119 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_118)) };
r_120 = Tstd_Tuple2_e26fc650 { f_0: t_119, f_1: t_104.f_1 };
return r_120;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o5(mut x_122: Tstd_Tuple6_f3d756e4, mut t_104: Tstd_Tuple2_ce3ae208) -> Tstd_Tuple2_e26fc650 {
let mut t_125: Tstrata_kernel_query_plan_End;
let mut t_126: Tstd_Tuple2_5333032e;
let mut t_127: Tstrata_types_Result_819c7092;
let mut r_128: Tstd_Tuple2_e26fc650;
t_125 = __nm_c0b013b4f828b2743();
t_126 = Tstd_Tuple2_5333032e { f_0: t_125, f_1: x_122 };
t_127 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_126)) };
r_128 = Tstd_Tuple2_e26fc650 { f_0: t_127, f_1: t_104.f_1 };
return r_128;
}

pub fn k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_o6(mut x_136: Tstd_Tuple6_f3d756e4, mut t_99: Tstd_Tuple2_ce3ae208) -> Tstd_Tuple2_e26fc650 {
let mut t_139: Tstrata_kernel_query_plan_End;
let mut t_140: Tstd_Tuple2_5333032e;
let mut t_141: Tstrata_types_Result_819c7092;
let mut r_142: Tstd_Tuple2_e26fc650;
t_139 = __nm_c0b013b4f828b2743();
t_140 = Tstd_Tuple2_5333032e { f_0: t_139, f_1: x_136 };
t_141 = Tstrata_types_Result_819c7092 { v: Arc::new(__nm_Tstrata_types_Result_819c7092::C0(t_140)) };
r_142 = Tstd_Tuple2_e26fc650 { f_0: t_141, f_1: t_99.f_1 };
return r_142;
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId) -> Tstd_Tuple2_db21e8b9 {
let mut t_0: Tstd_Option_9c2dd50d;
let mut t_1: u32;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u32;
let mut t_6: Tstrata_types_Result_ead41353;
let mut r_119: Tstd_Tuple2_db21e8b9;
t_0 = __nm_c0dea5eb309ec0d97();
t_1 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_2 = __nm_bofu(((t_1) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_badd(t_2, t_3);
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{"u32 out of range"});
} else {
}
t_5 = ((__nm_btos(t_4)) as u32);
t_6 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0.f_0.clone(), a1.f_1.clone(), t_0, t_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Record>>;
let mut t_8: u32;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_116: Tstd_Tuple2_db21e8b9;
v_7 = __f0;
t_8 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_9 = __nm_bofu(((t_8) as u128));
t_10 = __nm_bofu((((v_7.len() as u64)) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
let mut t_12: Tstrata_types_ErrorKind;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: u32;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_DomainError;
let mut t_23: Arc<Vec<Tstrata_types_Check>>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_Check;
let mut t_26: Arc<Vec<Tstrata_types_Check>>;
let mut t_27: Tstrata_types_DomainError;
let mut t_28: Tstrata_types_Result_b4953279;
t_12 = __nm_cfa2c4bd5bbabe6f5();
t_13 = __nm_cat(__nm_t1a8ecd217493c0a3(), &*{a2.f_0.as_str()});
t_14 = __nm_cat(t_13, &*{" orders "});
t_15 = a1.f_1.f_0;
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_16, &*{" records, more than the scan bound of "});
t_18 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_19 = __nm_bofu(((t_18) as u128));
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_17, &*{t_20});
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_21);
t_23 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa();
t_24 = __nm_cat(__nm_ta95f8ff22f7d6031(), &*{a2.f_0});
t_25 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_24, __nm_tb4c96ed605367a7c());
t_26 = { let mut __t = t_23; let __v = t_25; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
t_27 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_22, t_26);
t_28 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(t_27)) };
r_116 = Tstd_Tuple2_db21e8b9 { f_0: t_28, f_1: a0 };
} else {
let mut t_29: Tstrata_types_Result_b4953279;
let mut t_30: Tstd_Tuple2_db21e8b9;
let mut t_31: Tstd_Tuple2_db21e8b9;
let mut t_33: u64;
let mut t_34: u64;
let mut x_79: Tstd_Tuple2_db21e8b9;
let mut r_115: Tstd_Tuple2_db21e8b9;
t_29 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9();
t_30 = Tstd_Tuple2_db21e8b9 { f_0: t_29, f_1: a0 };
t_31 = t_30;
t_33 = 0u64;
t_34 = (v_7.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
let mut t_32: Tstrata_types_Record;
let mut r_78: Tstd_Tuple2_db21e8b9;
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = v_7[__nm_ix(t_33)].clone();
{ let __nm_s = t_31.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
let mut v_36: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut x_37: Tstd_Tuple2_ce3ae208;
let mut r_75: Tstd_Tuple2_db21e8b9;
v_36 = __f0;
x_37 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_31.f_1, t_32.clone());
{ let __nm_s = x_37.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_38: u8;
let mut r_72: Tstd_Tuple2_db21e8b9;
v_38 = __f0;
if (v_38) != 0 {
let mut x_39: Tstd_Tuple2_f9962bfe;
let mut r_70: Tstd_Tuple2_db21e8b9;
x_39 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(x_37.f_1, t_32);
{ let __nm_s = x_39.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_40: Tstrata_types_Record;
let mut x_41: Tstd_Tuple2_ce3ae208;
let mut r_67: Tstd_Tuple2_db21e8b9;
v_40 = __f0;
x_41 = k_strata_kernel_query_plan_Reader_passes_9e910be1_u(x_39.f_1, a1.f_2.clone(), v_40.clone());
{ let __nm_s = x_41.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_42: u8;
let mut r_64: Tstd_Tuple2_db21e8b9;
v_42 = __f0;
if (v_42) != 0 {
let mut t_43: Tstd_Option_1153bb03;
let mut t_44: Tstd_Option_1153bb03;
let mut t_46: u64;
let mut t_47: u64;
let mut r_62: Tstd_Tuple2_db21e8b9;
t_43 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3();
t_44 = t_43;
t_46 = 0u64;
t_47 = (a1.f_4.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
let mut t_45: Tstrata_types_OrderKey;
let mut r_56: Tstd_Option_1153bb03;
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = a1.f_4[__nm_ix(t_46)].clone();
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1153bb03::C0 => {
r_56 = __nm_c98c7ca382314218e();
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
let mut v_49: Arc<Vec<Tstrata_types_Value>>;
let mut t_50: Tstd_Option_f8e46209;
let mut t_51: Tstrata_types_Result_862bda5f;
let mut r_55: Tstd_Option_1153bb03;
v_49 = __f0;
t_50 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_40.clone())) };
t_51 = k_strata_kernel_expr_attribute_c35d369f_u(t_50, t_45.f_0);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_52: Tstrata_types_Value;
let mut t_53: Arc<Vec<Tstrata_types_Value>>;
v_52 = __f0;
t_53 = { let mut __t = v_49; let __v = v_52; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
r_55 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_53)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_55 = __nm_c98c7ca382314218e();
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
t_44 = r_56;
t_46 = (t_46).wrapping_add(1u64);
}
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1153bb03::C0 => {
let mut t_57: Tstrata_types_Result_b4953279;
t_57 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_36)) };
r_62 = Tstd_Tuple2_db21e8b9 { f_0: t_57, f_1: x_41.f_1 };
}
__nm_Tstd_Option_1153bb03::C1(__f0) => {
let mut v_58: Arc<Vec<Tstrata_types_Value>>;
let mut t_59: Tstd_Tuple2_02b9dd6b;
let mut t_60: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut t_61: Tstrata_types_Result_b4953279;
v_58 = __f0;
t_59 = Tstd_Tuple2_02b9dd6b { f_0: v_58, f_1: v_40 };
t_60 = { let mut __t = v_36; let __v = t_59; __nm_push("strata.kernel.query_plan.Reader.keyed", &mut __t, __v); __t };
t_61 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_60)) };
r_62 = Tstd_Tuple2_db21e8b9 { f_0: t_61, f_1: x_41.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
} else {
let mut t_63: Tstrata_types_Result_b4953279;
t_63 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_36)) };
r_64 = Tstd_Tuple2_db21e8b9 { f_0: t_63, f_1: x_41.f_1 };
}
r_67 = r_64;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_65: Tstrata_types_DomainError;
let mut t_66: Tstrata_types_Result_b4953279;
v_65 = __f0;
t_66 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_65)) };
r_67 = Tstd_Tuple2_db21e8b9 { f_0: t_66, f_1: x_41.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_67;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_68: Tstrata_types_DomainError;
let mut t_69: Tstrata_types_Result_b4953279;
v_68 = __f0;
t_69 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_68)) };
r_70 = Tstd_Tuple2_db21e8b9 { f_0: t_69, f_1: x_39.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
} else {
let mut t_71: Tstrata_types_Result_b4953279;
t_71 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(v_36)) };
r_72 = Tstd_Tuple2_db21e8b9 { f_0: t_71, f_1: x_37.f_1 };
}
r_75 = r_72;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_73: Tstrata_types_DomainError;
let mut t_74: Tstrata_types_Result_b4953279;
v_73 = __f0;
t_74 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_73)) };
r_75 = Tstd_Tuple2_db21e8b9 { f_0: t_74, f_1: x_37.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_75;
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
let mut v_76: Tstrata_types_DomainError;
let mut t_77: Tstrata_types_Result_b4953279;
v_76 = __f0;
t_77 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_76)) };
r_78 = Tstd_Tuple2_db21e8b9 { f_0: t_77, f_1: t_31.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_78;
t_33 = (t_33).wrapping_add(1u64);
}
x_79 = t_31;
{ let __nm_s = x_79.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
let mut v_80: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut t_111: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>>;
let mut t_112: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut t_113: Tstrata_types_Result_b4953279;
v_80 = __f0.clone();
t_111 = { let __c0 = a1.f_4; (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> { k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_81(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>>) };
t_112 = k_std_array_sort_6c3c2939_u(t_111, v_80);
t_113 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_112)) };
r_115 = Tstd_Tuple2_db21e8b9 { f_0: t_113, f_1: x_79.f_1 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
r_115 = x_79;
}
_ => {
__nm_trap();
}
}
}
r_116 = r_115;
}
r_119 = r_116;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_117: Tstrata_types_DomainError;
let mut t_118: Tstrata_types_Result_b4953279;
v_117 = __f0;
t_118 = Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C1(v_117)) };
r_119 = Tstd_Tuple2_db21e8b9 { f_0: t_118, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_119;
}

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa, k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa__nm_init)) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3__nm_init() -> Tstd_Option_1153bb03 {
let mut t_0: Arc<Vec<Tstrata_types_Value>>;
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
return Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3() -> Tstd_Option_1153bb03 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3, k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3__nm_init)) }

fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9__nm_init() -> Tstrata_types_Result_b4953279 {
let mut t_0: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_02b9dd6b>::new());
return Tstrata_types_Result_b4953279 { v: Arc::new(__nm_Tstrata_types_Result_b4953279::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9() -> Tstrata_types_Result_b4953279 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9, k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9__nm_init)) }

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_81(mut cp_110: Arc<Vec<Tstrata_types_OrderKey>>, mut a0: Tstd_Tuple2_02b9dd6b) -> Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_110; (Arc::new(move |_a0: Tstd_Tuple2_02b9dd6b| -> Tstd_Ordering { k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_82(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_l_82(mut cp_83: Tstd_Tuple2_02b9dd6b, mut cp_102: Arc<Vec<Tstrata_types_OrderKey>>, mut a0: Tstd_Tuple2_02b9dd6b) -> Tstd_Ordering {
let mut x_84: Arc<Vec<Tstrata_types_Value>>;
let mut x_85: Arc<Vec<Tstrata_types_Value>>;
let mut x_86: Tstrata_types_Record;
let mut x_87: Tstrata_types_Record;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Arc<Vec<Big>>;
let mut t_91: Tstd_Ordering;
let mut t_92: Tstd_Ordering;
let mut t_94: u64;
let mut t_95: u64;
let mut r_109: Tstd_Ordering;
x_84 = cp_83.f_0;
x_85 = a0.f_0;
x_86 = cp_83.f_1;
x_87 = a0.f_1;
t_88 = Big::S(0i64);
t_89 = __nm_bofu((((x_84.len() as u64)) as u128));
t_90 = k_std_array_range_b5e8a0dd_u(t_88, t_89);
t_91 = __nm_cd61bfcc30a3c7c2a();
t_92 = t_91;
t_94 = 0u64;
t_95 = (t_90.len() as u64);
'l_L_96: loop {
__nm_tick("strata.kernel.query_plan.Reader.keyed");
let mut t_93: Big;
let mut r_108: Tstd_Ordering;
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = t_90[__nm_ix(t_94)].clone();
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_108 = __nm_c4406cf77e749bec8();
}
__nm_Tstd_Ordering::C1 => {
let mut t_97: Big;
let mut t_98: Tstrata_types_Value;
let mut t_99: Big;
let mut t_100: Tstrata_types_Value;
let mut x_101: Tstd_Ordering;
let mut t_103: Big;
let mut t_104: Tstrata_types_OrderKey;
let mut x_105: u8;
let mut r_107: Tstd_Ordering;
t_97 = __nm_bofu((((x_84.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_97, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{"array: out of bounds"});
} else {
}
t_98 = x_84[__nm_ix(((__nm_btos(t_93.clone())) as u64))].clone();
t_99 = __nm_bofu((((x_85.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_99, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{"array: out of bounds"});
} else {
}
t_100 = x_85[__nm_ix(((__nm_btos(t_93.clone())) as u64))].clone();
x_101 = k_strata_types_Value_cmp_bb1e0072_u(t_98, t_100);
t_103 = __nm_bofu((((cp_102.len() as u64)) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_ble(t_103, t_93.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.keyed", &*{"array: out of bounds"});
} else {
}
t_104 = cp_102[__nm_ix(((__nm_btos(t_93)) as u64))].clone();
x_105 = t_104.f_1;
if (x_105) != 0 {
let mut r_106: Tstd_Ordering;
{ let __nm_s = x_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_106 = __nm_c63b58db0ea682dc4();
}
__nm_Tstd_Ordering::C1 => {
r_106 = __nm_cd61bfcc30a3c7c2a();
}
__nm_Tstd_Ordering::C2 => {
r_106 = __nm_c4406cf77e749bec8();
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
} else {
r_107 = x_101;
}
r_108 = r_107;
}
__nm_Tstd_Ordering::C2 => {
r_108 = __nm_c63b58db0ea682dc4();
}
_ => {
__nm_trap();
}
}
}
t_92 = r_108;
t_94 = (t_94).wrapping_add(1u64);
}
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_109 = __nm_c4406cf77e749bec8();
}
__nm_Tstd_Ordering::C1 => {
r_109 = k_strata_types_RecordId_cmp_56318dd7_u(x_86.f_0, x_87.f_0);
}
__nm_Tstd_Ordering::C2 => {
r_109 = __nm_c63b58db0ea682dc4();
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

pub fn k_strata_kernel_query_plan_Reader_passes_9e910be1_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstd_Option_28e54c83, mut a2: Tstrata_types_Record) -> Tstd_Tuple2_ce3ae208 {
let mut t_0: Tstrata_types_Result_c4a3b3f7;
let mut t_2: Arc<dyn Fn(u8) -> u8>;
t_0 = k_strata_kernel_query_plan_Reader_evaluate_72879edc_u(a0.clone(), a1, a2.clone());
t_2 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_kernel_query_plan_Reader_passes_9e910be1_u_l_1(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
return k_strata_kernel_query_plan_Reader_absorb_72f586a4_u(a0, a2, t_0, t_2);
}

pub fn k_strata_kernel_query_plan_Reader_passes_9e910be1_u_l_1(mut a0: u8) -> u8 {
return 0u8;
}

pub fn k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Big, mut a4: u32) -> Tstd_Tuple2_00b809ce {
let mut t_0: Tstd_Tuple2_db21e8b9;
let mut r_31: Tstd_Tuple2_00b809ce;
t_0 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(a0, a1, a2);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
let mut v_1: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>;
let mut t_14: Arc<Vec<Tstrata_types_Record>>;
let mut t_15: u64;
let mut t_16: u64;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut r_26: Tstd_Option_05b8896e;
let mut t_27: Tstd_Tuple2_40a9dfb6;
let mut t_28: Tstrata_types_Result_b82adcc2;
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
__nm_fail("strata.kernel.query_plan.Reader.scan", &*{"array: out of bounds"});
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
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: u32;
let mut t_25: Tstrata_types_PageCursor;
t_22 = __nm_bofu(((a4) as u128));
t_23 = __nm_badd(a3, t_22);
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_23.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan", &*{"u32 out of range"});
} else {
}
t_24 = ((__nm_btos(t_23)) as u32);
t_25 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_24)) };
r_26 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_25)) };
} else {
r_26 = __nm_c4c7638dc76247297();
}
t_27 = Tstd_Tuple2_40a9dfb6 { f_0: t_14, f_1: r_26 };
t_28 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_27)) };
r_31 = Tstd_Tuple2_00b809ce { f_0: t_28, f_1: t_0.f_1 };
}
__nm_Tstrata_types_Result_b4953279::C1(__f0) => {
let mut v_29: Tstrata_types_DomainError;
let mut t_30: Tstrata_types_Result_b82adcc2;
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

pub fn k_strata_kernel_query_plan_Reader_scan_9771fcd5_u_l_12(mut a0: Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_QueryId, mut a3: Tstrata_kernel_query_plan_IndexPlan, mut a4: Tstrata_kernel_query_plan_Start, mut a5: u32) -> Tstd_Tuple2_00b809ce {
let mut t_0: Tstd_Tuple2_db21e8b9;
let mut r_46: Tstd_Tuple2_00b809ce;
t_0 = k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u(a0, a1, a2);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b4953279::C0(__f0) => {
let mut v_1: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut t_2: Big;
let mut t_3: Tstd_Tuple2_13075b9b;
let mut t_4: Tstd_Tuple2_13075b9b;
let mut t_6: u64;
let mut t_7: u64;
let mut x_21: Big;
let mut x_22: Big;
let mut x_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_29: Tstd_Option_05b8896e;
let mut x_30: Tstd_Option_05b8896e;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Arc<Vec<Tstd_Tuple2_02b9dd6b>>;
let mut t_36: Arc<dyn Fn(Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record>;
let mut t_37: Arc<Vec<Tstrata_types_Record>>;
let mut t_38: u64;
let mut t_39: u64;
let mut x_41: Arc<Vec<Tstrata_types_Record>>;
let mut t_42: Tstd_Tuple2_40a9dfb6;
let mut t_43: Tstrata_types_Result_b82adcc2;
v_1 = __f0;
t_2 = Big::S(0i64);
t_3 = Tstd_Tuple2_13075b9b { f_0: t_2, f_1: 1u8 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (v_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.Reader.scan_from");
let mut t_5: Tstd_Tuple2_02b9dd6b;
let mut r_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_20: Tstd_Tuple2_13075b9b;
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
let mut v_9: Tstrata_types_RecordId;
let mut t_10: Tstrata_types_RecordId;
v_9 = __f0.clone();
t_10 = t_5.f_1.f_0;
r_15 = (((v_9.f_0) < (t_10.f_0)) as u8);
}
__nm_Tstrata_kernel_query_plan_Start::C2(__f0) => {
let mut v_11: Tstrata_types_IndexPosition;
let mut t_12: Tstrata_types_Value;
let mut t_13: Tstrata_types_RecordId;
let mut t_14: u8;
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
let mut t_18: Big;
let mut t_19: Big;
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
let mut t_26: Big;
let mut t_27: u32;
let mut t_28: Tstrata_types_PageCursor;
t_26 = __nm_badd(x_21.clone(), x_22.clone());
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_26.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan_from", &*{"u32 out of range"});
} else {
}
t_27 = ((__nm_btos(t_26)) as u32);
t_28 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C1(t_27)) };
r_29 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_28)) };
} else {
r_29 = __nm_c4c7638dc76247297();
}
x_30 = r_29;
t_31 = __nm_bsub(x_23, x_21.clone());
t_32 = k_std_int_min_dc475d91_u(x_22, t_31);
t_33 = __nm_bofu((((v_1.len() as u64)) as u128));
if (((__nm_blt(x_21.clone(), Big::S(0i64))) | (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), x_21.clone())) | (__nm_blt(__nm_bsub(t_33.clone(), x_21.clone()), t_32.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.scan_from", &*{"array: out of bounds"});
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
let mut v_44: Tstrata_types_DomainError;
let mut t_45: Tstrata_types_Result_b82adcc2;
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

pub fn k_strata_kernel_query_plan_Reader_scan_fro_f800ffae_u_l_35(mut a0: Tstd_Tuple2_02b9dd6b) -> Tstrata_types_Record {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_Reader_shown_46474f87_u(mut a0: Tstrata_kernel_query_plan_Reader, mut a1: Tstrata_types_Record) -> Tstd_Tuple2_f9962bfe {
let mut t_0: Tstrata_types_Principal;
let mut t_1: Tstrata_types_Timestamp;
let mut t_2: Tstrata_types_Result_41d419d2;
let mut t_5: Arc<dyn Fn(u8) -> Tstrata_types_Record>;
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
let mut t_0: Tstrata_types_Principal;
let mut t_1: Tstrata_types_Timestamp;
let mut t_2: Tstrata_types_Result_c4a3b3f7;
let mut t_4: Arc<dyn Fn(u8) -> u8>;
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
let mut t_0: u32;
let mut t_1: Tstrata_types_Result_ead41353;
let mut r_81: Tstd_Tuple2_00b809ce;
t_0 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_1 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0.f_0.clone(), a1.f_1, a2, t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_2: Arc<Vec<Tstrata_types_Record>>;
let mut t_3: Tstrata_types_Result_ead41353;
let mut t_4: Tstd_Tuple2_16e3b55b;
let mut t_5: Tstd_Tuple2_16e3b55b;
let mut t_7: u64;
let mut t_8: u64;
let mut r_78: Tstd_Tuple2_00b809ce;
v_2 = __f0;
t_3 = k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e();
t_4 = Tstd_Tuple2_16e3b55b { f_0: t_3, f_1: a0 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.Reader.window");
let mut t_6: Tstrata_types_Record;
let mut r_21: Tstd_Tuple2_16e3b55b;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_2[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Record>>;
let mut t_11: Tstd_Tuple2_ce3ae208;
let mut r_19: Tstd_Tuple2_16e3b55b;
v_10 = __f0.clone();
t_11 = k_strata_kernel_query_plan_Reader_visible_84210cb8_u(t_5.f_1, t_6.clone());
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_12: u8;
let mut r_16: Tstd_Tuple2_16e3b55b;
v_12 = __f0;
if (v_12) != 0 {
let mut t_13: Arc<Vec<Tstrata_types_Record>>;
let mut t_14: Tstrata_types_Result_ead41353;
t_13 = { let mut __t = v_10; let __v = t_6; __nm_push("strata.kernel.query_plan.Reader.window", &mut __t, __v); __t };
t_14 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_13)) };
r_16 = Tstd_Tuple2_16e3b55b { f_0: t_14, f_1: t_11.f_1 };
} else {
let mut t_15: Tstrata_types_Result_ead41353;
t_15 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_10)) };
r_16 = Tstd_Tuple2_16e3b55b { f_0: t_15, f_1: t_11.f_1 };
}
r_19 = r_16;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_17: Tstrata_types_DomainError;
let mut t_18: Tstrata_types_Result_ead41353;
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
let mut v_22: Arc<Vec<Tstrata_types_Record>>;
let mut x_23: Big;
let mut x_24: Big;
let mut t_25: u32;
let mut x_26: Big;
let mut x_27: Big;
let mut t_28: u8;
let mut r_33: Tstd_Option_9c2dd50d;
let mut x_34: Tstd_Option_9c2dd50d;
let mut t_35: Big;
let mut t_36: u8;
let mut t_37: u8;
let mut t_38: u8;
let mut r_47: Tstd_Option_05b8896e;
let mut x_48: Tstd_Option_05b8896e;
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: Big;
let mut x_52: Arc<Vec<Tstrata_types_Record>>;
let mut t_53: Tstrata_types_Result_ead41353;
let mut t_54: Tstd_Tuple2_16e3b55b;
let mut t_55: Tstd_Tuple2_16e3b55b;
let mut t_57: u64;
let mut t_58: u64;
let mut r_75: Tstd_Tuple2_00b809ce;
v_22 = __f0;
x_23 = __nm_bofu(((a3) as u128));
x_24 = __nm_bofu((((v_2.len() as u64)) as u128));
t_25 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
x_26 = __nm_bofu(((t_25) as u128));
x_27 = __nm_bofu((((v_22.len() as u64)) as u128));
t_28 = __nm_beq(x_24.clone(), x_26);
if (t_28) != 0 {
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Tstrata_types_Record;
t_29 = Big::S(1i64);
t_30 = __nm_bsub(x_24, t_29);
t_31 = __nm_bofu((((v_2.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*{"array: out of bounds"});
} else {
}
t_32 = {v_2}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
r_33 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_32.f_0)) };
} else {
r_33 = __nm_c0dea5eb309ec0d97();
}
x_34 = r_33;
t_35 = Big::S(0i64);
t_36 = __nm_blt(t_35, x_23.clone());
t_37 = __nm_blt(x_23.clone(), x_27.clone());
t_38 = ((t_36) & (t_37));
if (t_38) != 0 {
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Tstrata_types_Record;
let mut t_43: Tstrata_types_PageCursor;
t_39 = Big::S(1i64);
t_40 = __nm_bsub(x_23.clone(), t_39);
t_41 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (__nm_ble(t_41, t_40.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.Reader.window", &*{"array: out of bounds"});
} else {
}
t_42 = v_22[__nm_ix(((__nm_btos(t_40)) as u64))].clone();
t_43 = Tstrata_types_PageCursor { v: Arc::new(__nm_Tstrata_types_PageCursor::C0(t_42.f_0)) };
r_47 = Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C1(t_43)) };
} else {
let mut r_46: Tstd_Option_05b8896e;
{ let __nm_s = x_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_46 = __nm_c4c7638dc76247297();
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_44: Tstrata_types_RecordId;
let mut t_45: Tstrata_types_PageCursor;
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
__nm_fail("strata.kernel.query_plan.Reader.window", &*{"array: out of bounds"});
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
let mut t_56: Tstrata_types_Record;
let mut r_69: Tstd_Tuple2_16e3b55b;
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = x_52[__nm_ix(t_57)].clone();
{ let __nm_s = t_55.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_60: Arc<Vec<Tstrata_types_Record>>;
let mut t_61: Tstd_Tuple2_f9962bfe;
let mut r_67: Tstd_Tuple2_16e3b55b;
v_60 = __f0.clone();
t_61 = k_strata_kernel_query_plan_Reader_shown_46474f87_u(t_55.f_1, t_56);
{ let __nm_s = t_61.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_62: Tstrata_types_Record;
let mut t_63: Arc<Vec<Tstrata_types_Record>>;
let mut t_64: Tstrata_types_Result_ead41353;
v_62 = __f0;
t_63 = { let mut __t = v_60; let __v = v_62; __nm_push("strata.kernel.query_plan.Reader.window", &mut __t, __v); __t };
t_64 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_63)) };
r_67 = Tstd_Tuple2_16e3b55b { f_0: t_64, f_1: t_61.f_1 };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_65: Tstrata_types_DomainError;
let mut t_66: Tstrata_types_Result_ead41353;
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
let mut v_70: Arc<Vec<Tstrata_types_Record>>;
let mut t_71: Tstd_Tuple2_40a9dfb6;
let mut t_72: Tstrata_types_Result_b82adcc2;
v_70 = __f0;
t_71 = Tstd_Tuple2_40a9dfb6 { f_0: v_70, f_1: x_48 };
t_72 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_71)) };
r_75 = Tstd_Tuple2_00b809ce { f_0: t_72, f_1: t_55.f_1 };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_73: Tstrata_types_DomainError;
let mut t_74: Tstrata_types_Result_b82adcc2;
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
let mut v_76: Tstrata_types_DomainError;
let mut t_77: Tstrata_types_Result_b82adcc2;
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
let mut v_79: Tstrata_types_DomainError;
let mut t_80: Tstrata_types_Result_b82adcc2;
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

fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e() -> Tstrata_types_Result_ead41353 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e, k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e__nm_init)) }

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_51a4190c {
let mut r_155: Tstd_Option_51a4190c;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_11: Tstrata_types_CmpOp;
let mut v_12: Tstrata_types_Expr;
let mut v_13: Tstrata_types_Expr;
let mut x_14: Tstd_Option_ac72a09a;
let mut x_15: Tstd_Option_ac72a09a;
let mut r_51: Tstd_Option_51a4190c;
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
x_14 = k_strata_kernel_query_plan_field_of_55b3a04b(v_12.clone());
x_15 = k_strata_kernel_query_plan_field_of_55b3a04b(v_13.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_32: Tstd_Option_51a4190c;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Tstd_Option_e957be88;
let mut r_31: Tstd_Option_51a4190c;
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_12, a1);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_31 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
let mut v_18: Tstrata_kernel_query_plan_Operand;
let mut x_19: Tstrata_types_CmpOp;
let mut r_30: Tstd_Option_51a4190c;
v_18 = __f0;
x_19 = k_strata_kernel_query_plan_flip_d1a56db3(v_11);
{ let __nm_s = x_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_20: Tstrata_kernel_query_plan_Atom;
let mut t_21: Tstd_Tuple2_059acdc9;
t_20 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_18)) };
t_21 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_20 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_21)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_30 = __nm_ca05056f23871c564();
}
_ => {
let mut t_22: Tstrata_kernel_query_plan_Atom;
let mut t_23: Tstd_Tuple2_059acdc9;
t_22 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_23 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_22 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_23)) };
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
let mut v_33: Arc<String>;
let mut r_50: Tstd_Option_51a4190c;
v_33 = __f0;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_34: Tstd_Option_e957be88;
let mut r_48: Tstd_Option_51a4190c;
t_34 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_13, a1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_48 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
let mut v_35: Tstrata_kernel_query_plan_Operand;
let mut x_36: Tstrata_types_CmpOp;
let mut r_47: Tstd_Option_51a4190c;
v_35 = __f0;
x_36 = v_11;
{ let __nm_s = x_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_37: Tstrata_kernel_query_plan_Atom;
let mut t_38: Tstd_Tuple2_059acdc9;
t_37 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_35)) };
t_38 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_37 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_38)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_47 = __nm_ca05056f23871c564();
}
_ => {
let mut t_39: Tstrata_kernel_query_plan_Atom;
let mut t_40: Tstd_Tuple2_059acdc9;
t_39 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_40 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_39 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_40)) };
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
r_50 = __nm_ca05056f23871c564();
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
let mut v_52: Tstrata_types_Expr;
let mut v_53: Tstrata_types_Expr;
let mut x_54: Tstd_Option_ac72a09a;
let mut r_127: Tstd_Option_51a4190c;
v_52 = __f0;
v_53 = __f1;
x_54 = k_strata_kernel_query_plan_field_of_55b3a04b(v_52);
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_127 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_55: Arc<String>;
let mut r_126: Tstd_Option_51a4190c;
v_55 = __f0;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_56: Tstrata_types_Value;
let mut r_77: Tstd_Option_51a4190c;
v_56 = __f0;
{ let __nm_s = v_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_62: Arc<Vec<Tstrata_types_Value>>;
let mut t_71: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut x_72: u8;
let mut r_76: Tstd_Option_51a4190c;
v_62 = __f0;
t_71 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_72 = k_std_array_all_5c74c297_u(t_71, v_62.clone());
if (x_72) != 0 {
let mut t_73: Tstrata_kernel_query_plan_Probe;
let mut t_74: Tstrata_kernel_query_plan_Atom;
let mut t_75: Tstd_Tuple2_059acdc9;
t_73 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C1(v_62)) };
t_74 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_73)) };
t_75 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_74 };
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_75)) };
} else {
r_76 = __nm_ca05056f23871c564();
}
r_77 = r_76;
}
_ => {
r_77 = __nm_ca05056f23871c564();
}
}
}
r_126 = r_77;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_83: Arc<String>;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: u8;
let mut r_89: Tstd_Option_51a4190c;
v_83 = __f0;
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_std_set_has_d3ea80de_u(t_84, a1.f_3, v_83.clone());
if (t_85) != 0 {
let mut t_86: Tstrata_kernel_query_plan_Probe;
let mut t_87: Tstrata_kernel_query_plan_Atom;
let mut t_88: Tstd_Tuple2_059acdc9;
t_86 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C2(v_83)) };
t_87 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_86)) };
t_88 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_87 };
r_89 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_88)) };
} else {
r_89 = __nm_ca05056f23871c564();
}
r_126 = r_89;
}
_ => {
r_126 = __nm_ca05056f23871c564();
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
_ => {
r_155 = __nm_ca05056f23871c564();
}
}
}
return r_155;
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(mut a0: Tstrata_types_Value) -> u8 {
let mut r_70: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
r_70 = 0u8;
}
_ => {
r_70 = 1u8;
}
}
}
return r_70;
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

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u(mut a0: Tstrata_types_Expr, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<Vec<Tstrata_types_Expr>> {
let mut r_74: Arc<Vec<Tstrata_types_Expr>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
v_0 = __f0;
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(v_0)) };
r_74 = { let mut __t = a1; let __v = t_1; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Tstrata_types_Scope;
let mut v_3: Arc<String>;
let mut t_4: Tstrata_types_Expr;
v_2 = __f0;
v_3 = __f1;
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_74 = { let mut __t = a1; let __v = t_4; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_5: Tstrata_types_Scope;
let mut v_6: Arc<String>;
let mut v_7: Arc<String>;
let mut t_8: Tstrata_types_Expr;
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_5, v_6, v_7)) };
r_74 = { let mut __t = a1; let __v = t_8; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Tstrata_types_Expr;
v_9 = __f0;
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_9)) };
r_74 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
let mut t_11: Tstrata_types_Expr;
t_11 = __nm_cd73a0f4de3d891cc();
r_74 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C5 => {
let mut t_12: Tstrata_types_Expr;
t_12 = __nm_c8980303cc5222626();
r_74 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_13: Tstrata_types_RoleId;
let mut t_14: Tstrata_types_Expr;
v_13 = __f0;
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_13)) };
r_74 = { let mut __t = a1; let __v = t_14; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_15: Tstrata_types_Expr;
let mut t_16: Tstrata_types_Expr;
v_15 = __f0;
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_15)) };
r_74 = { let mut __t = a1; let __v = t_16; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_17: Arc<Vec<Tstrata_types_Expr>>;
let mut t_18: Arc<Vec<Tstrata_types_Expr>>;
let mut t_20: u64;
let mut t_21: u64;
v_17 = __f0;
t_18 = a1;
t_20 = 0u64;
t_21 = (v_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.query_plan.conjuncts");
let mut t_19: Tstrata_types_Expr;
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
let mut v_23: Arc<Vec<Tstrata_types_Expr>>;
let mut t_24: Tstrata_types_Expr;
v_23 = __f0;
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_23)) };
r_74 = { let mut __t = a1; let __v = t_24; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_25: Tstrata_types_CmpOp;
let mut v_26: Tstrata_types_Expr;
let mut v_27: Tstrata_types_Expr;
let mut t_28: Tstrata_types_Expr;
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
t_28 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_25, v_26, v_27)) };
r_74 = { let mut __t = a1; let __v = t_28; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_29: Tstrata_types_Expr;
let mut v_30: Tstrata_types_Expr;
let mut t_31: Tstrata_types_Expr;
v_29 = __f0;
v_30 = __f1;
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_29, v_30)) };
r_74 = { let mut __t = a1; let __v = t_31; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_32: Tstrata_types_Expr;
let mut t_33: Tstrata_types_Expr;
v_32 = __f0;
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_32)) };
r_74 = { let mut __t = a1; let __v = t_33; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_34: Tstrata_types_Expr;
let mut t_35: Tstrata_types_Expr;
v_34 = __f0;
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_34)) };
r_74 = { let mut __t = a1; let __v = t_35; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_36: Tstrata_types_Expr;
let mut t_37: Tstrata_types_Expr;
v_36 = __f0;
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_36)) };
r_74 = { let mut __t = a1; let __v = t_37; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_38: Tstrata_types_Expr;
let mut v_39: Tstrata_types_Expr;
let mut t_40: Tstrata_types_Expr;
v_38 = __f0;
v_39 = __f1;
t_40 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_38, v_39)) };
r_74 = { let mut __t = a1; let __v = t_40; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_41: Tstrata_types_Expr;
let mut v_42: Tstrata_types_Expr;
let mut t_43: Tstrata_types_Expr;
v_41 = __f0;
v_42 = __f1;
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_41, v_42)) };
r_74 = { let mut __t = a1; let __v = t_43; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_44: Tstrata_types_Expr;
let mut t_45: Tstrata_types_Expr;
v_44 = __f0;
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_44)) };
r_74 = { let mut __t = a1; let __v = t_45; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_46: Tstrata_types_Expr;
let mut t_47: Tstrata_types_Expr;
v_46 = __f0;
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_46)) };
r_74 = { let mut __t = a1; let __v = t_47; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_48: Tstrata_types_Expr;
let mut t_49: Tstrata_types_Expr;
v_48 = __f0;
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_48)) };
r_74 = { let mut __t = a1; let __v = t_49; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_50: Tstrata_types_Expr;
let mut v_51: Tstrata_types_Expr;
let mut v_52: Tstrata_types_Expr;
let mut v_53: Tstrata_types_Expr;
let mut t_54: Tstrata_types_Expr;
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
v_53 = __f3;
t_54 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_50, v_51, v_52, v_53)) };
r_74 = { let mut __t = a1; let __v = t_54; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_55: Tstrata_types_Expr;
let mut v_56: Tstrata_types_Expr;
let mut v_57: Tstrata_types_Expr;
let mut t_58: Tstrata_types_Expr;
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_55, v_56, v_57)) };
r_74 = { let mut __t = a1; let __v = t_58; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_59: Tstrata_types_ArithOp;
let mut v_60: Tstrata_types_Expr;
let mut v_61: Tstrata_types_Expr;
let mut t_62: Tstrata_types_Expr;
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_59, v_60, v_61)) };
r_74 = { let mut __t = a1; let __v = t_62; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_63: Tstrata_types_Expr;
let mut v_64: Tstrata_types_Expr;
let mut t_65: Tstrata_types_Expr;
v_63 = __f0;
v_64 = __f1;
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_63, v_64)) };
r_74 = { let mut __t = a1; let __v = t_65; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_66: Tstrata_types_DurationUnit;
let mut v_67: Tstrata_types_Expr;
let mut t_68: Tstrata_types_Expr;
v_66 = __f0;
v_67 = __f1;
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_66, v_67)) };
r_74 = { let mut __t = a1; let __v = t_68; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_69: Tstrata_types_Expr;
let mut v_70: Tstrata_types_Expr;
let mut t_71: Tstrata_types_Expr;
v_69 = __f0;
v_70 = __f1;
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_69, v_70)) };
r_74 = { let mut __t = a1; let __v = t_71; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_72: Tstrata_types_Expr;
let mut t_73: Tstrata_types_Expr;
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

pub fn k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd, k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd__nm_init)) }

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
__nm_fail("strata.kernel.query_plan.estimate", &*{"u64 out of range"});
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
__nm_fail("strata.kernel.query_plan.estimate", &*{"division by zero"});
} else {
}
t_38 = __nm_bediv(t_36, t_37);
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_38.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{"u64 out of range"});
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
__nm_fail("strata.kernel.query_plan.estimate", &*{"division by zero"});
} else {
}
t_95 = __nm_bediv(t_93, t_94);
if (((__nm_blt(t_95.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_95.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{"u64 out of range"});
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
t_42 = __nm_c9a93ecca2af2ec5d();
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
r_49 = __nm_c9a93ecca2af2ec5d();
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
__nm_fail("strata.kernel.query_plan.estimate", &*{"division by zero"});
} else {
}
t_56 = __nm_bediv(t_54, t_55);
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{"u64 out of range"});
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
t_67 = __nm_c9a93ecca2af2ec5d();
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
r_74 = __nm_c9a93ecca2af2ec5d();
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
__nm_fail("strata.kernel.query_plan.estimate", &*{"division by zero"});
} else {
}
t_81 = __nm_bediv(t_79, t_80);
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_81.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{"u64 out of range"});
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
__nm_fail("strata.kernel.query_plan.estimate", &*{"division by zero"});
} else {
}
t_88 = __nm_bediv(t_86, t_87);
t_89 = __nm_bmul(t_85, t_88);
t_90 = k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd();
t_91 = k_std_int_min_dc475d91_u(t_89, t_90);
if (((__nm_blt(t_91.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_91.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.estimate", &*{"u64 out of range"});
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

pub fn k_strata_kernel_query_plan_fetch_c93eca5f_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_StateNeed) -> Tstrata_types_Result_ead41353 {
let mut t_0: u8;
let mut r_40: Tstrata_types_Result_ead41353;
t_0 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, a1.clone());
if (t_0) != 0 {
let mut r_38: Arc<Vec<Tstrata_types_Record>>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_13: Tstrata_types_ObjectTypeId;
let mut v_14: Tstrata_types_FieldId;
let mut v_15: Tstrata_types_IndexBound;
let mut v_16: Tstrata_types_IndexBound;
let mut v_17: u8;
let mut v_18: Tstd_Option_7793767e;
let mut v_19: u32;
let mut t_20: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_21: Tstd_Map_4bb70482;
let mut t_22: Tstd_Option_91f6afcc;
let mut r_24: Arc<Vec<Tstrata_types_Record>>;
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
let mut v_23: Tstd_Map_b6bfd7da;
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
let mut v_25: Tstrata_types_ObjectTypeId;
let mut v_26: Tstrata_types_FieldId;
let mut v_27: Tstrata_types_Value;
let mut v_28: Arc<String>;
let mut v_29: u8;
let mut v_30: Tstd_Option_7793767e;
let mut v_31: u32;
let mut t_32: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_33: Tstd_Map_4bb70482;
let mut t_34: Tstd_Option_91f6afcc;
let mut r_36: Arc<Vec<Tstrata_types_Record>>;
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
let mut v_35: Tstd_Map_b6bfd7da;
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
_ => {
r_38 = k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b();
}
}
}
r_40 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(r_38)) };
} else {
let mut t_39: Tstrata_types_DomainError;
t_39 = k_strata_kernel_rules_insufficient_f1fa08ec(a1);
r_40 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_39)) };
}
return r_40;
}

fn k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b() -> Arc<Vec<Tstrata_types_Record>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b, k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b__nm_init)) }

pub fn k_strata_kernel_query_plan_field_of_55b3a04b(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut r_43: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Arc<String>;
v_2 = __f1;
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
_ => {
r_43 = __nm_ce976b50b3a22bcf2();
}
}
}
return r_43;
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_CmpOp {
let mut r_0: Tstrata_types_CmpOp;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = __nm_c39be7b67c33bbd00();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = __nm_c948c4bcc47824dab();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = __nm_cd97ee056c543aca5();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = __nm_c4d585f84faff0289();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = __nm_c4dc67e8346867aff();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = __nm_c079952335442a15b();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
'l_tail: loop {
__nm_tick("strata.kernel.query_plan.followed");
let mut r_66: Tstd_Set_284063f7;
let mut tcp_a0: Tstrata_types_Expr;
let mut tcp_a1: Tstd_Set_284063f7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_4: Arc<String>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_4 = __f1;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_66 = k_std_set_insert_9d1a40e7_u(t_6, a1, v_4);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_9: Tstrata_types_Expr;
v_9 = __f0;
tcp_a0 = v_9;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Expr>>;
v_10 = __f0;
r_66 = k_strata_kernel_query_plan_followed_b0f2dfe6_u_o0(a1, v_10);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_16: Arc<Vec<Tstrata_types_Expr>>;
v_16 = __f0;
r_66 = k_strata_kernel_query_plan_followed_b0f2dfe6_u_o1(a1, v_16);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_23: Tstrata_types_Expr;
let mut v_24: Tstrata_types_Expr;
let mut x_25: Tstd_Set_284063f7;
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
let mut v_26: Tstrata_types_Expr;
let mut v_27: Tstrata_types_Expr;
let mut x_28: Tstd_Set_284063f7;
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
let mut v_29: Tstrata_types_Expr;
v_29 = __f0;
tcp_a0 = v_29;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_30: Tstrata_types_Expr;
v_30 = __f0;
tcp_a0 = v_30;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_31: Tstrata_types_Expr;
v_31 = __f0;
tcp_a0 = v_31;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_32: Tstrata_types_Expr;
let mut v_33: Tstrata_types_Expr;
let mut x_34: Tstd_Set_284063f7;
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
let mut v_35: Tstrata_types_Expr;
let mut v_36: Tstrata_types_Expr;
let mut x_37: Tstd_Set_284063f7;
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
let mut v_38: Tstrata_types_Expr;
v_38 = __f0;
tcp_a0 = v_38;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_39: Tstrata_types_Expr;
v_39 = __f0;
tcp_a0 = v_39;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_40: Tstrata_types_Expr;
v_40 = __f0;
tcp_a0 = v_40;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_41: Tstrata_types_Expr;
let mut v_42: Tstrata_types_Expr;
let mut v_43: Tstrata_types_Expr;
let mut v_44: Tstrata_types_Expr;
let mut x_45: Tstd_Set_284063f7;
let mut x_46: Tstd_Set_284063f7;
let mut x_47: Tstd_Set_284063f7;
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
let mut v_48: Tstrata_types_Expr;
let mut v_49: Tstrata_types_Expr;
let mut v_50: Tstrata_types_Expr;
let mut x_51: Tstd_Set_284063f7;
let mut x_52: Tstd_Set_284063f7;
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
let mut v_54: Tstrata_types_Expr;
let mut v_55: Tstrata_types_Expr;
let mut x_56: Tstd_Set_284063f7;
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
let mut v_57: Tstrata_types_Expr;
let mut v_58: Tstrata_types_Expr;
let mut x_59: Tstd_Set_284063f7;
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
let mut v_61: Tstrata_types_Expr;
v_61 = __f1;
tcp_a0 = v_61;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_62: Tstrata_types_Expr;
let mut v_63: Tstrata_types_Expr;
let mut x_64: Tstd_Set_284063f7;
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
let mut v_65: Tstrata_types_Expr;
v_65 = __f0;
tcp_a0 = v_65;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
r_66 = a1;
}
}
}
return r_66;
}
}

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u_o0(mut a1: Tstd_Set_284063f7, mut v_10: Arc<Vec<Tstrata_types_Expr>>) -> Tstd_Set_284063f7 {
let mut t_11: Tstd_Set_284063f7;
let mut t_13: u64;
let mut t_14: u64;
let mut r_66: Tstd_Set_284063f7;
t_11 = a1;
t_13 = 0u64;
t_14 = (v_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.query_plan.followed");
let mut t_12: Tstrata_types_Expr;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = v_10[__nm_ix(t_13)].clone();
t_11 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_12, t_11);
t_13 = (t_13).wrapping_add(1u64);
}
r_66 = t_11;
return r_66;
}

pub fn k_strata_kernel_query_plan_followed_b0f2dfe6_u_o1(mut a1: Tstd_Set_284063f7, mut v_16: Arc<Vec<Tstrata_types_Expr>>) -> Tstd_Set_284063f7 {
let mut t_17: Tstd_Set_284063f7;
let mut t_19: u64;
let mut t_20: u64;
let mut r_66: Tstd_Set_284063f7;
t_17 = a1;
t_19 = 0u64;
t_20 = (v_16.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.query_plan.followed");
let mut t_18: Tstrata_types_Expr;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = v_16[__nm_ix(t_19)].clone();
t_17 = k_strata_kernel_query_plan_followed_b0f2dfe6_u(t_18, t_17);
t_19 = (t_19).wrapping_add(1u64);
}
r_66 = t_17;
return r_66;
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
r_1 = __nm_c63b58db0ea682dc4();
}
__nm_Tstd_Ordering::C1 => {
r_1 = __nm_cd61bfcc30a3c7c2a();
}
__nm_Tstd_Ordering::C2 => {
r_1 = __nm_c4406cf77e749bec8();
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
let mut t_3: Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394>;
let mut t_4: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_5: u64;
let mut t_6: u64;
let mut x_8: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8>;
let mut x_22: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_30: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>>;
let mut x_31: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut x_37: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_39: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>;
let mut t_40: Arc<Vec<Tstrata_types_Record>>;
let mut t_41: u64;
let mut t_42: u64;
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Tuple2_441a7394 { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394>) };
t_4 = Arc::new(Vec::<Tstd_Tuple2_441a7394>::new());
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.query_plan.index_page");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(t_3.clone()))(a0[__nm_ix(t_5)].clone()); __nm_push("strata.kernel.query_plan.index_page", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
x_8 = t_4;
t_21 = { let __c0 = a2; let __c1 = a3; let __c2 = a5; let __c3 = a4; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> u8 { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8>) };
x_22 = k_std_array_filter_0e60150a_u(t_21, x_8);
t_30 = { let __c0 = a4; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_23(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>>) };
x_31 = k_std_array_sort_97bb3d51_u(t_30, x_22);
t_32 = Big::S(0i64);
t_33 = __nm_bofu(((a6) as u128));
t_34 = __nm_bofu((((x_31.len() as u64)) as u128));
t_35 = k_std_int_min_dc475d91_u(t_33, t_34);
t_36 = __nm_bofu((((x_31.len() as u64)) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(t_36.clone(), t_32.clone())) | (__nm_blt(__nm_bsub(t_36.clone(), t_32.clone()), t_35.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.index_page", &*{"array: out of bounds"});
} else {
}
x_37 = __nm_arr_slice("strata.kernel.query_plan.index_page", x_31, ((__nm_btos(t_32)) as u64), ((__nm_btos(t_35)) as u64));
t_39 = { (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Tstrata_types_Record { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_38(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>) };
t_40 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_41 = 0u64;
t_42 = (x_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.query_plan.index_page");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
{ let __v = (&*(t_39.clone()))(x_37[__nm_ix(t_41)].clone()); __nm_push("strata.kernel.query_plan.index_page", &mut t_40, __v); }
t_41 = (t_41).wrapping_add(1u64);
}
return t_40;
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_0(mut cp_1: Tstrata_types_FieldId, mut a0: Tstrata_types_Record) -> Tstd_Tuple2_441a7394 {
let mut t_2: Tstrata_types_Value;
t_2 = k_strata_kernel_state_Record_get_4ef205d7_u(a0.clone(), cp_1);
return Tstd_Tuple2_441a7394 { f_0: t_2, f_1: a0 };
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_23(mut cp_29: u8, mut a0: Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_29; (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Tstd_Ordering { k_strata_kernel_query_plan_index_page_b3ecd293_u_l_24(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_24(mut cp_25: Tstd_Tuple2_441a7394, mut cp_28: u8, mut a0: Tstd_Tuple2_441a7394) -> Tstd_Ordering {
let mut t_26: Tstrata_types_RecordId;
let mut t_27: Tstrata_types_RecordId;
t_26 = cp_25.f_1.f_0;
t_27 = a0.f_1.f_0;
return k_strata_kernel_query_plan_index_cmp_21965ad2_u(cp_25.f_0, t_26, a0.f_0, t_27, cp_28);
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_38(mut a0: Tstd_Tuple2_441a7394) -> Tstrata_types_Record {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_index_page_b3ecd293_u_l_9(mut cp_11: Tstrata_types_IndexBound, mut cp_12: Tstrata_types_IndexBound, mut cp_14: Tstd_Option_7793767e, mut cp_17: u8, mut a0: Tstd_Tuple2_441a7394) -> u8 {
let mut t_10: u8;
let mut r_20: u8;
t_10 = k_strata_kernel_query_plan_scalar_669f4979(a0.f_0.clone());
if (t_10) != 0 {
let mut t_13: u8;
let mut r_19: u8;
t_13 = k_strata_kernel_query_plan_within_a5d8d58c_u(a0.f_0.clone(), cp_11, cp_12);
if (t_13) != 0 {
let mut r_18: u8;
{ let __nm_s = cp_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_18 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_15: Tstrata_types_IndexPosition;
let mut t_16: Tstrata_types_RecordId;
v_15 = __f0;
t_16 = a0.f_1.f_0;
r_18 = k_strata_kernel_query_plan_is_after_e127fd68_u(a0.f_0, t_16, v_15, cp_17);
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
return r_20;
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_567d44e7 {
let mut x_0: u8;
let mut r_44: Tstrata_types_Result_567d44e7;
x_0 = k_std_str_starts_with_27c40306_u(a1.clone(), __nm_t4a083b85c2f932cb());
if (x_0) != 0 {
let mut t_1: Arc<String>;
t_1 = __nm_cat(a1, &*{" is a system attribute, which the record index does not hold"});
r_44 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_1)) };
} else {
let mut x_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_20: u8;
let mut r_43: Tstrata_types_Result_567d44e7;
x_2 = k_std_str_char_len_96e96389(a1.clone());
t_3 = Big::S(1i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_20 = 0u8;
} else {
let mut t_5: Big;
let mut t_6: u8;
let mut r_19: u8;
t_5 = Big::S(64i64);
t_6 = __nm_blt(t_5, x_2);
if (t_6) != 0 {
r_19 = 0u8;
} else {
let mut t_7: Big;
let mut t_8: u32;
let mut t_9: u8;
let mut r_18: u8;
t_7 = Big::S(0i64);
t_8 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_7);
t_9 = k_std_char_is_ascii_lower_bf9a6c9e(t_8);
if (t_9) != 0 {
let mut t_17: Arc<dyn Fn(u32) -> u8>;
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
let mut x_21: Tstrata_types_FieldId;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_23: Tstd_Option_0e9265c3;
let mut r_41: Tstrata_types_Result_567d44e7;
x_21 = Tstrata_types_FieldId { f_0: a1.clone() };
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_23 = k_std_map_get_57f6cd71_u(t_22, a0.f_2, x_21.clone());
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_24 = a0.f_0.f_0;
t_25 = __nm_cat(__nm_t4539b6b32416426e(), &*{t_24});
t_26 = __nm_cat(a1, &*{t_25});
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_26)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_27: Tstrata_types_FieldDef;
let mut r_40: Tstrata_types_Result_567d44e7;
v_27 = __f0;
{ let __nm_s = v_27.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
let mut r_34: u8;
let mut r_37: Tstrata_types_Result_567d44e7;
{ let __nm_s = v_27.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_34 = 1u8;
}
_ => {
r_34 = 0u8;
}
}
}
if (r_34) != 0 {
let mut t_35: Arc<String>;
t_35 = __nm_cat(a1, &*{" is a list field, whose index holds its items, not its value"});
r_37 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_35)) };
} else {
let mut t_36: Tstd_Tuple2_0a298ea2;
t_36 = Tstd_Tuple2_0a298ea2 { f_0: x_21, f_1: v_27 };
r_37 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C0(t_36)) };
}
r_40 = r_37;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_39: Arc<String>;
t_39 = __nm_cat(a1, &*{" has a read condition, and candidates taken from its index would show through the order and the page boundaries what a reader may not read"});
r_40 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_39)) };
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
r_43 = r_41;
} else {
let mut t_42: Arc<String>;
t_42 = __nm_cat(a1, &*{" is not a field name"});
r_43 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_42)) };
}
r_44 = r_43;
}
return r_44;
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_l_10(mut a0: u32) -> u8 {
let mut t_11: u8;
let mut r_16: u8;
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_11) != 0 {
r_16 = 1u8;
} else {
let mut t_12: u8;
let mut r_15: u8;
t_12 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_12) != 0 {
r_15 = 1u8;
} else {
let mut t_13: Big;
let mut t_14: Big;
t_13 = k_std_char_code_b1b749bb(a0);
t_14 = Big::S(95i64);
r_15 = __nm_beq(t_13, t_14);
}
r_16 = r_15;
}
return r_16;
}

pub fn k_strata_kernel_query_plan_is_after_e127fd68_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_RecordId, mut a2: Tstrata_types_IndexPosition, mut a3: u8) -> u8 {
let mut x_0: Tstd_Ordering;
let mut t_1: Tstd_Ordering;
x_0 = k_strata_kernel_query_plan_index_cmp_21965ad2_u(a0, a1, a2.f_0, a2.f_1, a3);
t_1 = __nm_c63b58db0ea682dc4();
return k_std_Ordering_eq_f93106f1_u(x_0, t_1);
}

pub fn k_strata_kernel_query_plan_keyable_0352fa7a(mut a0: Tstrata_types_Value) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
t_0 = k_strata_kernel_limits_encoded_len_e589fe17(a0);
t_1 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
return __nm_ble(t_0, t_1);
}

pub fn k_strata_kernel_query_plan_list_streams_b3851882(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Tstrata_kernel_query_plan_Resolved {
let mut t_13: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut x_14: u8;
let mut r_35: Tstrata_kernel_query_plan_Resolved;
t_13 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_list_streams_b3851882_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_14 = k_std_array_any_8ead2542_u(t_13, a0.clone());
if (x_14) != 0 {
r_35 = __nm_ca4590ecef211bce0();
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
r_34 = __nm_c6a0499dae2158113();
} else {
let mut t_24: Big;
let mut t_25: u8;
let mut r_33: Tstrata_kernel_query_plan_Resolved;
t_24 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_25 = __nm_blt(t_24, x_21);
if (t_25) != 0 {
r_33 = __nm_ca4590ecef211bce0();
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

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_e957be88 {
let mut r_50: Tstd_Option_e957be88;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: u8;
let mut r_3: Tstd_Option_e957be88;
v_0 = __f0;
t_1 = k_strata_kernel_query_plan_scalar_669f4979(v_0.clone());
if (t_1) != 0 {
let mut t_2: Tstrata_kernel_query_plan_Operand;
t_2 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(v_0)) };
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_2)) };
} else {
r_3 = __nm_cf22da2df691ccc87();
}
r_50 = r_3;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: u8;
let mut r_13: Tstd_Option_e957be88;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_d3ea80de_u(t_10, a1.f_3, v_9.clone());
if (t_11) != 0 {
let mut t_12: Tstrata_kernel_query_plan_Operand;
t_12 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C1(v_9)) };
r_13 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_12)) };
} else {
r_13 = __nm_cf22da2df691ccc87();
}
r_50 = r_13;
}
__nm_Tstrata_types_Expr::C5 => {
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d();
}
_ => {
r_50 = __nm_cf22da2df691ccc87();
}
}
}
return r_50;
}

fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init() -> Tstd_Option_e957be88 {
let mut t_0: Tstrata_kernel_query_plan_Operand;
t_0 = __nm_ccf7bdee992812be3();
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d() -> Tstd_Option_e957be88 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d, k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init)) }

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u(mut a0: Tstrata_kernel_query_plan_Operand, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstd_Option_c822ccc5 {
let mut r_11: Tstd_Option_c822ccc5;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_11 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_3: Tstd_Option_c822ccc5;
let mut r_5: Tstrata_types_Value;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_ede6dc89_u(t_2, a1, v_1);
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_5 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_4: Tstrata_types_Value;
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
let mut r_10: Tstd_Option_c822ccc5;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_661ee55f::C0 => {
r_10 = __nm_c12b78aca4344a45f();
}
__nm_Tstd_Option_661ee55f::C1(__f0) => {
let mut v_6: Tstrata_types_Principal;
let mut r_9: Tstd_Option_c822ccc5;
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_7: Tstrata_types_PrincipalId;
let mut t_8: Tstrata_types_Value;
v_7 = __f0;
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_7.f_0)) };
r_9 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
}
_ => {
r_9 = k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3();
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

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3() -> Tstd_Option_c822ccc5 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3, k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init)) }

pub fn k_strata_kernel_query_plan_order_value_711cfc0d_u(mut a0: Tstrata_types_Record, mut a1: Arc<String>) -> Tstrata_types_Value {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstrata_types_Result_862bda5f;
let mut r_4: Tstrata_types_Value;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
t_1 = k_strata_kernel_expr_attribute_c35d369f_u(t_0, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_2: Tstrata_types_Value;
v_2 = __f0;
r_4 = v_2;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_4 = __nm_c053eefea213274eb();
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: u8;
let mut t_1: u8;
let mut t_2: u8;
let mut r_18: Tstrata_types_Result_6525f067;
t_0 = __nm_seq(&*{a1.as_str()}, &*{"$created_at"});
t_1 = __nm_seq(&*{a1.as_str()}, &*{"$updated_at"});
t_2 = ((t_0) | (t_1));
if (t_2) != 0 {
r_18 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
let mut t_3: u8;
let mut r_17: Tstrata_types_Result_6525f067;
t_3 = k_std_str_starts_with_27c40306_u(a1.clone(), __nm_t4a083b85c2f932cb());
if (t_3) != 0 {
let mut t_4: Arc<String>;
t_4 = __nm_cat(a1, &*{" is a system attribute the pair index does not order by (it orders by $created_at, $updated_at and integer and time fields)"});
r_17 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_4)) };
} else {
let mut t_5: Tstrata_types_Result_567d44e7;
let mut r_16: Tstrata_types_Result_6525f067;
t_5 = k_strata_kernel_query_plan_indexable_e8945287_u(a0, a1.clone());
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_6: Tstd_Tuple2_0a298ea2;
let mut t_7: Tstrata_types_FieldType;
let mut t_8: u8;
let mut r_14: Tstrata_types_Result_6525f067;
v_6 = __f0;
t_7 = v_6.f_1.f_2;
t_8 = k_strata_kernel_query_plan_rangeable_fa804c60(t_7);
if (t_8) != 0 {
r_14 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_9 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_10, &*{" bytes has no key, and references and truth values have no order)"});
t_12 = __nm_cat(__nm_tda199bfacab9eaf2(), &*{t_11});
t_13 = __nm_cat(a1, &*{t_12});
r_14 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_13)) };
}
r_16 = r_14;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_15: Arc<String>;
v_15 = __f0;
r_16 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_15)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
r_18 = r_17;
}
return r_18;
}

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2, k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init)) }

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstd_Option_e029f5cd) -> Tstrata_types_Result_3de91a2c {
let mut r_3: u32;
let mut x_4: u32;
let mut x_5: u32;
let mut t_6: u8;
let mut r_20: Tstrata_types_Result_3de91a2c;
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
r_20 = k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28();
} else {
let mut t_7: u8;
let mut r_19: Tstrata_types_Result_3de91a2c;
t_7 = (((x_4) > (x_5)) as u8);
if (t_7) != 0 {
let mut t_8: Tstrata_types_ErrorKind;
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Big;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<Vec<Tstrata_types_Check>>;
let mut t_17: Tstd_Option_d7d56b19;
let mut t_18: Tstrata_types_DomainError;
t_8 = __nm_cfa2c4bd5bbabe6f5();
t_9 = __nm_bofu(((x_4) as u128));
t_10 = __nm_bdec(t_9);
t_11 = __nm_bofu(((x_5) as u128));
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(__nm_t8c924dbcc041f269(), &*{t_12});
t_14 = __nm_cat(t_10, &*{t_13});
t_15 = __nm_cat(__nm_t293eb564e11f0780(), &*{t_14});
t_16 = k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b();
t_17 = __nm_c7541c5d03b436176();
t_18 = Tstrata_types_DomainError { f_0: t_8, f_1: t_15, f_2: t_16, f_3: t_17 };
r_19 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_18)) };
} else {
r_19 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C0(x_4)) };
}
r_20 = r_19;
}
return r_20;
}

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b, k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b__nm_init)) }

fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28__nm_init() -> Tstrata_types_Result_3de91a2c {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstd_Option_d7d56b19;
let mut t_3: Tstrata_types_DomainError;
t_0 = __nm_cbc40585e8246c5b5();
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = __nm_c7541c5d03b436176();
t_3 = Tstrata_types_DomainError { f_0: t_0, f_1: __nm_t5bf55db4d309c43c(), f_2: t_1, f_3: t_2 };
return Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_3)) };
}

pub fn k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28() -> Tstrata_types_Result_3de91a2c { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28, k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28__nm_init)) }

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_FieldId, mut a2: Tstrata_types_Value, mut a3: Arc<String>, mut a4: u8, mut a5: Tstd_Option_7793767e, mut a6: u32) -> Arc<Vec<Tstrata_types_Record>> {
let mut t_0: u8;
let mut r_45: Arc<Vec<Tstrata_types_Record>>;
t_0 = k_strata_kernel_query_plan_scalar_669f4979(a2.clone());
if (t_0) != 0 {
let mut t_5: Arc<dyn Fn(Tstrata_types_Record) -> u8>;
let mut x_6: Arc<Vec<Tstrata_types_Record>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Tuple2_441a7394>;
let mut t_11: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_12: u64;
let mut t_13: u64;
let mut x_15: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_22: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> u8>;
let mut x_23: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_31: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstd_Ordering>>;
let mut x_32: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Arc<Vec<Tstd_Tuple2_441a7394>>;
let mut t_40: Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>;
let mut t_41: Arc<Vec<Tstrata_types_Record>>;
let mut t_42: u64;
let mut t_43: u64;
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
x_32 = k_std_array_sort_97bb3d51_u(t_31, x_23);
t_33 = Big::S(0i64);
t_34 = __nm_bofu(((a6) as u128));
t_35 = __nm_bofu((((x_32.len() as u64)) as u128));
t_36 = k_std_int_min_dc475d91_u(t_34, t_35);
t_37 = __nm_bofu((((x_32.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(t_37.clone(), t_33.clone())) | (__nm_blt(__nm_bsub(t_37.clone(), t_33.clone()), t_36.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.pair_page", &*{"array: out of bounds"});
} else {
}
t_38 = __nm_arr_slice("strata.kernel.query_plan.pair_page", x_32, ((__nm_btos(t_33)) as u64), ((__nm_btos(t_36)) as u64));
t_40 = { (Arc::new(move |_a0: Tstd_Tuple2_441a7394| -> Tstrata_types_Record { k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_39(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_441a7394) -> Tstrata_types_Record>) };
t_41 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_42 = 0u64;
t_43 = (t_38.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.query_plan.pair_page");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
{ let __v = (&*(t_40.clone()))(t_38[__nm_ix(t_42)].clone()); __nm_push("strata.kernel.query_plan.pair_page", &mut t_41, __v); }
t_42 = (t_42).wrapping_add(1u64);
}
r_45 = t_41;
} else {
r_45 = k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c();
}
return r_45;
}

fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c() -> Arc<Vec<Tstrata_types_Record>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c, k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c__nm_init)) }

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_1(mut cp_2: Tstrata_types_FieldId, mut cp_4: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut t_3: Tstrata_types_Value;
t_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_2);
return k_strata_types_Value_eq_f48447d0_u(t_3, cp_4);
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_16(mut cp_17: Tstd_Option_7793767e, mut cp_20: u8, mut a0: Tstd_Tuple2_441a7394) -> u8 {
let mut r_21: u8;
{ let __nm_s = cp_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7793767e::C0 => {
r_21 = 1u8;
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
let mut v_18: Tstrata_types_IndexPosition;
let mut t_19: Tstrata_types_RecordId;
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
let mut t_27: Tstrata_types_RecordId;
let mut t_28: Tstrata_types_RecordId;
t_27 = cp_26.f_1.f_0;
t_28 = a0.f_1.f_0;
return k_strata_kernel_query_plan_index_cmp_21965ad2_u(cp_26.f_0, t_27, a0.f_0, t_28, cp_29);
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_39(mut a0: Tstd_Tuple2_441a7394) -> Tstrata_types_Record {
return a0.f_1;
}

pub fn k_strata_kernel_query_plan_pair_page_4a1187d5_u_l_7(mut cp_8: Arc<String>, mut a0: Tstrata_types_Record) -> Tstd_Tuple2_441a7394 {
let mut t_9: Tstrata_types_Value;
t_9 = k_strata_kernel_query_plan_order_value_711cfc0d_u(a0.clone(), cp_8);
return Tstd_Tuple2_441a7394 { f_0: t_9, f_1: a0 };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut a2: Tstrata_types_OrderKey) -> Tstrata_types_Result_e4ffcd7d {
let mut t_0: Tstrata_types_Result_6525f067;
let mut r_75: Tstrata_types_Result_e4ffcd7d;
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u(a0.clone(), a2.f_0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_2: Tstd_Option_cd91190e;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_4: Tstd_Tuple2_e4792496;
let mut t_5: Tstd_Tuple2_e4792496;
let mut t_7: u64;
let mut t_8: u64;
let mut x_35: Tstd_Tuple2_e4792496;
let mut t_36: Tstd_Tuple2_e4792496;
let mut t_38: u64;
let mut t_39: u64;
let mut x_65: Tstd_Tuple2_e4792496;
let mut r_70: Tstrata_types_Result_e4ffcd7d;
t_2 = __nm_c9d373b63f6c42c90();
t_3 = __nm_ce976b50b3a22bcf2();
t_4 = Tstd_Tuple2_e4792496 { f_0: t_2, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
let mut t_6: Tstd_Tuple2_059acdc9;
let mut r_34: Tstd_Tuple2_e4792496;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
let mut t_10: u8;
let mut r_32: Tstd_Tuple2_e4792496;
t_10 = __nm_seq(&*{t_6.f_0.as_str()}, &*{a2.f_0.as_str()});
if (t_10) != 0 {
r_32 = t_5;
} else {
let mut r_31: Tstd_Tuple2_e4792496;
{ let __nm_s = t_6.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_11: Tstrata_kernel_query_plan_Operand;
let mut t_12: Tstrata_types_Result_567d44e7;
let mut r_27: Tstd_Tuple2_e4792496;
v_11 = __f0;
t_12 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_6.f_0.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_13: Tstd_Tuple2_0a298ea2;
let mut t_14: Tstrata_kernel_query_plan_Probe;
let mut t_15: Tstrata_kernel_query_plan_PlanOrder;
let mut t_16: Tstrata_kernel_query_plan_IndexPlan;
let mut t_17: Tstd_Option_cd91190e;
v_13 = __f0;
t_14 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_11)) };
t_15 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_16 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_13.f_0, f_1: t_14, f_2: t_15 };
t_17 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_16)) };
r_27 = Tstd_Tuple2_e4792496 { f_0: t_17, f_1: t_5.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_18: Arc<String>;
let mut t_19: Tstd_Option_cd91190e;
let mut r_26: Tstd_Option_ac72a09a;
v_18 = __f0;
t_19 = __nm_c9d373b63f6c42c90();
{ let __nm_s = t_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_20 = __nm_cat(__nm_te624daf3a98cbb7d(), &*{v_18});
t_21 = __nm_cat(a2.f_0.clone(), &*{t_20});
t_22 = __nm_cat(__nm_t5903b5e6bc15b8ed(), &*{t_21});
t_23 = __nm_cat(t_6.f_0, &*{t_22});
t_24 = __nm_cat(__nm_t9da0d72fcbfcf519(), &*{t_23});
r_26 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_26 = t_5.f_1;
}
_ => {
__nm_trap();
}
}
}
r_27 = Tstd_Tuple2_e4792496 { f_0: t_19, f_1: r_26 };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_27;
}
_ => {
r_31 = t_5;
}
}
}
r_32 = r_31;
}
r_34 = r_32;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
r_34 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_34;
t_7 = (t_7).wrapping_add(1u64);
}
x_35 = t_5;
t_36 = x_35;
t_38 = 0u64;
t_39 = (a1.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
let mut t_37: Tstd_Tuple2_059acdc9;
let mut r_64: Tstd_Tuple2_e4792496;
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = a1[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
let mut t_41: u8;
let mut r_62: Tstd_Tuple2_e4792496;
t_41 = __nm_seq(&*{t_37.f_0.as_str()}, &*{a2.f_0.as_str()});
if (t_41) != 0 {
r_62 = t_36;
} else {
let mut r_61: Tstd_Tuple2_e4792496;
{ let __nm_s = t_37.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_43: Tstrata_kernel_query_plan_Probe;
let mut t_44: Tstrata_types_Result_567d44e7;
let mut r_58: Tstd_Tuple2_e4792496;
v_43 = __f0;
t_44 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_37.f_0.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_45: Tstd_Tuple2_0a298ea2;
let mut t_46: Tstrata_kernel_query_plan_PlanOrder;
let mut t_47: Tstrata_kernel_query_plan_IndexPlan;
let mut t_48: Tstd_Option_cd91190e;
v_45 = __f0;
t_46 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_47 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_45.f_0, f_1: v_43, f_2: t_46 };
t_48 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_47)) };
r_58 = Tstd_Tuple2_e4792496 { f_0: t_48, f_1: t_36.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_49: Arc<String>;
let mut t_50: Tstd_Option_cd91190e;
let mut r_57: Tstd_Option_ac72a09a;
v_49 = __f0;
t_50 = __nm_c9d373b63f6c42c90();
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
t_51 = __nm_cat(__nm_te624daf3a98cbb7d(), &*{v_49});
t_52 = __nm_cat(a2.f_0.clone(), &*{t_51});
t_53 = __nm_cat(__nm_t5903b5e6bc15b8ed(), &*{t_52});
t_54 = __nm_cat(t_37.f_0, &*{t_53});
t_55 = __nm_cat(__nm_t9da0d72fcbfcf519(), &*{t_54});
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_57 = t_36.f_1;
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstd_Tuple2_e4792496 { f_0: t_50, f_1: r_57 };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_58;
}
_ => {
r_61 = t_36;
}
}
}
r_62 = r_61;
}
r_64 = r_62;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
r_64 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_64;
t_38 = (t_38).wrapping_add(1u64);
}
x_65 = t_36;
{ let __nm_s = x_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd91190e::C0 => {
let mut r_68: Arc<String>;
{ let __nm_s = x_65.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_66: Arc<String>;
t_66 = __nm_cat(a2.f_0, &*{") would serve."});
r_68 = __nm_cat(__nm_t2b06a397736a6827(), &*{t_66});
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = v_67;
}
_ => {
__nm_trap();
}
}
}
r_70 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(r_68)) };
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
let mut v_69: Tstrata_kernel_query_plan_IndexPlan;
v_69 = __f0;
r_70 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_70;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
v_71 = __f0;
t_72 = __nm_cat(__nm_ta45055dd782b6bf5(), &*{v_71});
t_73 = __nm_cat(a2.f_0, &*{t_72});
t_74 = __nm_cat(__nm_tde17a19a338f845f(), &*{t_73});
r_75 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
return r_75;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_192: Tstrata_kernel_query_plan_QueryPlan;
x_0 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_1, x_0.clone());
if (t_2) != 0 {
r_192 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435();
} else {
r_192 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o0(x_0, a1, a0);
}
return r_192;
}

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init() -> Arc<Vec<Tstd_Tuple2_3e60253a>> {
return Arc::new(Vec::<Tstd_Tuple2_3e60253a>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c() -> Arc<Vec<Tstd_Tuple2_3e60253a>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c, k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__nm_t7d088546e4384d00())) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912() -> Tstrata_kernel_query_plan_QueryPlan { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912, k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208() -> Arc<Vec<Tstrata_types_Expr>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208, k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65, k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__nm_t6ff621dbdc720f9a())) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435() -> Tstrata_kernel_query_plan_QueryPlan { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435, k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_Atom>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db, k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init)) }

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o0(mut x_0: Big, mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_3: Big;
let mut t_4: u8;
let mut r_12: Tstd_Option_b0897ed0;
let mut x_13: Tstd_Option_b0897ed0;
let mut r_191: Tstrata_kernel_query_plan_QueryPlan;
let mut r_192: Tstrata_kernel_query_plan_QueryPlan;
t_3 = Big::S(0i64);
t_4 = __nm_beq(x_0, t_3);
if (t_4) != 0 {
r_12 = __nm_cfd7a0b61ec6c5d34();
} else {
r_12 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o1(a1.clone());
}
x_13 = r_12;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
let mut r_17: Tstrata_kernel_query_plan_QueryPlan;
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_17 = __nm_c5581865b997b95ce();
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
let mut v_14: Tstrata_types_OrderKey;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_14 = __f0;
t_15 = __nm_cat(__nm_te951750f2c5ba3b7(), &*{v_14.f_0});
t_16 = __nm_cat(t_15, &*{": a record without a value of the field takes part in the order, and the index holds no entry for a missing value"});
r_17 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_16)) };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_17;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_18: Tstrata_types_Expr;
v_18 = __f0.clone();
r_191 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o2(a0, a1, v_18, x_13);
}
_ => {
__nm_trap();
}
}
}
r_192 = r_191;
return r_192;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o1(mut a1: Tstrata_types_QueryDef) -> Tstd_Option_b0897ed0 {
let mut t_5: Big;
let mut t_6: Big;
let mut x_7: Tstrata_types_OrderKey;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut r_11: Tstd_Option_b0897ed0;
let mut r_12: Tstd_Option_b0897ed0;
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_query", &*{"array: out of bounds"});
} else {
}
x_7 = {a1.f_4}[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = __nm_seq(&*{x_7.f_0.as_str()}, &*{"$id"});
t_9 = ((x_7.f_1.clone()) ^ (1u8));
t_10 = ((t_8) & (t_9));
if (t_10) != 0 {
r_11 = __nm_cfd7a0b61ec6c5d34();
} else {
r_11 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C1(x_7)) };
}
r_12 = r_11;
return r_12;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o2(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut v_18: Tstrata_types_Expr, mut x_13: Tstd_Option_b0897ed0) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_20: Tstd_Option_c840c1c2;
let mut r_190: Tstrata_kernel_query_plan_QueryPlan;
let mut r_191: Tstrata_kernel_query_plan_QueryPlan;
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_20 = k_std_map_get_72d7be2b_u(t_19, a0.f_1, a1.f_1.clone());
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_21 = a1.f_1.f_0;
t_22 = __nm_cat(t_21, &*{" is not an object type"});
r_190 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_22)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_23: Tstrata_types_ObjectTypeDef;
v_23 = __f0;
r_190 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o3(v_18, a1, x_13, v_23);
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
return r_191;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o3(mut v_18: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef, mut x_13: Tstd_Option_b0897ed0, mut v_23: Tstrata_types_ObjectTypeDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_24: Arc<Vec<Tstrata_types_Expr>>;
let mut x_25: Arc<Vec<Tstrata_types_Expr>>;
let mut t_26: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_27: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_29: u64;
let mut t_30: u64;
let mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut r_189: Tstrata_kernel_query_plan_QueryPlan;
let mut r_190: Tstrata_kernel_query_plan_QueryPlan;
t_24 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208();
x_25 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_18, t_24);
t_26 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65();
t_27 = t_26;
t_29 = 0u64;
t_30 = (x_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_28: Tstrata_types_Expr;
let mut t_32: Tstd_Option_51a4190c;
let mut r_34: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = x_25[__nm_ix(t_29)].clone();
t_32 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_28, a1.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_34 = t_27;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_33: Tstd_Tuple2_059acdc9;
v_33 = __f0;
r_34 = { let mut __t = t_27; let __v = v_33; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_27 = r_34;
t_29 = (t_29).wrapping_add(1u64);
}
x_35 = t_27;
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_189 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o4(x_35, v_23);
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
let mut v_92: Tstrata_types_OrderKey;
v_92 = __f0;
r_189 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o5(v_92, v_23, x_35);
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
return r_190;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o4(mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut v_23: Tstrata_types_ObjectTypeDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_36: Tstd_Option_4d2b4fbd;
let mut t_37: Tstd_Option_ac72a09a;
let mut t_38: Tstd_Tuple2_1aab4c24;
let mut t_39: Tstd_Tuple2_1aab4c24;
let mut t_41: u64;
let mut t_42: u64;
let mut x_63: Tstd_Tuple2_1aab4c24;
let mut t_64: Tstd_Tuple2_1aab4c24;
let mut t_66: u64;
let mut t_67: u64;
let mut x_87: Tstd_Tuple2_1aab4c24;
let mut r_91: Tstrata_kernel_query_plan_QueryPlan;
let mut r_189: Tstrata_kernel_query_plan_QueryPlan;
t_36 = __nm_c89ca33b24182fe79();
t_37 = __nm_ce976b50b3a22bcf2();
t_38 = Tstd_Tuple2_1aab4c24 { f_0: t_36, f_1: t_37 };
t_39 = t_38;
t_41 = 0u64;
t_42 = (x_35.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_40: Tstd_Tuple2_059acdc9;
let mut r_62: Tstd_Tuple2_1aab4c24;
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_35[__nm_ix(t_41)].clone();
{ let __nm_s = t_40.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_44: Tstrata_kernel_query_plan_Operand;
let mut r_58: Tstd_Tuple2_1aab4c24;
v_44 = __f0;
{ let __nm_s = t_39.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut t_45: Tstrata_types_Result_567d44e7;
let mut r_56: Tstd_Tuple2_1aab4c24;
t_45 = k_strata_kernel_query_plan_indexable_e8945287_u(v_23.clone(), t_40.f_0);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_46: Tstd_Tuple2_0a298ea2;
let mut t_47: Tstrata_kernel_query_plan_Probe;
let mut t_48: Tstrata_kernel_query_plan_PlanOrder;
let mut t_49: Tstrata_kernel_query_plan_IndexPlan;
let mut t_50: Tstrata_kernel_query_plan_QueryPlan;
let mut t_51: Tstd_Option_4d2b4fbd;
v_46 = __f0;
t_47 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_44)) };
t_48 = __nm_ce452cf717c83a965();
t_49 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_46.f_0, f_1: t_47, f_2: t_48 };
t_50 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_49)) };
t_51 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_50)) };
r_56 = Tstd_Tuple2_1aab4c24 { f_0: t_51, f_1: t_39.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_52: Arc<String>;
let mut t_53: Tstd_Option_4d2b4fbd;
let mut r_55: Tstd_Option_ac72a09a;
v_52 = __f0;
t_53 = __nm_c89ca33b24182fe79();
{ let __nm_s = t_39.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_55 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_52)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_55 = t_39.f_1;
}
_ => {
__nm_trap();
}
}
}
r_56 = Tstd_Tuple2_1aab4c24 { f_0: t_53, f_1: r_55 };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
r_58 = t_39;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_58;
}
_ => {
r_62 = t_39;
}
}
}
t_39 = r_62;
t_41 = (t_41).wrapping_add(1u64);
}
x_63 = t_39;
t_64 = x_63;
t_66 = 0u64;
t_67 = (x_35.len() as u64);
'l_L_68: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_65: Tstd_Tuple2_059acdc9;
let mut r_86: Tstd_Tuple2_1aab4c24;
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = x_35[__nm_ix(t_66)].clone();
{ let __nm_s = t_65.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_70: Tstrata_kernel_query_plan_Probe;
let mut r_83: Tstd_Tuple2_1aab4c24;
v_70 = __f0;
{ let __nm_s = t_64.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut t_71: Tstrata_types_Result_567d44e7;
let mut r_81: Tstd_Tuple2_1aab4c24;
t_71 = k_strata_kernel_query_plan_indexable_e8945287_u(v_23.clone(), t_65.f_0);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_72: Tstd_Tuple2_0a298ea2;
let mut t_73: Tstrata_kernel_query_plan_PlanOrder;
let mut t_74: Tstrata_kernel_query_plan_IndexPlan;
let mut t_75: Tstrata_kernel_query_plan_QueryPlan;
let mut t_76: Tstd_Option_4d2b4fbd;
v_72 = __f0;
t_73 = __nm_ce452cf717c83a965();
t_74 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_72.f_0, f_1: v_70, f_2: t_73 };
t_75 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_74)) };
t_76 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_75)) };
r_81 = Tstd_Tuple2_1aab4c24 { f_0: t_76, f_1: t_64.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_77: Arc<String>;
let mut t_78: Tstd_Option_4d2b4fbd;
let mut r_80: Tstd_Option_ac72a09a;
v_77 = __f0;
t_78 = __nm_c89ca33b24182fe79();
{ let __nm_s = t_64.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_80 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_77)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_80 = t_64.f_1;
}
_ => {
__nm_trap();
}
}
}
r_81 = Tstd_Tuple2_1aab4c24 { f_0: t_78, f_1: r_80 };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_81;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
r_83 = t_64;
}
_ => {
__nm_trap();
}
}
}
r_86 = r_83;
}
_ => {
r_86 = t_64;
}
}
}
t_64 = r_86;
t_66 = (t_66).wrapping_add(1u64);
}
x_87 = t_64;
{ let __nm_s = x_87.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut r_89: Arc<String>;
{ let __nm_s = x_87.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_89 = __nm_tf70a09c2b56fff15();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_88: Arc<String>;
v_88 = __f0;
r_89 = v_88;
}
_ => {
__nm_trap();
}
}
}
r_91 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(r_89)) };
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
let mut v_90: Tstrata_kernel_query_plan_QueryPlan;
v_90 = __f0;
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
r_189 = r_91;
return r_189;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o5(mut v_92: Tstrata_types_OrderKey, mut v_23: Tstrata_types_ObjectTypeDef, mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_93: u8;
let mut r_188: Tstrata_kernel_query_plan_QueryPlan;
let mut r_189: Tstrata_kernel_query_plan_QueryPlan;
t_93 = __nm_seq(&*{v_92.f_0.as_str()}, &*{"$id"});
if (t_93) != 0 {
r_188 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912();
} else {
r_188 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o6(v_23, v_92, x_35);
}
r_189 = r_188;
return r_189;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o6(mut v_23: Tstrata_types_ObjectTypeDef, mut v_92: Tstrata_types_OrderKey, mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_94: Tstrata_types_Result_567d44e7;
let mut r_177: Tstrata_types_Result_e38d6b4c;
let mut x_178: Tstrata_types_Result_e38d6b4c;
let mut r_187: Tstrata_kernel_query_plan_QueryPlan;
let mut r_188: Tstrata_kernel_query_plan_QueryPlan;
t_94 = k_strata_kernel_query_plan_indexable_e8945287_u(v_23.clone(), v_92.f_0.clone());
{ let __nm_s = t_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_95: Tstd_Tuple2_0a298ea2;
v_95 = __f0;
r_177 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o7(x_35.clone(), v_92.clone(), v_95);
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
v_173 = __f0;
t_174 = __nm_cat(__nm_t9f017a9d645012c2(), &*{v_92.f_0.as_str()});
t_175 = __nm_cat(t_174, &*{": "});
t_176 = __nm_cat(t_175, &*{v_173});
r_177 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_176)) };
}
_ => {
__nm_trap();
}
}
}
x_178 = r_177;
{ let __nm_s = x_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e38d6b4c::C0(__f0) => {
let mut v_179: Tstrata_kernel_query_plan_QueryPlan;
v_179 = __f0;
r_187 = v_179;
}
__nm_Tstrata_types_Result_e38d6b4c::C1(__f0) => {
let mut v_180: Arc<String>;
let mut t_181: Tstrata_types_Result_e4ffcd7d;
let mut r_186: Tstrata_kernel_query_plan_QueryPlan;
v_180 = __f0;
t_181 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_23, x_35, v_92);
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
let mut v_182: Tstrata_kernel_query_plan_IndexPlan;
v_182 = __f0;
r_186 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(v_182)) };
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
let mut v_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
v_183 = __f0;
t_184 = __nm_cat(v_180, &*{"; and "});
t_185 = __nm_cat(t_184, &*{v_183});
r_186 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_185)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
}
_ => {
__nm_trap();
}
}
}
r_188 = r_187;
return r_188;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o7(mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut v_92: Tstrata_types_OrderKey, mut v_95: Tstd_Tuple2_0a298ea2) -> Tstrata_types_Result_e38d6b4c {
let mut t_96: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_97: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_99: u64;
let mut t_100: u64;
let mut x_104: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_105: Tstd_Option_e957be88;
let mut t_106: Tstd_Option_e957be88;
let mut t_108: u64;
let mut t_109: u64;
let mut r_172: Tstrata_types_Result_e38d6b4c;
let mut r_177: Tstrata_types_Result_e38d6b4c;
t_96 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db();
t_97 = t_96;
t_99 = 0u64;
t_100 = (x_35.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_98: Tstd_Tuple2_059acdc9;
let mut t_102: u8;
let mut r_103: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = x_35[__nm_ix(t_99)].clone();
t_102 = __nm_seq(&*{t_98.f_0}, &*{v_92.f_0.as_str()});
if (t_102) != 0 {
r_103 = { let mut __t = t_97; let __v = t_98.f_1; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
} else {
r_103 = t_97;
}
t_97 = r_103;
t_99 = (t_99).wrapping_add(1u64);
}
x_104 = t_97;
t_105 = __nm_cf22da2df691ccc87();
t_106 = t_105;
t_108 = 0u64;
t_109 = (x_104.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_107: Tstrata_kernel_query_plan_Atom;
let mut r_117: Tstd_Option_e957be88;
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = x_104[__nm_ix(t_108)].clone();
{ let __nm_s = t_106.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
let mut r_115: Tstd_Option_e957be88;
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_111: Tstrata_kernel_query_plan_Operand;
v_111 = __f0;
r_115 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(v_111)) };
}
_ => {
r_115 = __nm_cf22da2df691ccc87();
}
}
}
r_117 = r_115;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
r_117 = t_106;
}
_ => {
__nm_trap();
}
}
}
t_106 = r_117;
t_108 = (t_108).wrapping_add(1u64);
}
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
let mut t_118: Tstd_Option_d8ae6517;
let mut t_119: Tstd_Option_d8ae6517;
let mut t_121: u64;
let mut t_122: u64;
let mut r_166: Tstrata_types_Result_e38d6b4c;
t_118 = __nm_c81b90d32d0bbff26();
t_119 = t_118;
t_121 = 0u64;
t_122 = (x_104.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_120: Tstrata_kernel_query_plan_Atom;
let mut r_130: Tstd_Option_d8ae6517;
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = x_104[__nm_ix(t_121)].clone();
{ let __nm_s = t_119.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
let mut r_128: Tstd_Option_d8ae6517;
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_125: Tstrata_kernel_query_plan_Probe;
v_125 = __f0;
r_128 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C1(v_125)) };
}
_ => {
r_128 = __nm_c81b90d32d0bbff26();
}
}
}
r_130 = r_128;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
r_130 = t_119;
}
_ => {
__nm_trap();
}
}
}
t_119 = r_130;
t_121 = (t_121).wrapping_add(1u64);
}
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d8ae6517::C0 => {
let mut t_131: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_132: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_134: u64;
let mut t_135: u64;
let mut x_143: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_144: Big;
let mut t_145: Big;
let mut t_146: u8;
let mut r_161: Tstrata_types_Result_e38d6b4c;
t_131 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c();
t_132 = t_131;
t_134 = 0u64;
t_135 = (x_104.len() as u64);
'l_L_136: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_133: Tstrata_kernel_query_plan_Atom;
let mut r_142: Arc<Vec<Tstd_Tuple2_3e60253a>>;
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = x_104[__nm_ix(t_134)].clone();
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
let mut v_139: Tstrata_types_CmpOp;
let mut v_140: Tstrata_kernel_query_plan_Operand;
let mut t_141: Tstd_Tuple2_3e60253a;
v_139 = __f0;
v_140 = __f1;
t_141 = Tstd_Tuple2_3e60253a { f_0: v_139, f_1: v_140 };
r_142 = { let mut __t = t_132; let __v = t_141; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
r_142 = t_132;
}
}
}
t_132 = r_142;
t_134 = (t_134).wrapping_add(1u64);
}
x_143 = t_132;
t_144 = __nm_bofu((((x_143.len() as u64)) as u128));
t_145 = Big::S(0i64);
t_146 = __nm_beq(t_144, t_145);
if (t_146) != 0 {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
t_147 = __nm_cat(__nm_t9f017a9d645012c2(), &*{v_92.f_0.as_str()});
t_148 = __nm_cat(t_147, &*{", but its filter has no condition on "});
t_149 = __nm_cat(t_148, &*{v_92.f_0});
t_150 = __nm_cat(t_149, &*{" at its top level, and an index serves the field it orders by"});
r_161 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_150)) };
} else {
let mut t_151: Tstrata_types_FieldType;
let mut t_152: u8;
let mut t_153: u8;
let mut r_160: Tstrata_types_Result_e38d6b4c;
t_151 = v_95.f_1.f_2;
t_152 = k_strata_kernel_query_plan_rangeable_fa804c60(t_151);
t_153 = ((t_152) ^ (1u8));
if (t_153) != 0 {
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
t_154 = __nm_cat(__nm_t806cee69beaf2805(), &*{v_92.f_0});
t_155 = __nm_cat(t_154, &*{" with <, <=, > or >=, and the index orders only integer and time fields (text longer than 240 bytes has no index key, and references and truth values have no order)"});
r_160 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_155)) };
} else {
let mut t_156: Tstrata_kernel_query_plan_Probe;
let mut t_157: Tstrata_kernel_query_plan_PlanOrder;
let mut t_158: Tstrata_kernel_query_plan_IndexPlan;
let mut t_159: Tstrata_kernel_query_plan_QueryPlan;
t_156 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C3(x_143)) };
t_157 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_92.f_1)) };
t_158 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_95.f_0, f_1: t_156, f_2: t_157 };
t_159 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_158)) };
r_160 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_159)) };
}
r_161 = r_160;
}
r_166 = r_161;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
let mut v_162: Tstrata_kernel_query_plan_Probe;
let mut t_163: Tstrata_kernel_query_plan_PlanOrder;
let mut t_164: Tstrata_kernel_query_plan_IndexPlan;
let mut t_165: Tstrata_kernel_query_plan_QueryPlan;
v_162 = __f0;
t_163 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_92.f_1)) };
t_164 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_95.f_0, f_1: v_162, f_2: t_163 };
t_165 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_164)) };
r_166 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_165)) };
}
_ => {
__nm_trap();
}
}
}
r_172 = r_166;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
let mut v_167: Tstrata_kernel_query_plan_Operand;
let mut t_168: Tstrata_kernel_query_plan_Probe;
let mut t_169: Tstrata_kernel_query_plan_PlanOrder;
let mut t_170: Tstrata_kernel_query_plan_IndexPlan;
let mut t_171: Tstrata_kernel_query_plan_QueryPlan;
v_167 = __f0;
t_168 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_167)) };
t_169 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_92.f_1)) };
t_170 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_95.f_0, f_1: t_168, f_2: t_169 };
t_171 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_170)) };
r_172 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_171)) };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_172;
return r_177;
}

pub fn k_strata_kernel_query_plan_plan_value_4b7df8d4_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_Record) -> Tstrata_types_Value {
let mut r_3: Tstrata_types_Value;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_1: Arc<String>;
v_1 = __f0;
r_3 = k_strata_kernel_query_plan_order_value_711cfc0d_u(a1, v_1);
}
_ => {
r_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, a0.f_0);
}
}
}
return r_3;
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
__nm_fail("strata.kernel.query_plan.plan_with_stats", &*{"array: out of bounds"});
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

pub fn k_strata_kernel_query_plan_position_9d25ac82_u(mut a0: Tstrata_kernel_query_plan_IndexPlan, mut a1: Tstrata_types_Record) -> Tstrata_types_IndexPosition {
let mut t_0: Tstrata_types_Value;
t_0 = k_strata_kernel_query_plan_plan_value_4b7df8d4_u(a0, a1.clone());
return Tstrata_types_IndexPosition { f_0: t_0, f_1: a1.f_0 };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u(mut a0: Arc<Vec<Tstd_Tuple2_3e60253a>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_Resolved {
let mut t_0: Tstd_Option_db8da725;
let mut t_1: Tstd_Option_eb5e3c8e;
let mut t_2: Tstd_Option_34ed3045;
let mut t_3: Tstd_Option_34ed3045;
let mut t_4: Tstd_Tuple4_c72d3cc9;
let mut t_5: Tstd_Tuple4_c72d3cc9;
let mut t_7: u64;
let mut t_8: u64;
let mut x_126: Tstd_Tuple4_c72d3cc9;
let mut r_141: Tstrata_kernel_query_plan_Resolved;
t_0 = __nm_ca5c460900df92390();
t_1 = __nm_c55222d24c48abbd7();
t_2 = __nm_ca84fc4e093690a3d();
t_3 = __nm_ca84fc4e093690a3d();
t_4 = Tstd_Tuple4_c72d3cc9 { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.range_streams");
let mut t_6: Tstd_Tuple2_3e60253a;
let mut r_125: Tstd_Tuple4_c72d3cc9;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a0[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db8da725::C0 => {
r_125 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o0(t_6, a1.clone(), a2.clone(), t_5);
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
r_125 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_125;
t_7 = (t_7).wrapping_add(1u64);
}
x_126 = t_5;
{ let __nm_s = x_126.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db8da725::C0 => {
r_141 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o4(x_126);
}
__nm_Tstd_Option_db8da725::C1(__f0) => {
let mut v_140: Tstrata_kernel_query_plan_Resolved;
v_140 = __f0.clone();
r_141 = v_140;
}
_ => {
__nm_trap();
}
}
}
return r_141;
}

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98__nm_init() -> Tstd_Option_db8da725 {
let mut t_0: Tstrata_kernel_query_plan_Resolved;
t_0 = __nm_cd13f80275934f8c2();
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98() -> Tstd_Option_db8da725 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98__nm_init)) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4__nm_init() -> Tstd_Option_db8da725 {
let mut t_0: Tstrata_kernel_query_plan_Resolved;
t_0 = __nm_c6a0499dae2158113();
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4() -> Tstd_Option_db8da725 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4__nm_init)) }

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
__nm_fail("strata.kernel.query_plan.range_streams", &*{"i64 out of range"});
} else {
}
t_4 = ((__nm_btos(t_3)) as i64);
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_4)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00__nm_init)) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27__nm_init)) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4((9223372036854775807u64 as i64))) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b__nm_init)) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d__nm_init() -> Tstd_Option_db8da725 {
let mut t_0: Tstrata_kernel_query_plan_Resolved;
t_0 = __nm_ca4590ecef211bce0();
return Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d() -> Tstd_Option_db8da725 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d__nm_init)) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((9223372036854775807u64 as i64))) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b__nm_init)) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80__nm_init() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> {
return Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80__nm_init)) }

fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b__nm_init)) }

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
__nm_fail("strata.kernel.query_plan.range_streams", &*{"i64 out of range"});
} else {
}
t_4 = ((__nm_btos(t_3)) as i64);
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_4)) };
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee, k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee__nm_init)) }

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o0(mut t_6: Tstd_Tuple2_3e60253a, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f, mut t_5: Tstd_Tuple4_c72d3cc9) -> Tstd_Tuple4_c72d3cc9 {
let mut x_10: Tstd_Option_c822ccc5;
let mut r_123: Tstd_Tuple4_c72d3cc9;
let mut r_125: Tstd_Tuple4_c72d3cc9;
x_10 = k_strata_kernel_query_plan_operand_value_8b39809b_u(t_6.f_1.clone(), a1, a2);
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_11: Tstd_Option_db8da725;
t_11 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98();
r_123 = Tstd_Tuple4_c72d3cc9 { f_0: t_11, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_12: Tstrata_types_Value;
v_12 = __f0;
r_123 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o1(v_12, t_5, t_6);
}
_ => {
__nm_trap();
}
}
}
r_125 = r_123;
return r_125;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o1(mut v_12: Tstrata_types_Value, mut t_5: Tstd_Tuple4_c72d3cc9, mut t_6: Tstd_Tuple2_3e60253a) -> Tstd_Tuple4_c72d3cc9 {
let mut r_122: Tstd_Tuple4_c72d3cc9;
let mut r_123: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = v_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C2(__f0) => {
r_122 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o2(t_5, t_6, v_12);
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut t_67: Tstd_Option_db8da725;
t_67 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d();
r_122 = Tstd_Tuple4_c72d3cc9 { f_0: t_67, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
r_122 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o3(t_5, t_6, v_12);
}
_ => {
let mut t_13: Tstd_Option_db8da725;
t_13 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_122 = Tstd_Tuple4_c72d3cc9 { f_0: t_13, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3 };
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o2(mut t_5: Tstd_Tuple4_c72d3cc9, mut t_6: Tstd_Tuple2_3e60253a, mut v_12: Tstrata_types_Value) -> Tstd_Tuple4_c72d3cc9 {
let mut r_65: Tstd_Tuple4_c72d3cc9;
let mut r_122: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
let mut r_41: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_21: Tstd_Option_db8da725;
let mut t_22: Tstd_Option_eb5e3c8e;
let mut t_23: Tstrata_types_IndexBound;
let mut t_24: Tstrata_types_IndexBound;
let mut t_25: Tstd_Option_34ed3045;
t_21 = __nm_ca5c460900df92390();
t_22 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_23 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_24 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_23);
t_25 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_24)) };
r_41 = Tstd_Tuple4_c72d3cc9 { f_0: t_21, f_1: t_22, f_2: t_5.f_2, f_3: t_25 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_26: Tstd_Option_db8da725;
let mut t_27: Tstd_Option_eb5e3c8e;
let mut t_28: Tstrata_types_IndexBound;
let mut t_29: Tstrata_types_IndexBound;
let mut t_30: Tstd_Option_34ed3045;
t_26 = __nm_ca5c460900df92390();
t_27 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_28 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_29 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_28);
t_30 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_29)) };
r_41 = Tstd_Tuple4_c72d3cc9 { f_0: t_26, f_1: t_27, f_2: t_5.f_2, f_3: t_30 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_31: Tstd_Option_db8da725;
let mut t_32: Tstd_Option_eb5e3c8e;
let mut t_33: Tstrata_types_IndexBound;
let mut t_34: Tstrata_types_IndexBound;
let mut t_35: Tstd_Option_34ed3045;
t_31 = __nm_ca5c460900df92390();
t_32 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_33 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_34 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_33);
t_35 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_34)) };
r_41 = Tstd_Tuple4_c72d3cc9 { f_0: t_31, f_1: t_32, f_2: t_35, f_3: t_5.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_36: Tstd_Option_db8da725;
let mut t_37: Tstd_Option_eb5e3c8e;
let mut t_38: Tstrata_types_IndexBound;
let mut t_39: Tstrata_types_IndexBound;
let mut t_40: Tstd_Option_34ed3045;
t_36 = __nm_ca5c460900df92390();
t_37 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
t_38 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_39 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_38);
t_40 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_39)) };
r_41 = Tstd_Tuple4_c72d3cc9 { f_0: t_36, f_1: t_37, f_2: t_40, f_3: t_5.f_3 };
}
_ => {
let mut t_17: Tstd_Option_db8da725;
let mut t_18: Tstd_Option_eb5e3c8e;
t_17 = __nm_ca5c460900df92390();
t_18 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b();
r_41 = Tstd_Tuple4_c72d3cc9 { f_0: t_17, f_1: t_18, f_2: t_5.f_2, f_3: t_5.f_3 };
}
}
}
r_65 = r_41;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_42: u8;
let mut t_43: u8;
let mut r_64: Tstd_Tuple4_c72d3cc9;
v_42 = __f0.clone();
t_43 = (((v_42) == (0u8)) as u8);
if (t_43) != 0 {
let mut r_62: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_46: Tstd_Option_db8da725;
let mut t_47: Tstrata_types_IndexBound;
let mut t_48: Tstrata_types_IndexBound;
let mut t_49: Tstd_Option_34ed3045;
t_46 = __nm_ca5c460900df92390();
t_47 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_48 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_47);
t_49 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_48)) };
r_62 = Tstd_Tuple4_c72d3cc9 { f_0: t_46, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_49 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_50: Tstd_Option_db8da725;
let mut t_51: Tstrata_types_IndexBound;
let mut t_52: Tstrata_types_IndexBound;
let mut t_53: Tstd_Option_34ed3045;
t_50 = __nm_ca5c460900df92390();
t_51 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_52 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_51);
t_53 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_52)) };
r_62 = Tstd_Tuple4_c72d3cc9 { f_0: t_50, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_53 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_54: Tstd_Option_db8da725;
let mut t_55: Tstrata_types_IndexBound;
let mut t_56: Tstrata_types_IndexBound;
let mut t_57: Tstd_Option_34ed3045;
t_54 = __nm_ca5c460900df92390();
t_55 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_56 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_55);
t_57 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_56)) };
r_62 = Tstd_Tuple4_c72d3cc9 { f_0: t_54, f_1: t_5.f_1, f_2: t_57, f_3: t_5.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_58: Tstd_Option_db8da725;
let mut t_59: Tstrata_types_IndexBound;
let mut t_60: Tstrata_types_IndexBound;
let mut t_61: Tstd_Option_34ed3045;
t_58 = __nm_ca5c460900df92390();
t_59 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_60 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_59);
t_61 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_60)) };
r_62 = Tstd_Tuple4_c72d3cc9 { f_0: t_58, f_1: t_5.f_1, f_2: t_61, f_3: t_5.f_3 };
}
_ => {
let mut t_44: Tstd_Option_db8da725;
t_44 = __nm_ca5c460900df92390();
r_62 = Tstd_Tuple4_c72d3cc9 { f_0: t_44, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3 };
}
}
}
r_64 = r_62;
} else {
let mut t_63: Tstd_Option_db8da725;
t_63 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_64 = Tstd_Tuple4_c72d3cc9 { f_0: t_63, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3 };
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_122 = r_65;
return r_122;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o3(mut t_5: Tstd_Tuple4_c72d3cc9, mut t_6: Tstd_Tuple2_3e60253a, mut v_12: Tstrata_types_Value) -> Tstd_Tuple4_c72d3cc9 {
let mut r_117: Tstd_Tuple4_c72d3cc9;
let mut r_122: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
let mut r_93: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_73: Tstd_Option_db8da725;
let mut t_74: Tstd_Option_eb5e3c8e;
let mut t_75: Tstrata_types_IndexBound;
let mut t_76: Tstrata_types_IndexBound;
let mut t_77: Tstd_Option_34ed3045;
t_73 = __nm_ca5c460900df92390();
t_74 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_75 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_76 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_75);
t_77 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_76)) };
r_93 = Tstd_Tuple4_c72d3cc9 { f_0: t_73, f_1: t_74, f_2: t_5.f_2, f_3: t_77 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_78: Tstd_Option_db8da725;
let mut t_79: Tstd_Option_eb5e3c8e;
let mut t_80: Tstrata_types_IndexBound;
let mut t_81: Tstrata_types_IndexBound;
let mut t_82: Tstd_Option_34ed3045;
t_78 = __nm_ca5c460900df92390();
t_79 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_80 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_81 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_80);
t_82 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_81)) };
r_93 = Tstd_Tuple4_c72d3cc9 { f_0: t_78, f_1: t_79, f_2: t_5.f_2, f_3: t_82 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_83: Tstd_Option_db8da725;
let mut t_84: Tstd_Option_eb5e3c8e;
let mut t_85: Tstrata_types_IndexBound;
let mut t_86: Tstrata_types_IndexBound;
let mut t_87: Tstd_Option_34ed3045;
t_83 = __nm_ca5c460900df92390();
t_84 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_85 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_86 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_85);
t_87 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_86)) };
r_93 = Tstd_Tuple4_c72d3cc9 { f_0: t_83, f_1: t_84, f_2: t_87, f_3: t_5.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_88: Tstd_Option_db8da725;
let mut t_89: Tstd_Option_eb5e3c8e;
let mut t_90: Tstrata_types_IndexBound;
let mut t_91: Tstrata_types_IndexBound;
let mut t_92: Tstd_Option_34ed3045;
t_88 = __nm_ca5c460900df92390();
t_89 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
t_90 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_91 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_90);
t_92 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_91)) };
r_93 = Tstd_Tuple4_c72d3cc9 { f_0: t_88, f_1: t_89, f_2: t_92, f_3: t_5.f_3 };
}
_ => {
let mut t_69: Tstd_Option_db8da725;
let mut t_70: Tstd_Option_eb5e3c8e;
t_69 = __nm_ca5c460900df92390();
t_70 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27();
r_93 = Tstd_Tuple4_c72d3cc9 { f_0: t_69, f_1: t_70, f_2: t_5.f_2, f_3: t_5.f_3 };
}
}
}
r_117 = r_93;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_94: u8;
let mut t_95: u8;
let mut r_116: Tstd_Tuple4_c72d3cc9;
v_94 = __f0.clone();
t_95 = (((v_94) == (1u8)) as u8);
if (t_95) != 0 {
let mut r_114: Tstd_Tuple4_c72d3cc9;
{ let __nm_s = t_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C2 => {
let mut t_98: Tstd_Option_db8da725;
let mut t_99: Tstrata_types_IndexBound;
let mut t_100: Tstrata_types_IndexBound;
let mut t_101: Tstd_Option_34ed3045;
t_98 = __nm_ca5c460900df92390();
t_99 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_100 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_99);
t_101 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_100)) };
r_114 = Tstd_Tuple4_c72d3cc9 { f_0: t_98, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_101 };
}
__nm_Tstrata_types_CmpOp::C3 => {
let mut t_102: Tstd_Option_db8da725;
let mut t_103: Tstrata_types_IndexBound;
let mut t_104: Tstrata_types_IndexBound;
let mut t_105: Tstd_Option_34ed3045;
t_102 = __nm_ca5c460900df92390();
t_103 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_104 = k_strata_kernel_query_plan_tighter_upper_3c23ecd1_u(t_5.f_3, t_103);
t_105 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_104)) };
r_114 = Tstd_Tuple4_c72d3cc9 { f_0: t_102, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_105 };
}
__nm_Tstrata_types_CmpOp::C4 => {
let mut t_106: Tstd_Option_db8da725;
let mut t_107: Tstrata_types_IndexBound;
let mut t_108: Tstrata_types_IndexBound;
let mut t_109: Tstd_Option_34ed3045;
t_106 = __nm_ca5c460900df92390();
t_107 = Tstrata_types_IndexBound { f_0: v_12, f_1: 0u8 };
t_108 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_107);
t_109 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_108)) };
r_114 = Tstd_Tuple4_c72d3cc9 { f_0: t_106, f_1: t_5.f_1, f_2: t_109, f_3: t_5.f_3 };
}
__nm_Tstrata_types_CmpOp::C5 => {
let mut t_110: Tstd_Option_db8da725;
let mut t_111: Tstrata_types_IndexBound;
let mut t_112: Tstrata_types_IndexBound;
let mut t_113: Tstd_Option_34ed3045;
t_110 = __nm_ca5c460900df92390();
t_111 = Tstrata_types_IndexBound { f_0: v_12, f_1: 1u8 };
t_112 = k_strata_kernel_query_plan_tighter_lower_fd646137_u(t_5.f_2, t_111);
t_113 = Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C1(t_112)) };
r_114 = Tstd_Tuple4_c72d3cc9 { f_0: t_110, f_1: t_5.f_1, f_2: t_113, f_3: t_5.f_3 };
}
_ => {
let mut t_96: Tstd_Option_db8da725;
t_96 = __nm_ca5c460900df92390();
r_114 = Tstd_Tuple4_c72d3cc9 { f_0: t_96, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3 };
}
}
}
r_116 = r_114;
} else {
let mut t_115: Tstd_Option_db8da725;
t_115 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4();
r_116 = Tstd_Tuple4_c72d3cc9 { f_0: t_115, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3 };
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
r_122 = r_117;
return r_122;
}

pub fn k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_o4(mut x_126: Tstd_Tuple4_c72d3cc9) -> Tstrata_kernel_query_plan_Resolved {
let mut r_139: Tstrata_kernel_query_plan_Resolved;
let mut r_141: Tstrata_kernel_query_plan_Resolved;
{ let __nm_s = x_126.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_139 = __nm_c6a0499dae2158113();
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_127: u8;
let mut r_130: Tstrata_types_IndexBound;
let mut x_131: Tstrata_types_IndexBound;
let mut r_134: Tstrata_types_IndexBound;
let mut x_135: Tstrata_types_IndexBound;
let mut t_136: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_137: Tstd_Tuple2_eb5678cb;
let mut t_138: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
v_127 = __f0;
{ let __nm_s = x_126.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
let mut r_128: Tstrata_types_Value;
if (v_127) != 0 {
r_128 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee();
} else {
r_128 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00();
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
{ let __nm_s = x_126.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34ed3045::C0 => {
let mut r_132: Tstrata_types_Value;
if (v_127) != 0 {
r_132 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b();
} else {
r_132 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b();
}
r_134 = Tstrata_types_IndexBound { f_0: r_132, f_1: 1u8 };
}
__nm_Tstd_Option_34ed3045::C1(__f0) => {
let mut v_133: Tstrata_types_IndexBound;
v_133 = __f0;
r_134 = v_133;
}
_ => {
__nm_trap();
}
}
}
x_135 = r_134;
t_136 = k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80();
t_137 = Tstd_Tuple2_eb5678cb { f_0: x_131, f_1: x_135 };
t_138 = { let mut __t = t_136; let __v = t_137; __nm_push("strata.kernel.query_plan.range_streams", &mut __t, __v); __t };
r_139 = Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C3(t_138)) };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_139;
return r_141;
}

pub fn k_strata_kernel_query_plan_rangeable_fa804c60(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_84: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_84 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_0: Tstrata_types_TenantState;
let mut t_1: u8;
let mut t_2: u8;
let mut t_3: u8;
let mut r_83: Arc<Vec<Tstrata_types_StateNeed>>;
v_0 = __f0;
t_1 = k_strata_types_TenantId_eq_dc38ce95_u(v_0.f_0.clone(), a2.f_0.clone());
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, a2.f_0.clone());
t_3 = ((t_1) & (t_2));
if (t_3) != 0 {
let mut x_4: Tstrata_types_TenantSchema;
let mut r_82: Arc<Vec<Tstrata_types_StateNeed>>;
x_4 = v_0.f_5.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_5: Tstrata_types_QueryId;
let mut v_6: Tstd_Map_7ba94ddd;
let mut v_7: Tstd_Option_e029f5cd;
let mut v_8: Tstd_Option_05b8896e;
let mut x_9: Tstd_Map_83000ed9;
let mut t_10: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_deb6976a;
let mut r_36: Arc<Vec<Tstrata_types_StateNeed>>;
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
let mut v_12: Tstrata_types_QueryDef;
let mut t_13: Tstd_Set_a4e5261e;
let mut x_14: Tstrata_kernel_query_plan_Collector;
let mut x_15: Tstrata_kernel_query_plan_QueryPlan;
let mut t_16: Tstrata_kernel_rules_Lookup;
let mut t_17: Tstd_Option_ff2f1b3a;
let mut t_18: Tstd_Option_4d2b4fbd;
let mut t_19: Tstd_Tuple2_ffa61582;
let mut r_21: Tstrata_kernel_query_plan_Collector;
let mut x_22: Tstrata_kernel_query_plan_Collector;
let mut r_32: Tstd_Set_434a496e;
let mut x_33: Tstd_Set_434a496e;
let mut t_34: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_35: Tstd_Set_434a496e;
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
let mut v_20: Tstrata_kernel_query_plan_Collector;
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
r_32 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
let mut v_24: Tstrata_types_DomainError;
let mut r_31: Tstd_Set_434a496e;
v_24 = __f0;
{ let __nm_s = v_24.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_31 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_25: Tstrata_types_StateNeed;
let mut t_26: Tstrata_types_ErrorKind;
let mut t_27: u8;
let mut r_30: Tstd_Set_434a496e;
v_25 = __f0;
t_26 = __nm_c565af3e4c61071da();
t_27 = k_strata_types_ErrorKind_eq_2f326402_u(v_24.f_0, t_26);
if (t_27) != 0 {
let mut t_28: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_29: Tstd_Set_434a496e;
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
let mut v_37: Tstrata_types_ObjectTypeId;
let mut v_38: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_45: Tstd_Set_434a496e;
let mut t_46: Tstd_Set_a4e5261e;
let mut t_47: Tstd_Option_28e54c83;
let mut t_48: Tstrata_kernel_query_plan_Collector;
let mut t_49: Tstd_Tuple2_cb0ad4a2;
let mut t_50: Tstd_Tuple2_cb0ad4a2;
let mut t_52: u64;
let mut t_53: u64;
let mut t_79: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_80: Tstd_Set_434a496e;
let mut t_81: Tstd_Set_434a496e;
v_37 = __f0;
v_38 = __f1;
t_39 = Big::S(0i64);
t_40 = __nm_bofu((((v_38.len() as u64)) as u128));
t_41 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_42 = k_std_int_min_dc475d91_u(t_40, t_41);
t_43 = __nm_bofu((((v_38.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), t_39.clone())) | (__nm_blt(__nm_bsub(t_43.clone(), t_39.clone()), t_42.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.read_missing_with_stats", &*{"array: out of bounds"});
} else {
}
t_44 = __nm_arr_slice("strata.kernel.query_plan.read_missing_with_stats", v_38, ((__nm_btos(t_39)) as u64), ((__nm_btos(t_42)) as u64));
t_45 = k_std_set_empty_e303dcfe();
t_46 = k_strata_kernel_rules_roles_of_b70b3808_u(v_0.clone(), a2.f_1.clone());
t_47 = __nm_c1cb97e7aea4839a7();
t_48 = k_strata_kernel_query_plan_Collector_new_006d22ae_u(x_4, v_37.clone(), a2.f_1.clone(), t_46, t_47);
t_49 = Tstd_Tuple2_cb0ad4a2 { f_0: t_45, f_1: t_48 };
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_44.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.query_plan.read_missing_with_stats");
let mut t_51: Tstrata_types_RecordId;
let mut t_55: Tstrata_kernel_rules_Lookup;
let mut t_56: Tstrata_types_Result_0fb4ac60;
let mut r_78: Tstd_Tuple2_cb0ad4a2;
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
let mut v_57: Tstd_Option_f8e46209;
let mut r_73: Tstd_Tuple2_cb0ad4a2;
v_57 = __f0;
{ let __nm_s = v_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_73 = Tstd_Tuple2_cb0ad4a2 { f_0: t_50.f_0, f_1: t_50.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_58: Tstrata_types_Record;
let mut t_59: Tstrata_kernel_rules_Lookup;
let mut x_60: Tstrata_types_Result_c4a3b3f7;
let mut t_61: u8;
let mut r_68: u8;
let mut t_69: u8;
let mut r_72: Tstd_Tuple2_cb0ad4a2;
v_58 = __f0;
t_59 = Tstrata_kernel_rules_Lookup { f_0: v_0.clone(), f_1: a0.f_2.clone() };
x_60 = k_strata_kernel_read_visible_in_a16c2a52_u(t_59, a2.f_1.clone(), v_58.clone(), a2.f_3.clone());
t_61 = k_strata_kernel_query_plan_lacks_3150abfd(x_60.clone());
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_62: u8;
let mut r_66: u8;
v_62 = __f0;
if (v_62) != 0 {
let mut t_63: Tstrata_kernel_rules_Lookup;
let mut t_64: Tstd_Set_a4e5261e;
let mut t_65: Tstrata_types_Result_41d419d2;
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
r_68 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_69 = ((t_61) | (r_68));
if (t_69) != 0 {
let mut t_70: Tstrata_kernel_rules_Lookup;
let mut t_71: Tstrata_kernel_query_plan_Collector;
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
let mut v_74: Tstrata_types_DomainError;
let mut r_77: Tstd_Set_434a496e;
v_74 = __f0;
{ let __nm_s = v_74.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_77 = t_50.f_0;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_75: Tstrata_types_StateNeed;
let mut t_76: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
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

fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d() -> Arc<Vec<Tstrata_types_StateNeed>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d, k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d__nm_init)) }

pub fn k_strata_kernel_query_plan_read_named_7b252a27_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_deb6976a;
let mut r_5: Tstd_Option_4d2b4fbd;
let mut x_6: Tstd_Option_4d2b4fbd;
let mut t_7: Tstd_Option_ff2f1b3a;
let mut t_8: Tstd_Tuple2_ffa61582;
x_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_44a7418e_u(t_1, x_0.f_8.clone(), a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_5 = __nm_c89ca33b24182fe79();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_3: Tstrata_types_QueryDef;
let mut t_4: Tstrata_kernel_query_plan_QueryPlan;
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
t_7 = __nm_c969d2bfe37756acf();
t_8 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(a0, a1, a2, a3, a4, a5, t_7, x_6);
return t_8.f_0;
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_QueryId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstrata_types_Context, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd) -> Tstd_Tuple2_ffa61582 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut x_2: Tstd_Option_deb6976a;
let mut r_147: Tstd_Tuple2_ffa61582;
x_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_44a7418e_u(t_1, x_0.f_8.clone(), a1.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_DomainError;
let mut t_6: Tstrata_types_Result_65680078;
t_3 = __nm_cb2c5fbf66129cd23();
t_4 = __nm_cat(__nm_t27b2cf6447c93c30(), &*{a1.f_0});
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_4);
t_6 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_5)) };
r_147 = Tstd_Tuple2_ffa61582 { f_0: t_6, f_1: a6 };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_7: Tstrata_types_QueryDef;
v_7 = __f0;
r_147 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o0(a2, v_7, a3, a5, a0, a6, a7, x_0, a4, a1);
}
_ => {
__nm_trap();
}
}
}
return r_147;
}

fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe__nm_init() -> Tstrata_types_Result_b82adcc2 {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
let mut t_1: Tstd_Option_05b8896e;
let mut t_2: Tstd_Tuple2_40a9dfb6;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = __nm_c4c7638dc76247297();
t_2 = Tstd_Tuple2_40a9dfb6 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C0(t_2)) };
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe() -> Tstrata_types_Result_b82adcc2 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe, k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe__nm_init)) }

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o0(mut a2: Tstd_Map_7ba94ddd, mut v_7: Tstrata_types_QueryDef, mut a3: Tstd_Option_e029f5cd, mut a5: Tstrata_types_Context, mut a0: Tstrata_kernel_rules_Lookup, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd, mut x_0: Tstrata_types_TenantSchema, mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryId) -> Tstd_Tuple2_ffa61582 {
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Tstd_Option_ac72a09a;
let mut t_10: Tstd_Option_ac72a09a;
let mut t_12: u64;
let mut t_13: u64;
let mut x_21: Tstd_Option_ac72a09a;
let mut r_146: Tstd_Tuple2_ffa61582;
let mut r_147: Tstd_Tuple2_ffa61582;
t_8 = k_std_map_keys_28cb092c(a2.clone());
t_9 = __nm_ce976b50b3a22bcf2();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.query_plan.read_named_with");
let mut t_11: Arc<String>;
let mut r_20: Tstd_Option_ac72a09a;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: u8;
let mut t_17: u8;
let mut r_18: Tstd_Option_ac72a09a;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_std_set_has_d3ea80de_u(t_15, v_7.f_3.clone(), t_11.clone());
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_18 = __nm_ce976b50b3a22bcf2();
}
r_20 = r_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_20 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_20;
t_12 = (t_12).wrapping_add(1u64);
}
x_21 = t_10;
{ let __nm_s = x_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_146 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o1(v_7, a3, a5, a0, a2, a6, a7, x_0, a4, a1);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_139: Arc<String>;
let mut t_140: Tstrata_types_ErrorKind;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Tstrata_types_DomainError;
let mut t_145: Tstrata_types_Result_65680078;
v_139 = __f0;
t_140 = __nm_cbc40585e8246c5b5();
t_141 = __nm_cat(__nm_t1a8ecd217493c0a3(), &*{a1.f_0});
t_142 = __nm_cat(t_141, &*{" has no parameter "});
t_143 = __nm_cat(t_142, &*{v_139});
t_144 = k_strata_kernel_intent_DomainError_new_996df661_u(t_140, t_143);
t_145 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_144)) };
r_146 = Tstd_Tuple2_ffa61582 { f_0: t_145, f_1: a6 };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_146;
return r_147;
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o1(mut v_7: Tstrata_types_QueryDef, mut a3: Tstd_Option_e029f5cd, mut a5: Tstrata_types_Context, mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstd_Map_7ba94ddd, mut a6: Tstd_Option_ff2f1b3a, mut a7: Tstd_Option_4d2b4fbd, mut x_0: Tstrata_types_TenantSchema, mut a4: Tstd_Option_05b8896e, mut a1: Tstrata_types_QueryId) -> Tstd_Tuple2_ffa61582 {
let mut x_22: Tstrata_types_Result_3de91a2c;
let mut r_138: Tstd_Tuple2_ffa61582;
let mut r_146: Tstd_Tuple2_ffa61582;
x_22 = k_strata_kernel_query_plan_page_size_57a74bdd_u(v_7.clone(), a3);
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
let mut v_23: u32;
v_23 = __f0;
r_138 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o2(a5, a0, a2, a6, v_7, a7, x_0, a4, v_23, a1);
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
let mut v_136: Tstrata_types_DomainError;
let mut t_137: Tstrata_types_Result_65680078;
v_136 = __f0;
t_137 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_136)) };
r_138 = Tstd_Tuple2_ffa61582 { f_0: t_137, f_1: a6 };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_138;
return r_146;
}

pub fn k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_o2(mut a5: Tstrata_types_Context, mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstd_Map_7ba94ddd, mut a6: Tstd_Option_ff2f1b3a, mut v_7: Tstrata_types_QueryDef, mut a7: Tstd_Option_4d2b4fbd, mut x_0: Tstrata_types_TenantSchema, mut a4: Tstd_Option_05b8896e, mut v_23: u32, mut a1: Tstrata_types_QueryId) -> Tstd_Tuple2_ffa61582 {
let mut x_24: Tstrata_types_Principal;
let mut x_25: Tstd_Set_a4e5261e;
let mut x_26: Tstrata_kernel_query_plan_Reader;
let mut r_135: Tstd_Tuple2_ffa61582;
let mut r_138: Tstd_Tuple2_ffa61582;
x_24 = a5.f_1.clone();
x_25 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), x_24.clone());
x_26 = Tstrata_kernel_query_plan_Reader { f_0: a0.clone(), f_1: a5, f_2: x_25, f_3: a2.clone(), f_4: a6 };
{ let __nm_s = v_7.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
let mut r_28: Tstrata_kernel_query_plan_QueryPlan;
let mut x_29: Tstrata_kernel_query_plan_QueryPlan;
let mut r_111: Tstd_Tuple2_00b809ce;
let mut x_112: Tstd_Tuple2_00b809ce;
let mut r_122: Tstd_Tuple2_ffa61582;
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
r_28 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_0.clone(), v_7.clone());
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
let mut v_27: Tstrata_kernel_query_plan_QueryPlan;
v_27 = __f0;
r_28 = v_27;
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
{ let __nm_s = x_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
let mut r_41: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_30: Tstd_Option_9c2dd50d;
t_30 = __nm_c0dea5eb309ec0d97();
r_41 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_26, v_7, t_30, v_23);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_31: Tstrata_types_PageCursor;
let mut r_40: Tstd_Tuple2_00b809ce;
v_31 = __f0;
{ let __nm_s = v_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
let mut v_32: Tstrata_types_RecordId;
let mut t_33: Tstd_Option_9c2dd50d;
v_32 = __f0;
t_33 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_32)) };
r_40 = k_strata_kernel_query_plan_Reader_window_084c6731_u(x_26, v_7, t_33, v_23);
}
_ => {
let mut t_35: Tstrata_types_DomainError;
let mut t_36: Tstrata_types_Result_b82adcc2;
t_35 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_36 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_35)) };
r_40 = Tstd_Tuple2_00b809ce { f_0: t_36, f_1: x_26 };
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
r_111 = r_41;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_42: Tstrata_kernel_query_plan_IndexPlan;
let mut r_97: Tstd_Tuple2_00b809ce;
v_42 = __f0;
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_43: Tstd_Option_661ee55f;
let mut t_44: Tstrata_kernel_query_plan_Resolved;
let mut r_58: Tstd_Tuple2_00b809ce;
t_43 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_24)) };
t_44 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_42.clone(), a2, t_43);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
let mut r_51: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_47: Big;
t_47 = Big::S(0i64);
r_51 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_26, v_7, a1, t_47, v_23);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut t_49: Tstrata_types_DomainError;
let mut t_50: Tstrata_types_Result_b82adcc2;
t_49 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_50 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_49)) };
r_51 = Tstd_Tuple2_00b809ce { f_0: t_50, f_1: x_26 };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_51;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
let mut v_52: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_53: Tstd_Option_9f82d4c6;
let mut r_57: Tstd_Tuple2_00b809ce;
v_52 = __f0;
t_53 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_42.f_2.clone(), a4);
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
let mut t_54: Tstrata_types_DomainError;
let mut t_55: Tstrata_types_Result_b82adcc2;
t_54 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_55 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_54)) };
r_57 = Tstd_Tuple2_00b809ce { f_0: t_55, f_1: x_26 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
let mut v_56: Tstrata_kernel_query_plan_Start;
v_56 = __f0;
r_57 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_26, v_7, a1, v_42, v_52, v_56, v_23);
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
let mut t_45: Tstrata_types_Result_b82adcc2;
t_45 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_58 = Tstd_Tuple2_00b809ce { f_0: t_45, f_1: x_26 };
}
}
}
r_97 = r_58;
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_59: Tstrata_types_PageCursor;
let mut r_96: Tstd_Tuple2_00b809ce;
v_59 = __f0.clone();
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut v_77: u32;
let mut t_78: Big;
v_77 = __f0;
t_78 = __nm_bofu(((v_77) as u128));
r_96 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_26, v_7, a1, t_78, v_23);
}
_ => {
let mut t_61: Tstd_Option_661ee55f;
let mut t_62: Tstrata_kernel_query_plan_Resolved;
let mut r_76: Tstd_Tuple2_00b809ce;
t_61 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_24)) };
t_62 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_42.clone(), a2, t_61);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
let mut r_69: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_65: Big;
t_65 = Big::S(0i64);
r_69 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_26, v_7, a1, t_65, v_23);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut t_67: Tstrata_types_DomainError;
let mut t_68: Tstrata_types_Result_b82adcc2;
t_67 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_68 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_67)) };
r_69 = Tstd_Tuple2_00b809ce { f_0: t_68, f_1: x_26 };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_69;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
let mut v_70: Arc<Vec<Tstd_Tuple2_eb5678cb>>;
let mut t_71: Tstd_Option_9f82d4c6;
let mut r_75: Tstd_Tuple2_00b809ce;
v_70 = __f0;
t_71 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(v_42.f_2.clone(), a4);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9f82d4c6::C0 => {
let mut t_72: Tstrata_types_DomainError;
let mut t_73: Tstrata_types_Result_b82adcc2;
t_72 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_73 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_72)) };
r_75 = Tstd_Tuple2_00b809ce { f_0: t_73, f_1: x_26 };
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
let mut v_74: Tstrata_kernel_query_plan_Start;
v_74 = __f0;
r_75 = k_strata_kernel_query_plan_Reader_index_26451b77_u(x_26, v_7, a1, v_42, v_70, v_74, v_23);
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
let mut t_63: Tstrata_types_Result_b82adcc2;
t_63 = k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe();
r_76 = Tstd_Tuple2_00b809ce { f_0: t_63, f_1: x_26 };
}
}
}
r_96 = r_76;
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
r_111 = r_97;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
let mut r_110: Tstd_Tuple2_00b809ce;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_05b8896e::C0 => {
let mut t_99: Big;
t_99 = Big::S(0i64);
r_110 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_26, v_7, a1, t_99, v_23);
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
let mut v_100: Tstrata_types_PageCursor;
let mut r_109: Tstd_Tuple2_00b809ce;
v_100 = __f0;
{ let __nm_s = v_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_PageCursor::C1(__f0) => {
let mut v_104: u32;
let mut t_105: Big;
v_104 = __f0;
t_105 = __nm_bofu(((v_104) as u128));
r_109 = k_strata_kernel_query_plan_Reader_scan_9771fcd5_u(x_26, v_7, a1, t_105, v_23);
}
_ => {
let mut t_102: Tstrata_types_DomainError;
let mut t_103: Tstrata_types_Result_b82adcc2;
t_102 = k_strata_kernel_query_plan_wrong_cursor_001d6ac0(0u8);
t_103 = Tstrata_types_Result_b82adcc2 { v: Arc::new(__nm_Tstrata_types_Result_b82adcc2::C1(t_102)) };
r_109 = Tstd_Tuple2_00b809ce { f_0: t_103, f_1: x_26 };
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
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
x_112 = r_111;
{ let __nm_s = x_112.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b82adcc2::C0(__f0) => {
let mut v_113: Tstd_Tuple2_40a9dfb6;
let mut t_114: Tstrata_types_StateRevision;
let mut t_115: Tstd_Option_bef930c9;
let mut t_116: Tstrata_types_ReadResult;
let mut t_117: Tstrata_types_Result_65680078;
let mut t_118: Tstd_Option_ff2f1b3a;
v_113 = __f0;
t_114 = a0.f_0.f_2;
t_115 = __nm_cb1c747e34f3723ed();
t_116 = Tstrata_types_ReadResult { f_0: v_113.f_0, f_1: t_114, f_2: x_0.f_0, f_3: v_113.f_1, f_4: t_115 };
t_117 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_116)) };
t_118 = x_112.f_1.f_4;
r_122 = Tstd_Tuple2_ffa61582 { f_0: t_117, f_1: t_118 };
}
__nm_Tstrata_types_Result_b82adcc2::C1(__f0) => {
let mut v_119: Tstrata_types_DomainError;
let mut t_120: Tstrata_types_Result_65680078;
let mut t_121: Tstd_Option_ff2f1b3a;
v_119 = __f0;
t_120 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_119)) };
t_121 = x_112.f_1.f_4;
r_122 = Tstd_Tuple2_ffa61582 { f_0: t_120, f_1: t_121 };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_122;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
let mut v_123: Tstrata_types_TreeDef;
let mut x_124: Tstd_Tuple2_17d1bb08;
let mut r_134: Tstd_Tuple2_ffa61582;
v_123 = __f0.clone();
x_124 = k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u(x_26, v_7, v_123, a4, v_23);
{ let __nm_s = x_124.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a9ac21::C0(__f0) => {
let mut v_125: Tstd_Tuple3_e033cffc;
let mut t_126: Tstrata_types_StateRevision;
let mut t_127: Tstd_Option_bef930c9;
let mut t_128: Tstrata_types_ReadResult;
let mut t_129: Tstrata_types_Result_65680078;
let mut t_130: Tstd_Option_ff2f1b3a;
v_125 = __f0;
t_126 = a0.f_0.f_2;
t_127 = Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C1(v_125.f_1)) };
t_128 = Tstrata_types_ReadResult { f_0: v_125.f_0, f_1: t_126, f_2: x_0.f_0, f_3: v_125.f_2, f_4: t_127 };
t_129 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_128)) };
t_130 = x_124.f_1.f_4;
r_134 = Tstd_Tuple2_ffa61582 { f_0: t_129, f_1: t_130 };
}
__nm_Tstrata_types_Result_05a9ac21::C1(__f0) => {
let mut v_131: Tstrata_types_DomainError;
let mut t_132: Tstrata_types_Result_65680078;
let mut t_133: Tstd_Option_ff2f1b3a;
v_131 = __f0;
t_132 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_131)) };
t_133 = x_124.f_1.f_4;
r_134 = Tstd_Tuple2_ffa61582 { f_0: t_132, f_1: t_133 };
}
_ => {
__nm_trap();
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
r_138 = r_135;
return r_138;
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
r_35 = __nm_cd13f80275934f8c2();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_2: Tstrata_types_Value;
let mut r_34: Tstrata_kernel_query_plan_Resolved;
v_2 = __f0;
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_34 = __nm_c6a0499dae2158113();
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_34 = __nm_ca4590ecef211bce0();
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
r_8 = __nm_ca4590ecef211bce0();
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
r_48 = __nm_c6a0499dae2158113();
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
r_47 = __nm_c6a0499dae2158113();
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

fn k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510__nm_init() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> {
return Arc::new(Vec::<Tstd_Tuple2_eb5678cb>::new());
}

pub fn k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510() -> Arc<Vec<Tstd_Tuple2_eb5678cb>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510, k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510__nm_init)) }

pub fn k_strata_kernel_query_plan_scalar_669f4979(mut a0: Tstrata_types_Value) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = 0u8;
}
_ => {
r_6 = 1u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> {
let mut x_0: Tstrata_kernel_query_plan_QueryPlan;
let mut t_1: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut x_2: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut r_64: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
x_0 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959();
x_2 = { let mut __t = t_1; let __v = x_0; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_15: u8;
let mut r_62: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
t_3 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_15 = 1u8;
} else {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_14: u8;
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_7 = Big::S(1i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Tstrata_types_OrderKey;
let mut t_12: u8;
let mut t_13: u8;
t_9 = Big::S(0i64);
t_10 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.sound_plans", &*{"array: out of bounds"});
} else {
}
t_11 = a1.f_4[__nm_ix(((__nm_btos(t_9)) as u64))].clone();
t_12 = __nm_seq(&*{t_11.f_0}, &*{"$id"});
t_13 = ((t_11.f_1) ^ (1u8));
r_14 = ((t_12) & (t_13));
} else {
r_14 = 0u8;
}
r_15 = r_14;
}
if (r_15) != 0 {
let mut r_61: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_61 = x_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_16: Tstrata_types_Expr;
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_18: Tstd_Option_c840c1c2;
let mut r_60: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = k_std_map_get_72d7be2b_u(t_17, a0.f_1, a1.f_1.clone());
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_60 = x_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_19: Tstrata_types_ObjectTypeDef;
let mut t_20: Arc<Vec<Tstrata_types_Expr>>;
let mut t_21: Arc<Vec<Tstrata_types_Expr>>;
let mut t_22: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
let mut t_24: u64;
let mut t_25: u64;
v_19 = __f0;
t_20 = k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95();
t_21 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_16, t_20);
t_22 = x_2;
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.query_plan.sound_plans");
let mut t_23: Tstrata_types_Expr;
let mut t_27: Tstd_Option_51a4190c;
let mut r_59: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
t_27 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_23, a1.clone());
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_59 = t_22;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_28: Tstd_Tuple2_059acdc9;
let mut r_58: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_28 = __f0;
{ let __nm_s = v_28.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_29: Tstrata_kernel_query_plan_Operand;
let mut t_30: Tstrata_types_Result_567d44e7;
let mut r_42: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_29 = __f0;
t_30 = k_strata_kernel_query_plan_indexable_e8945287_u(v_19.clone(), v_28.f_0);
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_31: Tstd_Tuple2_0a298ea2;
let mut t_32: Tstrata_kernel_query_plan_Probe;
let mut t_33: Tstrata_kernel_query_plan_PlanOrder;
let mut t_34: Tstrata_kernel_query_plan_IndexPlan;
let mut x_35: Tstrata_kernel_query_plan_QueryPlan;
let mut t_38: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>;
let mut t_39: u8;
let mut r_40: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_31 = __f0;
t_32 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_29)) };
t_33 = __nm_ce452cf717c83a965();
t_34 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_31.f_0, f_1: t_32, f_2: t_33 };
x_35 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_34)) };
t_38 = { let __c0 = x_35.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>) };
t_39 = k_std_array_any_cd89bbec_u(t_38, t_22.clone());
if (t_39) != 0 {
r_40 = t_22;
} else {
r_40 = { let mut __t = t_22; let __v = x_35; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
r_42 = t_22;
}
_ => {
__nm_trap();
}
}
}
r_58 = r_42;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_43: Tstrata_kernel_query_plan_Probe;
let mut t_44: Tstrata_types_Result_567d44e7;
let mut r_55: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_43 = __f0;
t_44 = k_strata_kernel_query_plan_indexable_e8945287_u(v_19.clone(), v_28.f_0);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_45: Tstd_Tuple2_0a298ea2;
let mut t_46: Tstrata_kernel_query_plan_PlanOrder;
let mut t_47: Tstrata_kernel_query_plan_IndexPlan;
let mut x_48: Tstrata_kernel_query_plan_QueryPlan;
let mut t_51: Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>;
let mut t_52: u8;
let mut r_53: Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>;
v_45 = __f0;
t_46 = __nm_ce452cf717c83a965();
t_47 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_45.f_0, f_1: v_43, f_2: t_46 };
x_48 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_47)) };
t_51 = { let __c0 = x_48.clone(); (Arc::new(move |_a0: Tstrata_kernel_query_plan_QueryPlan| -> u8 { k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_49(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_QueryPlan) -> u8>) };
t_52 = k_std_array_any_cd89bbec_u(t_51, t_22.clone());
if (t_52) != 0 {
r_53 = t_22;
} else {
r_53 = { let mut __t = t_22; let __v = x_48; __nm_push("strata.kernel.query_plan.sound_plans", &mut __t, __v); __t };
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
r_55 = t_22;
}
_ => {
__nm_trap();
}
}
}
r_58 = r_55;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
r_58 = t_22;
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
t_22 = r_59;
t_24 = (t_24).wrapping_add(1u64);
}
r_60 = t_22;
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
} else {
r_62 = x_2;
}
r_64 = r_62;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
r_64 = x_2;
}
_ => {
__nm_trap();
}
}
}
return r_64;
}

fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95() -> Arc<Vec<Tstrata_types_Expr>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95, k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95__nm_init)) }

fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_QueryPlan>::new());
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959() -> Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959, k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959__nm_init)) }

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_36(mut cp_37: Tstrata_kernel_query_plan_QueryPlan, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
return k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(a0, cp_37);
}

pub fn k_strata_kernel_query_plan_sound_plans_6dba8d55_u_l_49(mut cp_50: Tstrata_kernel_query_plan_QueryPlan, mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
return k_strata_kernel_query_plan_QueryPlan_eq_6ff6acc4_u(a0, cp_50);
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
r_6 = __nm_c5ec0a693e96fd3c1();
}
}
}
r_15 = r_6;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
r_15 = __nm_c5ec0a693e96fd3c1();
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
let mut v_8: Tstrata_types_IndexPosition;
let mut r_14: Tstd_Option_9f82d4c6;
v_8 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_14 = __nm_c5ec0a693e96fd3c1();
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

fn k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6__nm_init() -> Tstd_Option_9f82d4c6 {
let mut t_0: Tstrata_kernel_query_plan_Start;
t_0 = __nm_c8f2f6d5f4c4b3801();
return Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6() -> Tstd_Option_9f82d4c6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6, k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6__nm_init)) }

pub fn k_strata_kernel_query_plan_stream_start_bd5cca96_u(mut a0: Tstrata_kernel_query_plan_Start, mut a1: Tstrata_types_IndexBound) -> Tstd_Option_7793767e {
let mut r_3: Tstd_Option_7793767e;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Start::C0 => {
r_3 = __nm_c630012048abeb1e2();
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

pub fn k_strata_kernel_query_plan_wrong_cursor_001d6ac0(mut a0: u8) -> Tstrata_types_DomainError {
return k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107();
}

fn k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107__nm_init() -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstd_Option_d7d56b19;
t_0 = __nm_cbc40585e8246c5b5();
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = __nm_c7541c5d03b436176();
return Tstrata_types_DomainError { f_0: t_0, f_1: __nm_t58ade8b554129308(), f_2: t_1, f_3: t_2 };
}

pub fn k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107() -> Tstrata_types_DomainError { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107, k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107__nm_init)) }

pub fn k_strata_kernel_read_read_with_stats_08389071_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c) -> Tstrata_types_Result_65680078 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_85: Tstrata_types_Result_65680078;
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0, a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Tstrata_types_DomainError;
t_2 = __nm_c1a0de76569eee8d8();
t_3 = k_strata_kernel_intent_DomainError_new_996df661_u(t_2, __nm_tdaf9fa8b04c447a4());
r_85 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_3)) };
} else {
let mut r_84: Tstrata_types_Result_65680078;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Tstrata_types_DomainError;
t_4 = __nm_cf0c71234f1891674();
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_4, __nm_t76cd6a221d564827());
r_84 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_5)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_6: Tstrata_types_TenantState;
let mut t_7: u8;
let mut r_83: Tstrata_types_Result_65680078;
v_6 = __f0;
t_7 = k_strata_types_TenantId_eq_dc38ce95_u(v_6.f_0.clone(), a2.f_0.clone());
if (t_7) != 0 {
let mut x_8: Tstrata_kernel_rules_Lookup;
let mut r_80: Tstrata_types_Result_65680078;
x_8 = Tstrata_kernel_rules_Lookup { f_0: v_6.clone(), f_1: a0.f_2 };
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
let mut v_9: Tstrata_types_QueryId;
let mut v_10: Tstd_Map_7ba94ddd;
let mut v_11: Tstd_Option_e029f5cd;
let mut v_12: Tstd_Option_05b8896e;
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
v_12 = __f3;
r_80 = k_strata_kernel_query_plan_read_named_7b252a27_u(x_8, v_9, v_10, v_11, v_12, a2, a3);
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
let mut v_13: Tstrata_types_ObjectTypeId;
let mut v_14: Arc<Vec<Tstrata_types_RecordId>>;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut r_79: Tstrata_types_Result_65680078;
v_13 = __f0;
v_14 = __f1;
t_15 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_16 = __nm_bofu((((v_14.len() as u64)) as u128));
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
let mut t_18: Tstrata_types_ErrorKind;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Big;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_DomainError;
t_18 = __nm_cfa2c4bd5bbabe6f5();
t_19 = __nm_bofu(((({v_14}.len() as u64)) as u128));
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_20, &*{" ids in one read is more than the maximum of "});
t_22 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_intent_DomainError_new_996df661_u(t_18, t_24);
r_79 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_25)) };
} else {
let mut t_26: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_27: Tstd_Map_8000f1a8;
let mut t_28: u8;
let mut r_78: Tstrata_types_Result_65680078;
t_26 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_27 = v_6.f_5.f_1.clone();
t_28 = k_std_map_has_603daa88_u(t_26, t_27, v_13.clone());
if (t_28) != 0 {
let mut t_29: Tstrata_types_Result_ead41353;
let mut t_30: Tstrata_types_Result_ead41353;
let mut t_32: u64;
let mut t_33: u64;
let mut r_74: Tstrata_types_Result_65680078;
t_29 = k_strata_kernel_read_read_with_stats_08389071_u_k99425f82();
t_30 = t_29;
t_32 = 0u64;
t_33 = (v_14.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.read.read_with_stats");
let mut t_31: Tstrata_types_RecordId;
let mut r_49: Tstrata_types_Result_ead41353;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = v_14[__nm_ix(t_32)].clone();
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_35: Arc<Vec<Tstrata_types_Record>>;
let mut t_36: Tstrata_types_Result_0fb4ac60;
let mut r_47: Tstrata_types_Result_ead41353;
v_35 = __f0;
t_36 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(x_8.clone(), v_13.clone(), t_31);
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_37: Tstd_Option_f8e46209;
let mut r_45: Tstrata_types_Result_ead41353;
v_37 = __f0;
{ let __nm_s = v_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_45 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_35)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_38: Tstrata_types_Record;
let mut t_39: Tstrata_types_Result_c4a3b3f7;
let mut r_44: Tstrata_types_Result_ead41353;
v_38 = __f0;
t_39 = k_strata_kernel_read_visible_in_a16c2a52_u(x_8.clone(), a2.f_1.clone(), v_38.clone(), a2.f_3.clone());
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_40: u8;
let mut r_42: Tstrata_types_Result_ead41353;
v_40 = __f0;
if (v_40) != 0 {
let mut t_41: Arc<Vec<Tstrata_types_Record>>;
t_41 = { let mut __t = v_35; let __v = v_38; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_42 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_41)) };
} else {
r_42 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_35)) };
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_43: Tstrata_types_DomainError;
v_43 = __f0;
r_44 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_43)) };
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
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_46: Tstrata_types_DomainError;
v_46 = __f0;
r_47 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_48: Tstrata_types_DomainError;
v_48 = __f0;
r_49 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
t_30 = r_49;
t_32 = (t_32).wrapping_add(1u64);
}
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_50: Arc<Vec<Tstrata_types_Record>>;
let mut t_51: Tstrata_types_Result_ead41353;
let mut t_52: Tstrata_types_Result_ead41353;
let mut t_54: u64;
let mut t_55: u64;
let mut r_72: Tstrata_types_Result_65680078;
v_50 = __f0;
t_51 = k_strata_kernel_read_read_with_stats_08389071_u_k99425f82();
t_52 = t_51;
t_54 = 0u64;
t_55 = (v_50.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.read.read_with_stats");
let mut t_53: Tstrata_types_Record;
let mut r_65: Tstrata_types_Result_ead41353;
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = v_50[__nm_ix(t_54)].clone();
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_57: Arc<Vec<Tstrata_types_Record>>;
let mut t_58: Tstd_Set_a4e5261e;
let mut t_59: Tstrata_types_Result_41d419d2;
let mut r_63: Tstrata_types_Result_ead41353;
v_57 = __f0;
t_58 = k_strata_kernel_rules_roles_of_b70b3808_u(v_6.clone(), a2.f_1.clone());
t_59 = k_strata_kernel_read_redact_690b229f_u(x_8.clone(), a2.f_1.clone(), t_58, a2.f_3.clone(), t_53);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_60: Tstrata_types_Record;
let mut t_61: Arc<Vec<Tstrata_types_Record>>;
v_60 = __f0;
t_61 = { let mut __t = v_57; let __v = v_60; __nm_push("strata.kernel.read.read_with_stats", &mut __t, __v); __t };
r_63 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_61)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_62: Tstrata_types_DomainError;
v_62 = __f0;
r_63 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_64: Tstrata_types_DomainError;
v_64 = __f0;
r_65 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_64)) };
}
_ => {
__nm_trap();
}
}
}
t_52 = r_65;
t_54 = (t_54).wrapping_add(1u64);
}
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_66: Arc<Vec<Tstrata_types_Record>>;
let mut t_67: Tstrata_types_SchemaVersion;
let mut t_68: Tstd_Option_05b8896e;
let mut t_69: Tstd_Option_bef930c9;
let mut t_70: Tstrata_types_ReadResult;
v_66 = __f0;
t_67 = v_6.f_5.f_0;
t_68 = __nm_c4c7638dc76247297();
t_69 = __nm_cb1c747e34f3723ed();
t_70 = Tstrata_types_ReadResult { f_0: v_66, f_1: v_6.f_2, f_2: t_67, f_3: t_68, f_4: t_69 };
r_72 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C0(t_70)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_71: Tstrata_types_DomainError;
v_71 = __f0;
r_72 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_72;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_73: Tstrata_types_DomainError;
v_73 = __f0;
r_74 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_74;
} else {
let mut t_75: Tstrata_types_ErrorKind;
let mut t_76: Arc<String>;
let mut t_77: Tstrata_types_DomainError;
t_75 = __nm_cfff64f15c99268f9();
t_76 = __nm_cat(__nm_t9880ae915aa7ed53(), &*{v_13.f_0});
t_77 = k_strata_kernel_intent_DomainError_new_996df661_u(t_75, t_76);
r_78 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_77)) };
}
r_79 = r_78;
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_80;
} else {
let mut t_81: Tstrata_types_ErrorKind;
let mut t_82: Tstrata_types_DomainError;
t_81 = __nm_cf0c71234f1891674();
t_82 = k_strata_kernel_intent_DomainError_new_996df661_u(t_81, __nm_t76cd6a221d564827());
r_83 = Tstrata_types_Result_65680078 { v: Arc::new(__nm_Tstrata_types_Result_65680078::C1(t_82)) };
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
return r_85;
}

fn k_strata_kernel_read_read_with_stats_08389071_u_k99425f82__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_read_read_with_stats_08389071_u_k99425f82() -> Tstrata_types_Result_ead41353 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_read_read_with_stats_08389071_u_k99425f82, k_strata_kernel_read_read_with_stats_08389071_u_k99425f82__nm_init)) }

pub fn k_strata_kernel_read_redact_690b229f_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Record) -> Tstrata_types_Result_41d419d2 {
let mut t_0: Tstrata_types_Principal;
let mut t_1: u8;
let mut r_78: Tstrata_types_Result_41d419d2;
t_0 = __nm_c77900374458a0d90();
t_1 = k_strata_types_Principal_eq_daf11ec5_u(a1.clone(), t_0);
if (t_1) != 0 {
r_78 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
let mut t_2: Tstrata_types_TenantSchema;
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_4: Tstd_Option_c840c1c2;
let mut r_77: Tstrata_types_Result_41d419d2;
t_2 = a0.f_0.f_5.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_72d7be2b_u(t_3, t_2.f_1, a4.f_1.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_77 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeDef;
let mut t_6: Tstd_Option_f8e46209;
let mut t_7: Tstd_Option_f8e46209;
let mut t_8: Tstd_Option_f8e46209;
let mut t_9: Tstd_Map_7ba94ddd;
let mut t_10: Tstd_Option_af2ab5ca;
let mut x_11: Tstrata_kernel_expr_Env;
let mut t_12: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_13: Tstrata_types_Result_ad5e655a;
let mut t_14: Tstrata_types_Result_ad5e655a;
let mut t_16: u64;
let mut t_17: u64;
let mut x_37: Tstrata_types_Result_ad5e655a;
let mut t_38: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_39: Tstrata_types_Result_ad5e655a;
let mut t_40: Tstrata_types_Result_ad5e655a;
let mut t_42: u64;
let mut t_43: u64;
let mut r_76: Tstrata_types_Result_41d419d2;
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
let mut t_15: Tstrata_types_FieldDef;
let mut r_36: Tstrata_types_Result_ad5e655a;
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_12[__nm_ix(t_16)].clone();
{ let __nm_s = t_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_34: Tstrata_types_Result_ad5e655a;
v_19 = __f0.clone();
{ let __nm_s = t_15.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_34 = t_14;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_20: Tstrata_types_Expr;
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_22: u8;
let mut r_33: Tstrata_types_Result_ad5e655a;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = k_std_map_has_2134c802_u(t_21, a4.f_6.clone(), t_15.f_0.clone());
if (t_22) != 0 {
let mut x_23: Tstrata_types_Result_f9bc265d;
let mut r_32: Tstrata_types_Result_ad5e655a;
x_23 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_20.clone(), x_11.clone());
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_24: u8;
let mut r_26: Tstrata_types_Result_ad5e655a;
v_24 = __f0;
if (v_24) != 0 {
r_26 = t_14;
} else {
let mut t_25: Arc<Vec<Tstrata_types_FieldId>>;
t_25 = { let mut __t = v_19; let __v = t_15.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_26 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_25)) };
}
r_32 = r_26;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut t_28: Tstd_Option_6699705b;
let mut r_31: Tstrata_types_Result_ad5e655a;
t_28 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_20, x_11.clone());
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_29: Arc<Vec<Tstrata_types_FieldId>>;
t_29 = { let mut __t = v_19; let __v = t_15.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_31 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_29)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_30: Tstrata_types_DomainError;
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
let mut t_41: Tstrata_types_FieldDef;
let mut r_62: Tstrata_types_Result_ad5e655a;
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_38[__nm_ix(t_42)].clone();
{ let __nm_s = t_40.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
let mut v_45: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_60: Tstrata_types_Result_ad5e655a;
v_45 = __f0.clone();
{ let __nm_s = t_41.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_60 = t_40;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_46: Tstrata_types_Expr;
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_48: u8;
let mut r_59: Tstrata_types_Result_ad5e655a;
v_46 = __f0;
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_48 = k_std_map_has_2134c802_u(t_47, a4.f_6.clone(), t_41.f_0.clone());
if (t_48) != 0 {
let mut x_49: Tstrata_types_Result_f9bc265d;
let mut r_58: Tstrata_types_Result_ad5e655a;
x_49 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_46.clone(), x_11.clone());
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_50: u8;
let mut r_52: Tstrata_types_Result_ad5e655a;
v_50 = __f0;
if (v_50) != 0 {
r_52 = t_40;
} else {
let mut t_51: Arc<Vec<Tstrata_types_FieldId>>;
t_51 = { let mut __t = v_45; let __v = t_41.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_52 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_51)) };
}
r_58 = r_52;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut t_54: Tstd_Option_6699705b;
let mut r_57: Tstrata_types_Result_ad5e655a;
t_54 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_46, x_11.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_55: Arc<Vec<Tstrata_types_FieldId>>;
t_55 = { let mut __t = v_45; let __v = t_41.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_57 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_55)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_56: Tstrata_types_DomainError;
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
let mut v_63: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_64: Big;
let mut t_65: Big;
let mut t_66: u8;
let mut r_74: Tstrata_types_Result_41d419d2;
v_63 = __f0;
t_64 = __nm_bofu((((v_63.len() as u64)) as u128));
t_65 = Big::S(0i64);
t_66 = __nm_beq(t_64, t_65);
if (t_66) != 0 {
r_74 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
let mut t_67: Tstd_Map_53439446;
let mut t_69: u64;
let mut t_70: u64;
let mut t_73: Tstrata_types_Record;
t_67 = a4.f_6;
t_69 = 0u64;
t_70 = (v_63.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.read.redact");
let mut t_68: Tstrata_types_FieldId;
let mut t_72: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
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
let mut v_75: Tstrata_types_DomainError;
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

fn k_strata_kernel_read_redact_690b229f_u_ke05cbc2f__nm_init() -> Tstrata_types_Result_ad5e655a {
let mut t_0: Arc<Vec<Tstrata_types_FieldId>>;
t_0 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
return Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_0)) };
}

pub fn k_strata_kernel_read_redact_690b229f_u_ke05cbc2f() -> Tstrata_types_Result_ad5e655a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_read_redact_690b229f_u_ke05cbc2f, k_strata_kernel_read_redact_690b229f_u_ke05cbc2f__nm_init)) }

pub fn k_strata_kernel_read_visible_in_a16c2a52_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_TenantSchema;
let mut t_1: Tstrata_types_Action;
let mut t_2: Tstrata_types_Resource;
let mut t_3: Tstrata_kernel_rules_Subject;
let mut t_4: Tstd_Option_af2ab5ca;
let mut t_5: Tstd_Tuple3_77dd2460;
let mut r_9: Tstrata_types_Result_c4a3b3f7;
t_0 = a0.f_0.f_5.clone();
t_1 = __nm_cd8553772cad69445();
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
let mut v_6: Tstrata_types_StateNeed;
let mut r_8: Tstrata_types_Result_c4a3b3f7;
v_6 = __f0;
if (t_5.f_0.clone()) != 0 {
r_8 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_5.f_0)) };
} else {
let mut t_7: Tstrata_types_DomainError;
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

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_9c2dd50d, mut a3: u32) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_33: Tstrata_types_Result_ead41353;
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.clone(), a2.clone(), a3)) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Map_4bb70482;
let mut t_4: Tstd_Option_91f6afcc;
let mut r_6: Arc<Vec<Tstd_Tuple2_6f32a235>>;
let mut x_7: Arc<Vec<Tstd_Tuple2_6f32a235>>;
let mut x_8: Big;
let mut r_20: Big;
let mut x_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Arc<Vec<Tstd_Tuple2_6f32a235>>;
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_Record>;
let mut t_28: Arc<Vec<Tstrata_types_Record>>;
let mut t_29: u64;
let mut t_30: u64;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.f_7;
t_4 = k_std_map_get_c0f25c9a_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_6 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_5: Tstd_Map_b6bfd7da;
v_5 = __f0;
r_6 = k_std_map_entries_3e431efe(v_5);
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
x_8 = __nm_bofu((((x_7.len() as u64)) as u128));
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_20 = Big::S(0i64);
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_9: Tstrata_types_RecordId;
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_RecordId>;
let mut x_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_19: Big;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Tstd_Tuple2_6f32a235| -> Tstrata_types_RecordId { k_std_fst_01c26bc0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_RecordId>) };
x_12 = k_std_array_bsearch_b88beb36_u(t_10, t_11, x_7.clone(), v_9);
t_13 = Big::S(0i64);
t_14 = __nm_ble(t_13, x_12.clone());
if (t_14) != 0 {
let mut t_15: Big;
t_15 = Big::S(1i64);
r_19 = __nm_badd(x_12, t_15);
} else {
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
t_16 = Big::S(0i64);
t_17 = __nm_bsub(t_16, x_12);
t_18 = Big::S(1i64);
r_19 = __nm_bsub(t_17, t_18);
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
t_22 = __nm_bsub(x_8, x_21.clone());
t_23 = __nm_bofu(((a3) as u128));
t_24 = k_std_int_min_dc475d91_u(t_22, t_23);
t_25 = __nm_bofu((((x_7.len() as u64)) as u128));
if (((__nm_blt(x_21.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), x_21.clone())) | (__nm_blt(__nm_bsub(t_25.clone(), x_21.clone()), t_24.clone())))))))) != 0 {
__nm_fail("strata.kernel.rules.Lookup.page_of", &*{"array: out of bounds"});
} else {
}
t_26 = __nm_arr_slice("strata.kernel.rules.Lookup.page_of", x_7, ((__nm_btos(x_21)) as u64), ((__nm_btos(t_24)) as u64));
t_27 = { (Arc::new(move |_a0: Tstd_Tuple2_6f32a235| -> Tstrata_types_Record { k_std_snd_ca98b90c(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_Record>) };
t_28 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_29 = 0u64;
t_30 = (t_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.rules.Lookup.page_of");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
{ let __v = (&*(t_27.clone()))(t_26[__nm_ix(t_29)].clone()); __nm_push("strata.kernel.rules.Lookup.page_of", &mut t_28, __v); }
t_29 = (t_29).wrapping_add(1u64);
}
r_33 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_28)) };
} else {
let mut t_32: Tstrata_types_DomainError;
t_32 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_33 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_32)) };
}
return r_33;
}

fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0__nm_init() -> Arc<Vec<Tstd_Tuple2_6f32a235>> {
return Arc::new(Vec::<Tstd_Tuple2_6f32a235>::new());
}

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0() -> Arc<Vec<Tstd_Tuple2_6f32a235>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0, k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0__nm_init)) }

pub fn k_strata_kernel_rules_Lookup_record_8d5eac75_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstrata_types_Result_0fb4ac60 {
let mut x_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_4: Tstrata_types_Result_0fb4ac60;
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(a1.clone(), a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
let mut t_2: Tstd_Option_f8e46209;
t_2 = k_strata_kernel_state_TenantState_record_0f3416b9_u(a0.f_0, a1, a2);
r_4 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_2)) };
} else {
let mut t_3: Tstrata_types_DomainError;
t_3 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_4 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_3)) };
}
return r_4;
}

pub fn k_strata_kernel_rules_Subject_record_2546f624(mut a0: Tstrata_kernel_rules_Subject) -> Tstd_Option_f8e46209 {
let mut r_1: Tstd_Option_f8e46209;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_1 = a0.f_1;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_0: Tstrata_types_Record;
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
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0.clone())) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_rules_assigned_roles_a8e09eeb_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_c3522f9c;
let mut r_3: Tstd_Set_a4e5261e;
let mut x_4: Tstd_Set_a4e5261e;
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_6: Tstd_Set_a4e5261e;
let mut t_8: u64;
let mut t_9: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_30473c54_u(t_0, a0, a2.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_3 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_2: Tstd_Set_a4e5261e;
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
let mut t_7: Tstrata_types_TeamDef;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_12: u8;
let mut r_14: Tstd_Set_a4e5261e;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_12 = k_std_set_has_f7dc0dff_u(t_11, t_7.f_2, a2.clone());
if (t_12) != 0 {
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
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

pub fn k_strata_kernel_rules_authorize_needing_68404312_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple3_77dd2460 {
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut x_4: Arc<String>;
let mut t_5: Tstd_Option_f8e46209;
let mut t_6: Tstd_Map_7ba94ddd;
let mut x_7: Tstrata_kernel_expr_Env;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_9: Tstrata_types_RoleId;
let mut t_10: u8;
let mut r_416: Tstd_Tuple3_77dd2460;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a2.clone());
t_1 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_2 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_3 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_2});
x_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_kernel_rules_Subject_record_2546f624(a6.clone());
t_6 = k_std_map_empty_a5915e25();
x_7 = Tstrata_kernel_expr_Env { f_0: t_5, f_1: a6.f_0, f_2: a6.f_1, f_3: t_6, f_4: a3, f_5: a2.clone(), f_6: x_0.clone(), f_7: a7 };
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_10 = k_std_set_has_4580e789_u(t_8, x_0.clone(), t_9);
if (t_10) != 0 {
let mut t_11: Arc<Vec<Tstrata_types_Check>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Check;
let mut t_17: Arc<Vec<Tstrata_types_Check>>;
let mut t_18: Tstd_Option_d7d56b19;
t_11 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_12 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_13 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_14 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_13});
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t3bc41e5e703883eb(), t_15);
t_17 = { let mut __t = t_11; let __v = t_16; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_18 = __nm_c7541c5d03b436176();
r_416 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_17, f_2: t_18 };
} else {
r_416 = k_strata_kernel_rules_authorize_needing_68404312_u_o0(a5, a4, a0, a2, a1, x_0, x_7);
}
return r_416;
}

fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1, k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1__nm_init)) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195__nm_init() -> Tstrata_types_Result_e4a67d84 {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstd_Option_d7d56b19;
let mut t_2: Tstd_Tuple2_921eda06;
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = __nm_c7541c5d03b436176();
t_2 = Tstd_Tuple2_921eda06 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_2)) };
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195() -> Tstrata_types_Result_e4a67d84 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195, k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195__nm_init)) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b__nm_init() -> Arc<Vec<Tstrata_types_ScopedRole>> {
return Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b() -> Arc<Vec<Tstrata_types_ScopedRole>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b, k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b__nm_init)) }

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_l_124(mut cp_125: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_125);
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o0(mut a5: Tstrata_types_Resource, mut a4: Tstrata_types_Action, mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_Principal, mut a1: Tstrata_types_TenantSchema, mut x_0: Tstd_Set_a4e5261e, mut x_7: Tstrata_kernel_expr_Env) -> Tstd_Tuple3_77dd2460 {
let mut r_27: u8;
let mut r_415: Tstd_Tuple3_77dd2460;
let mut r_416: Tstd_Tuple3_77dd2460;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_19: Tstrata_types_ObjectTypeId;
let mut t_20: Tstd_Option_bdfa7315;
let mut r_25: u8;
v_19 = __f0.clone();
t_20 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_21: Tstrata_types_ObjectAction;
let mut t_22: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_23: Tstd_Set_1aa56dfa;
let mut t_24: Tstrata_types_Grant;
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a2.clone());
t_24 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_19, v_21)) };
r_25 = k_std_set_has_81408bc7_u(t_22, t_23, t_24);
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
_ => {
r_27 = 0u8;
}
}
}
if (r_27) != 0 {
let mut t_28: Arc<Vec<Tstrata_types_Check>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_Check;
let mut t_34: Arc<Vec<Tstrata_types_Check>>;
let mut t_35: Tstd_Option_d7d56b19;
t_28 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_29 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_30 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_31 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_30});
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t49099cb04d19a031(), t_32);
t_34 = { let mut __t = t_28; let __v = t_33; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_35 = __nm_c7541c5d03b436176();
r_415 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_34, f_2: t_35 };
} else {
r_415 = k_strata_kernel_rules_authorize_needing_68404312_u_o1(a1, x_0, a4, a5, x_7, a2);
}
r_416 = r_415;
return r_416;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o1(mut a1: Tstrata_types_TenantSchema, mut x_0: Tstd_Set_a4e5261e, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env, mut a2: Tstrata_types_Principal) -> Tstd_Tuple3_77dd2460 {
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_37: Tstrata_types_Result_e4a67d84;
let mut t_38: Tstrata_types_Result_e4a67d84;
let mut t_40: u64;
let mut t_41: u64;
let mut x_121: Tstrata_types_Result_e4a67d84;
let mut r_130: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_131: Tstrata_types_Result_e4a67d84;
let mut t_133: u64;
let mut t_134: u64;
let mut x_399: Tstrata_types_Result_e4a67d84;
let mut r_414: Tstd_Tuple3_77dd2460;
let mut r_415: Tstd_Tuple3_77dd2460;
t_36 = k_std_map_values_8f64977d(a1.f_6.clone());
t_37 = k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195();
t_38 = t_37;
t_40 = 0u64;
t_41 = (t_36.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_39: Tstrata_types_PolicyDef;
let mut r_120: Tstrata_types_Result_e4a67d84;
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = t_36[__nm_ix(t_40)].clone();
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_43: Tstd_Tuple3_77dd2460;
v_43 = __f0;
r_120 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_43)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_44: Tstd_Tuple2_921eda06;
v_44 = __f0;
r_120 = k_strata_kernel_rules_authorize_needing_68404312_u_o2(x_0.clone(), t_39, a4.clone(), a5.clone(), x_7.clone(), v_44);
}
_ => {
__nm_trap();
}
}
}
t_38 = r_120;
t_40 = (t_40).wrapping_add(1u64);
}
x_121 = t_38;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_122: Tstrata_types_PrincipalId;
let mut r_129: Arc<Vec<Tstrata_types_ScopedRole>>;
v_122 = __f0;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_123: Tstrata_types_ObjectTypeId;
let mut t_126: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_127: Arc<Vec<Tstrata_types_ScopedRole>>;
v_123 = __f0.clone();
t_126 = { let __c0 = v_123; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_authorize_needing_68404312_u_l_124(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_127 = k_strata_kernel_scoped_of_8d431571_u(a1.clone(), v_122);
r_129 = k_std_array_filter_718768e5_u(t_126, t_127);
}
_ => {
r_129 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
}
}
r_130 = r_129;
}
_ => {
r_130 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
}
}
t_131 = x_121;
t_133 = 0u64;
t_134 = (r_130.len() as u64);
'l_L_135: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_132: Tstrata_types_ScopedRole;
let mut r_398: Tstrata_types_Result_e4a67d84;
if ((((t_133) >= (t_134)) as u8)) != 0 {
break 'l_L_135;
} else {
}
t_132 = r_130[__nm_ix(t_133)].clone();
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_136: Tstd_Tuple3_77dd2460;
v_136 = __f0;
r_398 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_136)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_137: Tstd_Tuple2_921eda06;
v_137 = __f0;
r_398 = k_strata_kernel_rules_authorize_needing_68404312_u_o3(t_132, x_7.clone(), a4.clone(), a1.clone(), v_137, a5.clone());
}
_ => {
__nm_trap();
}
}
}
t_131 = r_398;
t_133 = (t_133).wrapping_add(1u64);
}
x_399 = t_131;
{ let __nm_s = x_399;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_400: Tstd_Tuple3_77dd2460;
v_400 = __f0;
r_414 = v_400;
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_401: Tstd_Tuple2_921eda06;
v_401 = __f0;
r_414 = k_strata_kernel_rules_authorize_needing_68404312_u_o12(v_401, a4, a5);
}
_ => {
__nm_trap();
}
}
}
r_415 = r_414;
return r_415;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o10(mut t_132: Tstrata_types_ScopedRole, mut v_139: Tstrata_types_Value, mut v_137: Tstd_Tuple2_921eda06) -> Tstrata_types_Result_e4a67d84 {
let mut t_375: Arc<String>;
let mut t_376: Arc<String>;
let mut t_377: Arc<String>;
let mut t_378: u8;
let mut r_379: Arc<String>;
let mut t_380: Arc<String>;
let mut t_381: Arc<String>;
let mut t_382: Tstrata_types_Check;
let mut t_383: Arc<Vec<Tstrata_types_Check>>;
let mut t_384: Tstd_Tuple2_921eda06;
let mut r_385: Tstrata_types_Result_e4a67d84;
t_375 = t_132.f_1.f_0;
t_376 = __nm_cat(__nm_t76b9b9e6c9f963ec(), &*{t_375});
t_377 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3);
t_378 = k_strata_kernel_types_Value_is_null_1f043704(v_139);
if (t_378) != 0 {
r_379 = __nm_t77413b11a83af426();
} else {
r_379 = __nm_tb4fa2cc3b3605c12();
}
t_380 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_379});
t_381 = __nm_cat(t_377, &*{t_380});
t_382 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_376, t_381);
t_383 = { let mut __t = v_137.f_0; let __v = t_382; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_384 = Tstd_Tuple2_921eda06 { f_0: t_383, f_1: v_137.f_1 };
r_385 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_384)) };
return r_385;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o11(mut t_132: Tstrata_types_ScopedRole, mut v_386: Tstrata_types_EvalError, mut v_137: Tstd_Tuple2_921eda06, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_387: Arc<String>;
let mut t_388: Arc<String>;
let mut t_389: Arc<String>;
let mut t_390: Arc<String>;
let mut t_391: Arc<String>;
let mut t_392: Tstrata_types_Check;
let mut t_393: Arc<Vec<Tstrata_types_Check>>;
let mut r_395: Tstd_Option_d7d56b19;
let mut t_396: Tstd_Tuple2_921eda06;
let mut r_397: Tstrata_types_Result_e4a67d84;
t_387 = t_132.f_1.f_0;
t_388 = __nm_cat(__nm_t76b9b9e6c9f963ec(), &*{t_387});
t_389 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_390 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_386.f_0});
t_391 = __nm_cat(t_389, &*{t_390});
t_392 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_388, t_391);
t_393 = { let mut __t = v_137.f_0; let __v = t_392; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_137.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_395 = k_strata_kernel_expr_missing_d44c9965_u(t_132.f_3, x_7);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_394: Tstrata_types_StateNeed;
v_394 = __f0;
r_395 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_394)) };
}
_ => {
__nm_trap();
}
}
}
t_396 = Tstd_Tuple2_921eda06 { f_0: t_393, f_1: r_395 };
r_397 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_396)) };
return r_397;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o12(mut v_401: Tstd_Tuple2_921eda06, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource) -> Tstd_Tuple3_77dd2460 {
let mut t_402: Big;
let mut t_403: Big;
let mut t_404: u8;
let mut r_413: Tstd_Tuple3_77dd2460;
let mut r_414: Tstd_Tuple3_77dd2460;
t_402 = __nm_bofu((((v_401.f_0.len() as u64)) as u128));
t_403 = Big::S(0i64);
t_404 = __nm_beq(t_402, t_403);
if (t_404) != 0 {
let mut t_405: Arc<Vec<Tstrata_types_Check>>;
let mut t_406: Arc<String>;
let mut t_407: Arc<String>;
let mut t_408: Arc<String>;
let mut t_409: Arc<String>;
let mut t_410: Arc<String>;
let mut t_411: Tstrata_types_Check;
let mut t_412: Arc<Vec<Tstrata_types_Check>>;
t_405 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_406 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_407 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_408 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_407});
t_409 = __nm_cat(t_406, &*{t_408});
t_410 = __nm_cat(__nm_t34ec40d5596e4cca(), &*{t_409});
t_411 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_td11d891040c0dcfc(), t_410);
t_412 = { let mut __t = t_405; let __v = t_411; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
r_413 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: t_412, f_2: v_401.f_1 };
} else {
r_413 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: v_401.f_0, f_2: v_401.f_1 };
}
r_414 = r_413;
return r_414;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o2(mut x_0: Tstd_Set_a4e5261e, mut t_39: Tstrata_types_PolicyDef, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env, mut v_44: Tstd_Tuple2_921eda06) -> Tstrata_types_Result_e4a67d84 {
let mut t_45: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_46: u8;
let mut t_47: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_48: u8;
let mut t_49: u8;
let mut r_55: u8;
let mut t_56: u8;
let mut t_57: u8;
let mut t_58: u8;
let mut r_119: Tstrata_types_Result_e4a67d84;
let mut r_120: Tstrata_types_Result_e4a67d84;
t_45 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_46 = k_std_set_has_4580e789_u(t_45, x_0, t_39.f_1);
t_47 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_48 = k_std_set_has_996aac9e_u(t_47, t_39.f_3, a4.clone());
t_49 = k_strata_types_Resource_eq_ea274497_u(t_39.f_2.clone(), a5.clone());
{ let __nm_s = t_39.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_53: u8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_53 = 1u8;
}
_ => {
r_53 = 0u8;
}
}
}
r_55 = r_53;
}
_ => {
r_55 = 0u8;
}
}
}
t_56 = ((t_49) | (r_55));
t_57 = ((t_48) & (t_56));
t_58 = ((t_46) & (t_57));
if (t_58) != 0 {
let mut r_117: Tstrata_types_Result_e4a67d84;
{ let __nm_s = t_39.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_59: Arc<Vec<Tstrata_types_Check>>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_types_Check;
let mut t_67: Arc<Vec<Tstrata_types_Check>>;
let mut t_68: Tstd_Option_d7d56b19;
let mut t_69: Tstd_Tuple3_77dd2460;
t_59 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_60 = t_39.f_0.f_0;
t_61 = __nm_cat(__nm_t3443643f98558050(), &*{t_60});
t_62 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_63 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_64 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_63});
t_65 = __nm_cat(t_62, &*{t_64});
t_66 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_61, t_65);
t_67 = { let mut __t = t_59; let __v = t_66; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_68 = __nm_c7541c5d03b436176();
t_69 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_67, f_2: t_68 };
r_117 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_69)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_70: Tstrata_types_Expr;
let mut t_71: Tstrata_types_Result_862bda5f;
let mut r_116: Tstrata_types_Result_e4a67d84;
v_70 = __f0;
t_71 = k_strata_kernel_expr_eval_1a19cd7b_u(v_70.clone(), x_7.clone());
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_72: Tstrata_types_Value;
let mut r_79: u8;
let mut r_104: Tstrata_types_Result_e4a67d84;
v_72 = __f0;
{ let __nm_s = v_72.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_73: u8;
v_73 = __f0.clone();
r_79 = v_73;
}
_ => {
r_79 = 0u8;
}
}
}
if (r_79) != 0 {
let mut t_80: Arc<Vec<Tstrata_types_Check>>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_types_Check;
let mut t_91: Arc<Vec<Tstrata_types_Check>>;
let mut t_92: Tstd_Option_d7d56b19;
let mut t_93: Tstd_Tuple3_77dd2460;
t_80 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_81 = t_39.f_0.f_0;
t_82 = __nm_cat(__nm_t3443643f98558050(), &*{t_81});
t_83 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_84 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_85 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_84});
t_86 = __nm_cat(t_83, &*{t_85});
t_87 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70);
t_88 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_87});
t_89 = __nm_cat(t_86, &*{t_88});
t_90 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_82, t_89);
t_91 = { let mut __t = t_80; let __v = t_90; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_92 = __nm_c7541c5d03b436176();
t_93 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_91, f_2: t_92 };
r_104 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_93)) };
} else {
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: u8;
let mut r_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Tstrata_types_Check;
let mut t_102: Arc<Vec<Tstrata_types_Check>>;
let mut t_103: Tstd_Tuple2_921eda06;
t_94 = t_39.f_0.f_0;
t_95 = __nm_cat(__nm_t3443643f98558050(), &*{t_94});
t_96 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70);
t_97 = k_strata_kernel_types_Value_is_null_1f043704(v_72);
if (t_97) != 0 {
r_98 = __nm_t77413b11a83af426();
} else {
r_98 = __nm_tb4fa2cc3b3605c12();
}
t_99 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_98});
t_100 = __nm_cat(t_96, &*{t_99});
t_101 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_95, t_100);
t_102 = { let mut __t = v_44.f_0; let __v = t_101; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_103 = Tstd_Tuple2_921eda06 { f_0: t_102, f_1: v_44.f_1 };
r_104 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_103)) };
}
r_116 = r_104;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_105: Tstrata_types_EvalError;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Tstrata_types_Check;
let mut t_112: Arc<Vec<Tstrata_types_Check>>;
let mut r_114: Tstd_Option_d7d56b19;
let mut t_115: Tstd_Tuple2_921eda06;
v_105 = __f0;
t_106 = t_39.f_0.f_0;
t_107 = __nm_cat(__nm_t3443643f98558050(), &*{t_106});
t_108 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_70.clone());
t_109 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_105.f_0});
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_107, t_110);
t_112 = { let mut __t = v_44.f_0; let __v = t_111; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_44.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_114 = k_strata_kernel_expr_missing_d44c9965_u(v_70, x_7);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_113: Tstrata_types_StateNeed;
v_113 = __f0;
r_114 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
t_115 = Tstd_Tuple2_921eda06 { f_0: t_112, f_1: r_114 };
r_116 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_115)) };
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
r_119 = r_117;
} else {
let mut t_118: Tstd_Tuple2_921eda06;
t_118 = Tstd_Tuple2_921eda06 { f_0: v_44.f_0, f_1: v_44.f_1 };
r_119 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_118)) };
}
r_120 = r_119;
return r_120;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o3(mut t_132: Tstrata_types_ScopedRole, mut x_7: Tstrata_kernel_expr_Env, mut a4: Tstrata_types_Action, mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut a5: Tstrata_types_Resource) -> Tstrata_types_Result_e4a67d84 {
let mut t_138: Tstrata_types_Result_862bda5f;
let mut r_397: Tstrata_types_Result_e4a67d84;
let mut r_398: Tstrata_types_Result_e4a67d84;
t_138 = k_strata_kernel_expr_eval_1a19cd7b_u(t_132.f_3.clone(), x_7.clone());
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_139: Tstrata_types_Value;
v_139 = __f0;
r_397 = k_strata_kernel_rules_authorize_needing_68404312_u_o4(v_139, a4, a1, v_137, t_132, a5, x_7);
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_386: Tstrata_types_EvalError;
v_386 = __f0;
r_397 = k_strata_kernel_rules_authorize_needing_68404312_u_o11(t_132, v_386, v_137, x_7);
}
_ => {
__nm_trap();
}
}
}
r_398 = r_397;
return r_398;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o4(mut v_139: Tstrata_types_Value, mut a4: Tstrata_types_Action, mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut r_146: u8;
let mut r_385: Tstrata_types_Result_e4a67d84;
let mut r_397: Tstrata_types_Result_e4a67d84;
{ let __nm_s = v_139.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_140: u8;
v_140 = __f0.clone();
r_146 = v_140;
}
_ => {
r_146 = 0u8;
}
}
}
if (r_146) != 0 {
r_385 = k_strata_kernel_rules_authorize_needing_68404312_u_o5(a4, a1, v_137, t_132, a5, x_7);
} else {
r_385 = k_strata_kernel_rules_authorize_needing_68404312_u_o10(t_132, v_139, v_137);
}
r_397 = r_385;
return r_397;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o5(mut a4: Tstrata_types_Action, mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_147: Tstd_Option_bdfa7315;
let mut r_374: Tstrata_types_Result_e4a67d84;
let mut r_385: Tstrata_types_Result_e4a67d84;
t_147 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_374 = k_strata_kernel_rules_authorize_needing_68404312_u_o6(a1, v_137, t_132, a4, a5, x_7);
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_251: Tstrata_types_ObjectAction;
v_251 = __f0;
r_374 = k_strata_kernel_rules_authorize_needing_68404312_u_o7(a1, t_132, v_251, a4, a5, v_137, x_7);
}
_ => {
__nm_trap();
}
}
}
r_385 = r_374;
return r_385;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o6(mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_148: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_149: Tstd_Tuple2_921eda06;
let mut t_150: Tstrata_types_Result_e4a67d84;
let mut t_151: Tstrata_types_Result_e4a67d84;
let mut t_153: u64;
let mut t_154: u64;
let mut r_374: Tstrata_types_Result_e4a67d84;
t_148 = k_std_map_values_8f64977d(a1.f_6);
t_149 = Tstd_Tuple2_921eda06 { f_0: v_137.f_0, f_1: v_137.f_1 };
t_150 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_149)) };
t_151 = t_150;
t_153 = 0u64;
t_154 = (t_148.len() as u64);
'l_L_155: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_152: Tstrata_types_PolicyDef;
let mut r_250: Tstrata_types_Result_e4a67d84;
if ((((t_153) >= (t_154)) as u8)) != 0 {
break 'l_L_155;
} else {
}
t_152 = t_148[__nm_ix(t_153)].clone();
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_156: Tstd_Tuple3_77dd2460;
v_156 = __f0;
r_250 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_156)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_157: Tstd_Tuple2_921eda06;
let mut t_158: u8;
let mut t_159: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_160: u8;
let mut t_161: u8;
let mut r_167: u8;
let mut t_168: u8;
let mut t_169: u8;
let mut t_170: u8;
let mut r_249: Tstrata_types_Result_e4a67d84;
v_157 = __f0;
t_158 = k_strata_types_RoleId_eq_72a603d0_u(t_152.f_1, t_132.f_1.clone());
t_159 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_160 = k_std_set_has_996aac9e_u(t_159, t_152.f_3, a4.clone());
t_161 = k_strata_types_Resource_eq_ea274497_u(t_152.f_2.clone(), a5.clone());
{ let __nm_s = t_152.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_165: u8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_165 = 1u8;
}
_ => {
r_165 = 0u8;
}
}
}
r_167 = r_165;
}
_ => {
r_167 = 0u8;
}
}
}
t_168 = ((t_161) | (r_167));
t_169 = ((t_160) & (t_168));
t_170 = ((t_158) & (t_169));
if (t_170) != 0 {
let mut r_247: Tstrata_types_Result_e4a67d84;
{ let __nm_s = t_152.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_171: Arc<Vec<Tstrata_types_Check>>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Tstrata_types_Check;
let mut t_185: Arc<Vec<Tstrata_types_Check>>;
let mut t_186: Tstd_Option_d7d56b19;
let mut t_187: Tstd_Tuple3_77dd2460;
t_171 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_172 = t_152.f_0.f_0;
t_173 = t_132.f_1.f_0.clone();
t_174 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_173});
t_175 = __nm_cat(t_172, &*{t_174});
t_176 = __nm_cat(__nm_t3443643f98558050(), &*{t_175});
t_177 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_178 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_179 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_178});
t_180 = __nm_cat(t_177, &*{t_179});
t_181 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_182 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_181});
t_183 = __nm_cat(t_180, &*{t_182});
t_184 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_176, t_183);
t_185 = { let mut __t = t_171; let __v = t_184; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_186 = __nm_c7541c5d03b436176();
t_187 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_185, f_2: t_186 };
r_247 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_187)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_188: Tstrata_types_Expr;
let mut t_189: Tstrata_types_Result_862bda5f;
let mut r_246: Tstrata_types_Result_e4a67d84;
v_188 = __f0;
t_189 = k_strata_kernel_expr_eval_1a19cd7b_u(v_188.clone(), x_7.clone());
{ let __nm_s = t_189;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_190: Tstrata_types_Value;
let mut r_197: u8;
let mut r_231: Tstrata_types_Result_e4a67d84;
v_190 = __f0;
{ let __nm_s = v_190.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_191: u8;
v_191 = __f0.clone();
r_197 = v_191;
}
_ => {
r_197 = 0u8;
}
}
}
if (r_197) != 0 {
let mut t_198: Arc<Vec<Tstrata_types_Check>>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Tstrata_types_Check;
let mut t_215: Arc<Vec<Tstrata_types_Check>>;
let mut t_216: Tstd_Option_d7d56b19;
let mut t_217: Tstd_Tuple3_77dd2460;
t_198 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_199 = t_152.f_0.f_0;
t_200 = t_132.f_1.f_0.clone();
t_201 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_200});
t_202 = __nm_cat(t_199, &*{t_201});
t_203 = __nm_cat(__nm_t3443643f98558050(), &*{t_202});
t_204 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_205 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_206 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_205});
t_207 = __nm_cat(t_204, &*{t_206});
t_208 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_188);
t_209 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_210 = __nm_cat(__nm_te8800e4c78fe295d(), &*{t_209});
t_211 = __nm_cat(t_208, &*{t_210});
t_212 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_211});
t_213 = __nm_cat(t_207, &*{t_212});
t_214 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_203, t_213);
t_215 = { let mut __t = t_198; let __v = t_214; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_216 = __nm_c7541c5d03b436176();
t_217 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_215, f_2: t_216 };
r_231 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_217)) };
} else {
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: u8;
let mut r_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Tstrata_types_Check;
let mut t_229: Arc<Vec<Tstrata_types_Check>>;
let mut t_230: Tstd_Tuple2_921eda06;
t_218 = t_152.f_0.f_0;
t_219 = t_132.f_1.f_0.clone();
t_220 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_219});
t_221 = __nm_cat(t_218, &*{t_220});
t_222 = __nm_cat(__nm_t3443643f98558050(), &*{t_221});
t_223 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_188);
t_224 = k_strata_kernel_types_Value_is_null_1f043704(v_190);
if (t_224) != 0 {
r_225 = __nm_t77413b11a83af426();
} else {
r_225 = __nm_tb4fa2cc3b3605c12();
}
t_226 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_225});
t_227 = __nm_cat(t_223, &*{t_226});
t_228 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_222, t_227);
t_229 = { let mut __t = v_157.f_0; let __v = t_228; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_230 = Tstd_Tuple2_921eda06 { f_0: t_229, f_1: v_157.f_1 };
r_231 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_230)) };
}
r_246 = r_231;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_232: Tstrata_types_EvalError;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Tstrata_types_Check;
let mut t_242: Arc<Vec<Tstrata_types_Check>>;
let mut r_244: Tstd_Option_d7d56b19;
let mut t_245: Tstd_Tuple2_921eda06;
v_232 = __f0;
t_233 = t_152.f_0.f_0;
t_234 = t_132.f_1.f_0.clone();
t_235 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_234});
t_236 = __nm_cat(t_233, &*{t_235});
t_237 = __nm_cat(__nm_t3443643f98558050(), &*{t_236});
t_238 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_188.clone());
t_239 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_232.f_0});
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_237, t_240);
t_242 = { let mut __t = v_157.f_0; let __v = t_241; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_157.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_244 = k_strata_kernel_expr_missing_d44c9965_u(v_188, x_7.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_243: Tstrata_types_StateNeed;
v_243 = __f0;
r_244 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_243)) };
}
_ => {
__nm_trap();
}
}
}
t_245 = Tstd_Tuple2_921eda06 { f_0: t_242, f_1: r_244 };
r_246 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_245)) };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_246;
}
_ => {
__nm_trap();
}
}
}
r_249 = r_247;
} else {
let mut t_248: Tstd_Tuple2_921eda06;
t_248 = Tstd_Tuple2_921eda06 { f_0: v_157.f_0, f_1: v_157.f_1 };
r_249 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_248)) };
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
t_151 = r_250;
t_153 = (t_153).wrapping_add(1u64);
}
r_374 = t_151;
return r_374;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o7(mut a1: Tstrata_types_TenantSchema, mut t_132: Tstrata_types_ScopedRole, mut v_251: Tstrata_types_ObjectAction, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut v_137: Tstd_Tuple2_921eda06, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_252: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_253: Tstd_Set_1aa56dfa;
let mut t_254: Tstrata_types_Grant;
let mut t_255: u8;
let mut r_373: Tstrata_types_Result_e4a67d84;
let mut r_374: Tstrata_types_Result_e4a67d84;
t_252 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_253 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a1.clone(), t_132.f_1.clone());
t_254 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_132.f_2.clone(), v_251)) };
t_255 = k_std_set_has_81408bc7_u(t_252, t_253, t_254);
if (t_255) != 0 {
r_373 = k_strata_kernel_rules_authorize_needing_68404312_u_o8(t_132, a4, a5);
} else {
r_373 = k_strata_kernel_rules_authorize_needing_68404312_u_o9(a1, v_137, t_132, a4, a5, x_7);
}
r_374 = r_373;
return r_374;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o8(mut t_132: Tstrata_types_ScopedRole, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource) -> Tstrata_types_Result_e4a67d84 {
let mut t_256: Arc<Vec<Tstrata_types_Check>>;
let mut t_257: Arc<String>;
let mut t_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Tstrata_types_Check;
let mut t_267: Arc<Vec<Tstrata_types_Check>>;
let mut t_268: Tstd_Option_d7d56b19;
let mut t_269: Tstd_Tuple3_77dd2460;
let mut r_373: Tstrata_types_Result_e4a67d84;
t_256 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_257 = t_132.f_1.f_0;
t_258 = __nm_cat(__nm_tf10f56694a0b739d(), &*{t_257});
t_259 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_260 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_261 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_260});
t_262 = __nm_cat(t_259, &*{t_261});
t_263 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3);
t_264 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_263});
t_265 = __nm_cat(t_262, &*{t_264});
t_266 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_258, t_265);
t_267 = { let mut __t = t_256; let __v = t_266; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_268 = __nm_c7541c5d03b436176();
t_269 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_267, f_2: t_268 };
r_373 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_269)) };
return r_373;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_o9(mut a1: Tstrata_types_TenantSchema, mut v_137: Tstd_Tuple2_921eda06, mut t_132: Tstrata_types_ScopedRole, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut x_7: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_e4a67d84 {
let mut t_270: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_271: Tstd_Tuple2_921eda06;
let mut t_272: Tstrata_types_Result_e4a67d84;
let mut t_273: Tstrata_types_Result_e4a67d84;
let mut t_275: u64;
let mut t_276: u64;
let mut r_373: Tstrata_types_Result_e4a67d84;
t_270 = k_std_map_values_8f64977d(a1.f_6);
t_271 = Tstd_Tuple2_921eda06 { f_0: v_137.f_0, f_1: v_137.f_1 };
t_272 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_271)) };
t_273 = t_272;
t_275 = 0u64;
t_276 = (t_270.len() as u64);
'l_L_277: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
let mut t_274: Tstrata_types_PolicyDef;
let mut r_372: Tstrata_types_Result_e4a67d84;
if ((((t_275) >= (t_276)) as u8)) != 0 {
break 'l_L_277;
} else {
}
t_274 = t_270[__nm_ix(t_275)].clone();
{ let __nm_s = t_273;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
let mut v_278: Tstd_Tuple3_77dd2460;
v_278 = __f0;
r_372 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_278)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
let mut v_279: Tstd_Tuple2_921eda06;
let mut t_280: u8;
let mut t_281: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_282: u8;
let mut t_283: u8;
let mut r_289: u8;
let mut t_290: u8;
let mut t_291: u8;
let mut t_292: u8;
let mut r_371: Tstrata_types_Result_e4a67d84;
v_279 = __f0;
t_280 = k_strata_types_RoleId_eq_72a603d0_u(t_274.f_1, t_132.f_1.clone());
t_281 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_282 = k_std_set_has_996aac9e_u(t_281, t_274.f_3, a4.clone());
t_283 = k_strata_types_Resource_eq_ea274497_u(t_274.f_2.clone(), a5.clone());
{ let __nm_s = t_274.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_287: u8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_287 = 1u8;
}
_ => {
r_287 = 0u8;
}
}
}
r_289 = r_287;
}
_ => {
r_289 = 0u8;
}
}
}
t_290 = ((t_283) | (r_289));
t_291 = ((t_282) & (t_290));
t_292 = ((t_280) & (t_291));
if (t_292) != 0 {
let mut r_369: Tstrata_types_Result_e4a67d84;
{ let __nm_s = t_274.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_293: Arc<Vec<Tstrata_types_Check>>;
let mut t_294: Arc<String>;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Tstrata_types_Check;
let mut t_307: Arc<Vec<Tstrata_types_Check>>;
let mut t_308: Tstd_Option_d7d56b19;
let mut t_309: Tstd_Tuple3_77dd2460;
t_293 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_294 = t_274.f_0.f_0;
t_295 = t_132.f_1.f_0.clone();
t_296 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_295});
t_297 = __nm_cat(t_294, &*{t_296});
t_298 = __nm_cat(__nm_t3443643f98558050(), &*{t_297});
t_299 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_300 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_301 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_300});
t_302 = __nm_cat(t_299, &*{t_301});
t_303 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_304 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_303});
t_305 = __nm_cat(t_302, &*{t_304});
t_306 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_298, t_305);
t_307 = { let mut __t = t_293; let __v = t_306; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_308 = __nm_c7541c5d03b436176();
t_309 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_307, f_2: t_308 };
r_369 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_309)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_310: Tstrata_types_Expr;
let mut t_311: Tstrata_types_Result_862bda5f;
let mut r_368: Tstrata_types_Result_e4a67d84;
v_310 = __f0;
t_311 = k_strata_kernel_expr_eval_1a19cd7b_u(v_310.clone(), x_7.clone());
{ let __nm_s = t_311;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_312: Tstrata_types_Value;
let mut r_319: u8;
let mut r_353: Tstrata_types_Result_e4a67d84;
v_312 = __f0;
{ let __nm_s = v_312.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_313: u8;
v_313 = __f0.clone();
r_319 = v_313;
}
_ => {
r_319 = 0u8;
}
}
}
if (r_319) != 0 {
let mut t_320: Arc<Vec<Tstrata_types_Check>>;
let mut t_321: Arc<String>;
let mut t_322: Arc<String>;
let mut t_323: Arc<String>;
let mut t_324: Arc<String>;
let mut t_325: Arc<String>;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Arc<String>;
let mut t_330: Arc<String>;
let mut t_331: Arc<String>;
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
let mut t_334: Arc<String>;
let mut t_335: Arc<String>;
let mut t_336: Tstrata_types_Check;
let mut t_337: Arc<Vec<Tstrata_types_Check>>;
let mut t_338: Tstd_Option_d7d56b19;
let mut t_339: Tstd_Tuple3_77dd2460;
t_320 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_321 = t_274.f_0.f_0;
t_322 = t_132.f_1.f_0.clone();
t_323 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_322});
t_324 = __nm_cat(t_321, &*{t_323});
t_325 = __nm_cat(__nm_t3443643f98558050(), &*{t_324});
t_326 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_327 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_328 = __nm_cat(__nm_t48ce91d1cc303714(), &*{t_327});
t_329 = __nm_cat(t_326, &*{t_328});
t_330 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_310);
t_331 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_132.f_3.clone());
t_332 = __nm_cat(__nm_te8800e4c78fe295d(), &*{t_331});
t_333 = __nm_cat(t_330, &*{t_332});
t_334 = __nm_cat(__nm_t8d0ddf9c9fee418c(), &*{t_333});
t_335 = __nm_cat(t_329, &*{t_334});
t_336 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_325, t_335);
t_337 = { let mut __t = t_320; let __v = t_336; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_338 = __nm_c7541c5d03b436176();
t_339 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_337, f_2: t_338 };
r_353 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_339)) };
} else {
let mut t_340: Arc<String>;
let mut t_341: Arc<String>;
let mut t_342: Arc<String>;
let mut t_343: Arc<String>;
let mut t_344: Arc<String>;
let mut t_345: Arc<String>;
let mut t_346: u8;
let mut r_347: Arc<String>;
let mut t_348: Arc<String>;
let mut t_349: Arc<String>;
let mut t_350: Tstrata_types_Check;
let mut t_351: Arc<Vec<Tstrata_types_Check>>;
let mut t_352: Tstd_Tuple2_921eda06;
t_340 = t_274.f_0.f_0;
t_341 = t_132.f_1.f_0.clone();
t_342 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_341});
t_343 = __nm_cat(t_340, &*{t_342});
t_344 = __nm_cat(__nm_t3443643f98558050(), &*{t_343});
t_345 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_310);
t_346 = k_strata_kernel_types_Value_is_null_1f043704(v_312);
if (t_346) != 0 {
r_347 = __nm_t77413b11a83af426();
} else {
r_347 = __nm_tb4fa2cc3b3605c12();
}
t_348 = __nm_cat(__nm_t37ff06bfdfdc9b43(), &*{r_347});
t_349 = __nm_cat(t_345, &*{t_348});
t_350 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_344, t_349);
t_351 = { let mut __t = v_279.f_0; let __v = t_350; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_352 = Tstd_Tuple2_921eda06 { f_0: t_351, f_1: v_279.f_1 };
r_353 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_352)) };
}
r_368 = r_353;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_354: Tstrata_types_EvalError;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
let mut t_357: Arc<String>;
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: Arc<String>;
let mut t_362: Arc<String>;
let mut t_363: Tstrata_types_Check;
let mut t_364: Arc<Vec<Tstrata_types_Check>>;
let mut r_366: Tstd_Option_d7d56b19;
let mut t_367: Tstd_Tuple2_921eda06;
v_354 = __f0;
t_355 = t_274.f_0.f_0;
t_356 = t_132.f_1.f_0.clone();
t_357 = __nm_cat(__nm_tad4f21a841a08fa1(), &*{t_356});
t_358 = __nm_cat(t_355, &*{t_357});
t_359 = __nm_cat(__nm_t3443643f98558050(), &*{t_358});
t_360 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_310.clone());
t_361 = __nm_cat(__nm_t845cbaf71d78daef(), &*{v_354.f_0});
t_362 = __nm_cat(t_360, &*{t_361});
t_363 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_359, t_362);
t_364 = { let mut __t = v_279.f_0; let __v = t_363; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_279.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_366 = k_strata_kernel_expr_missing_d44c9965_u(v_310, x_7.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_365: Tstrata_types_StateNeed;
v_365 = __f0;
r_366 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_365)) };
}
_ => {
__nm_trap();
}
}
}
t_367 = Tstd_Tuple2_921eda06 { f_0: t_364, f_1: r_366 };
r_368 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_367)) };
}
_ => {
__nm_trap();
}
}
}
r_369 = r_368;
}
_ => {
__nm_trap();
}
}
}
r_371 = r_369;
} else {
let mut t_370: Tstd_Tuple2_921eda06;
t_370 = Tstd_Tuple2_921eda06 { f_0: v_279.f_0, f_1: v_279.f_1 };
r_371 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_370)) };
}
r_372 = r_371;
}
_ => {
__nm_trap();
}
}
}
t_273 = r_372;
t_275 = (t_275).wrapping_add(1u64);
}
r_373 = t_273;
return r_373;
}

pub fn k_strata_kernel_rules_effective_permission_f4c239b6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_2: Tstd_Set_1aa56dfa;
let mut t_3: Tstd_Set_1aa56dfa;
let mut t_5: u64;
let mut t_6: u64;
t_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_1 = k_std_set_elements_7ed4fff1(t_0);
t_2 = k_std_set_empty_8023d987();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rules.effective_permissions");
let mut t_4: Tstrata_types_RoleId;
let mut t_8: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_9: Tstd_Set_1aa56dfa;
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

pub fn k_strata_kernel_rules_insufficient_f1fa08ec(mut a0: Tstrata_types_StateNeed) -> Tstrata_types_DomainError {
let mut x_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_2: Tstrata_types_Check;
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<Vec<Tstrata_types_Check>>;
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut t_6: Tstd_Option_d7d56b19;
x_0 = k_strata_kernel_debug_types_StateNeed_daab0f04(a0.clone());
x_1 = __nm_cat(__nm_t55a796e6e2a74813(), &*{x_0.as_str()});
x_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_te9e0780b014284be(), x_0);
t_3 = __nm_c565af3e4c61071da();
t_4 = k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0();
t_5 = { let mut __t = t_4; let __v = x_2; __nm_push("strata.kernel.rules.insufficient", &mut __t, __v); __t };
t_6 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(a0)) };
return Tstrata_types_DomainError { f_0: t_3, f_1: x_1, f_2: t_5, f_3: t_6 };
}

fn k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0, k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0__nm_init)) }

pub fn k_strata_kernel_rules_missing_error_4c4b271b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_6699705b {
let mut t_0: Tstd_Option_d7d56b19;
let mut r_3: Tstd_Option_6699705b;
t_0 = k_strata_kernel_expr_missing_d44c9965_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_3 = __nm_cf1311f71696000e6();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_1: Tstrata_types_StateNeed;
let mut t_2: Tstrata_types_DomainError;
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

pub fn k_strata_kernel_rules_roles_of_b70b3808_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_a4e5261e {
let mut r_8: Tstd_Set_a4e5261e;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_8 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_Principal::C1 => {
let mut t_0: Tstrata_types_RoleId;
t_0 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_8 = k_std_set_singleton_da42c43d(t_0);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
let mut x_2: Tstd_Option_c3522f9c;
let mut r_7: Tstd_Set_a4e5261e;
v_1 = __f0;
x_2 = k_strata_kernel_automation_automation_role_d889f745_u(a0.f_5.clone(), v_1.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
let mut x_3: Tstd_Set_a4e5261e;
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_RoleId;
x_3 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0.f_6, a0.f_5, v_1);
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_7 = k_std_set_insert_d807bca6_u(t_4, x_3, t_5);
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_6: Tstd_Set_a4e5261e;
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

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e(mut a0: Tstrata_types_Action) -> Tstd_Option_bdfa7315 {
let mut r_0: Tstd_Option_bdfa7315;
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
r_0 = __nm_cd4f486d452b67794();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_cc120bd7a76ac76d9();
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7() -> Tstd_Option_bdfa7315 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7, k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7__nm_init)) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_c8f332e4dc8f6f412();
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376() -> Tstd_Option_bdfa7315 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376, k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376__nm_init)) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_c86fce3aa7dcab325();
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a() -> Tstd_Option_bdfa7315 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a, k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a__nm_init)) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_c95badf89945451fb();
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f() -> Tstd_Option_bdfa7315 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f, k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f__nm_init)) }

pub fn k_strata_kernel_schema_Permission_grants_2675fc16(mut a0: Tstrata_types_Permission) -> Arc<Vec<Tstrata_types_Grant>> {
let mut r_13: Arc<Vec<Tstrata_types_Grant>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Permission::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<Vec<Tstrata_types_Grant>>;
let mut t_2: Tstrata_types_Grant;
v_0 = __f0;
t_1 = k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006();
t_2 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_0)) };
r_13 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.schema.Permission.grants", &mut __t, __v); __t };
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
let mut v_3: Tstrata_types_ObjectTypeId;
let mut v_4: Tstd_Set_ce3f58bf;
let mut t_5: Arc<Vec<Tstrata_types_ObjectAction>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant>;
let mut t_9: Arc<Vec<Tstrata_types_Grant>>;
let mut t_10: u64;
let mut t_11: u64;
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

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006() -> Arc<Vec<Tstrata_types_Grant>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006, k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006__nm_init)) }

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_l_6(mut cp_7: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Grant {
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_7, a0)) };
}

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_TeamDef>> {
let mut r_1: Arc<Vec<Tstrata_types_TeamDef>>;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_1 = k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_0: Tstd_Map_190c4ff7;
v_0 = __f0;
r_1 = k_std_map_values_372d457e(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093__nm_init() -> Arc<Vec<Tstrata_types_TeamDef>> {
return Arc::new(Vec::<Tstrata_types_TeamDef>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093() -> Arc<Vec<Tstrata_types_TeamDef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093, k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093__nm_init)) }

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_1aa56dfa {
let mut r_2: Tstd_Option_236bd226;
let mut x_3: Tstd_Option_236bd226;
let mut r_5: Arc<Vec<Tstrata_types_Permission>>;
let mut x_6: Arc<Vec<Tstrata_types_Permission>>;
let mut t_7: Arc<Vec<Tstrata_types_Grant>>;
let mut t_8: Arc<Vec<Tstrata_types_Grant>>;
let mut t_10: u64;
let mut t_11: u64;
let mut x_14: Arc<Vec<Tstrata_types_Grant>>;
let mut t_15: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d6ed177d::C0 => {
r_2 = __nm_c2f6602f79962d4fa();
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
let mut v_0: Tstd_Map_31574068;
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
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
let mut v_4: Arc<Vec<Tstrata_types_Permission>>;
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
let mut t_9: Tstrata_types_Permission;
let mut t_13: Arc<Vec<Tstrata_types_Grant>>;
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

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e__nm_init() -> Arc<Vec<Tstrata_types_Grant>> {
return Arc::new(Vec::<Tstrata_types_Grant>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e() -> Arc<Vec<Tstrata_types_Grant>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e, k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e__nm_init)) }

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796__nm_init() -> Arc<Vec<Tstrata_types_Permission>> {
return Arc::new(Vec::<Tstrata_types_Permission>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796() -> Arc<Vec<Tstrata_types_Permission>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796, k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796__nm_init)) }

pub fn k_strata_kernel_scoped_of_8d431571_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_ScopedRole>> {
let mut r_4: Arc<Vec<Tstrata_types_ScopedRole>>;
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_4 = k_strata_kernel_scoped_of_8d431571_u_k507a52e5();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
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

pub fn k_strata_kernel_scoped_of_8d431571_u_k507a52e5() -> Arc<Vec<Tstrata_types_ScopedRole>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_scoped_of_8d431571_u_k507a52e5, k_strata_kernel_scoped_of_8d431571_u_k507a52e5__nm_init)) }

pub fn k_strata_kernel_scoped_of_8d431571_u_l_1(mut cp_2: Tstrata_types_PrincipalId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_2);
}

pub fn k_strata_kernel_state_Coverage_covers_2cb063c5_u(mut a0: Tstrata_types_Coverage, mut a1: Tstrata_types_StateNeed) -> u8 {
let mut r_44: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Coverage::C0 => {
r_44 = 1u8;
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
let mut v_0: Tstd_Set_434a496e;
let mut t_1: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_2: u8;
let mut r_43: u8;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_2 = k_std_set_has_7d2aed3f_u(t_1, v_0.clone(), a1.clone());
if (t_2) != 0 {
r_43 = 1u8;
} else {
let mut r_42: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
let mut v_3: Tstrata_types_ObjectTypeId;
let mut t_5: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_StateNeed;
v_3 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_6 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_3)) };
r_42 = k_std_set_has_7d2aed3f_u(t_5, v_0, t_6);
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
let mut v_7: Tstrata_types_ObjectTypeId;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_StateNeed;
v_7 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_7)) };
r_42 = k_std_set_has_7d2aed3f_u(t_10, v_0, t_11);
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
let mut v_13: Tstrata_types_ObjectTypeId;
let mut t_16: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_17: Tstrata_types_StateNeed;
v_13 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_13)) };
r_42 = k_std_set_has_7d2aed3f_u(t_16, v_0, t_17);
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
let mut v_18: Tstrata_types_ObjectTypeId;
let mut t_20: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_21: Tstrata_types_StateNeed;
v_18 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_18)) };
r_42 = k_std_set_has_7d2aed3f_u(t_20, v_0, t_21);
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_23: Tstrata_types_ObjectTypeId;
let mut t_30: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_31: Tstrata_types_StateNeed;
v_23 = __f0;
t_30 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_23)) };
r_42 = k_std_set_has_7d2aed3f_u(t_30, v_0, t_31);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_32: Tstrata_types_ObjectTypeId;
let mut t_39: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_40: Tstrata_types_StateNeed;
v_32 = __f0;
t_39 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_40 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_32)) };
r_42 = k_std_set_has_7d2aed3f_u(t_39, v_0, t_40);
}
_ => {
r_42 = 0u8;
}
}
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
return r_44;
}

pub fn k_strata_kernel_state_NULL_cf02bf33(mut a0: u8) -> Tstrata_types_Value {
return __nm_c053eefea213274eb();
}

pub fn k_strata_kernel_state_Record_get_4ef205d7_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId) -> Tstrata_types_Value {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c822ccc5;
let mut r_3: Tstrata_types_Value;
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_3d9cea3a_u(t_0, a0.f_6, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_3 = k_strata_kernel_state_NULL_cf02bf33(0u8);
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_2: Tstrata_types_Value;
v_2 = __f0;
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_state_TenantState_record_0f3416b9_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstd_Option_f8e46209 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_91f6afcc;
let mut r_4: Tstd_Option_f8e46209;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_c0f25c9a_u(t_0, a0.f_7, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_4 = __nm_c2ad431bdd3230290();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_2: Tstd_Map_b6bfd7da;
let mut t_3: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
r_4 = k_std_map_get_2f66a4fd_u(t_3, v_2, a2);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_types_FieldType_ref_target_01044950(mut a0: Tstrata_types_FieldType) -> Tstd_Option_7c596d00 {
let mut r_15: Tstd_Option_7c596d00;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut v_1: Tstrata_types_OnDelete;
let mut t_2: Tstd_Tuple3_80823475;
v_0 = __f0;
v_1 = __f1;
t_2 = Tstd_Tuple3_80823475 { f_0: v_0, f_1: v_1, f_2: 0u8 };
r_15 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_2)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_3: Tstrata_types_FieldType;
let mut r_11: Tstd_Option_7c596d00;
v_3 = __f0;
{ let __nm_s = v_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_4: Tstrata_types_ObjectTypeId;
let mut v_5: Tstrata_types_OnDelete;
let mut t_6: Tstd_Tuple3_80823475;
v_4 = __f0;
v_5 = __f1;
t_6 = Tstd_Tuple3_80823475 { f_0: v_4, f_1: v_5, f_2: 1u8 };
r_11 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C1(t_6)) };
}
_ => {
r_11 = __nm_c3be3d1401b04b4c7();
}
}
}
r_15 = r_11;
}
_ => {
r_15 = __nm_c3be3d1401b04b4c7();
}
}
}
return r_15;
}

pub fn k_strata_kernel_types_Value_is_null_1f043704(mut a0: Tstrata_types_Value) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_types_owner_role_01c29659(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_owner_role_01c29659_k5d714dac();
}

fn k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: __nm_t1040e350f8141b2e() };
}

pub fn k_strata_kernel_types_owner_role_01c29659_k5d714dac() -> Tstrata_types_RoleId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_types_owner_role_01c29659_k5d714dac, k_strata_kernel_types_owner_role_01c29659_k5d714dac__nm_init)) }

pub fn k_strata_kernel_types_public_role_c2db6245(mut a0: u8) -> Tstrata_types_RoleId {
return k_strata_kernel_types_public_role_c2db6245_k610d61a8();
}

fn k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: __nm_t81aab85281e0c45f() };
}

pub fn k_strata_kernel_types_public_role_c2db6245_k610d61a8() -> Tstrata_types_RoleId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_types_public_role_c2db6245_k610d61a8, k_strata_kernel_types_public_role_c2db6245_k610d61a8__nm_init)) }

struct __nm_Ks {
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c079952335442a15b: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c0b013b4f828b2743: std::cell::RefCell<Option<Tstrata_kernel_query_plan_End>>,
__nm_c0b211b0b6b0d61b4: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
__nm_c0d1130738e181488: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c0dea5eb309ec0d97: std::cell::RefCell<Option<Tstd_Option_9c2dd50d>>,
__nm_c12b78aca4344a45f: std::cell::RefCell<Option<Tstd_Option_c822ccc5>>,
__nm_c1a0de76569eee8d8: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c1b702981a87e507f: std::cell::RefCell<Option<Tstd_Option_960e8fd3>>,
__nm_c1cb97e7aea4839a7: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
__nm_c2204d3ecf77bfbc6: std::cell::RefCell<Option<Tstd_Option_bb81b09c>>,
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c2f6602f79962d4fa: std::cell::RefCell<Option<Tstd_Option_236bd226>>,
__nm_c39be7b67c33bbd00: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c3be3d1401b04b4c7: std::cell::RefCell<Option<Tstd_Option_7c596d00>>,
__nm_c3c38e3731f53ecd3: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c40fe626116957586: std::cell::RefCell<Option<Tstd_Option_0e9265c3>>,
__nm_c4406cf77e749bec8: std::cell::RefCell<Option<Tstd_Ordering>>,
__nm_c47e228dc861c67ea: std::cell::RefCell<Option<Tstd_Option_be7687be>>,
__nm_c4c7638dc76247297: std::cell::RefCell<Option<Tstd_Option_05b8896e>>,
__nm_c4d585f84faff0289: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c4dc67e8346867aff: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c55222d24c48abbd7: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
__nm_c5581865b997b95ce: std::cell::RefCell<Option<Tstrata_kernel_query_plan_QueryPlan>>,
__nm_c565af3e4c61071da: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c5ec0a693e96fd3c1: std::cell::RefCell<Option<Tstd_Option_9f82d4c6>>,
__nm_c630012048abeb1e2: std::cell::RefCell<Option<Tstd_Option_7793767e>>,
__nm_c63b58db0ea682dc4: std::cell::RefCell<Option<Tstd_Ordering>>,
__nm_c6a0499dae2158113: std::cell::RefCell<Option<Tstrata_kernel_query_plan_Resolved>>,
__nm_c748d5846b8237367: std::cell::RefCell<Option<Tstd_Option_af2ab5ca>>,
__nm_c7541c5d03b436176: std::cell::RefCell<Option<Tstd_Option_d7d56b19>>,
__nm_c77900374458a0d90: std::cell::RefCell<Option<Tstrata_types_Principal>>,
__nm_c81b90d32d0bbff26: std::cell::RefCell<Option<Tstd_Option_d8ae6517>>,
__nm_c849d5159edbca3dc: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_c86fce3aa7dcab325: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_c8980303cc5222626: std::cell::RefCell<Option<Tstrata_types_Expr>>,
__nm_c89ca33b24182fe79: std::cell::RefCell<Option<Tstd_Option_4d2b4fbd>>,
__nm_c8f2f6d5f4c4b3801: std::cell::RefCell<Option<Tstrata_kernel_query_plan_Start>>,
__nm_c8f332e4dc8f6f412: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_c948c4bcc47824dab: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c95badf89945451fb: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_c969d2bfe37756acf: std::cell::RefCell<Option<Tstd_Option_ff2f1b3a>>,
__nm_c983bbe54bab08cd4: std::cell::RefCell<Option<Tstd_Option_c3522f9c>>,
__nm_c98c7ca382314218e: std::cell::RefCell<Option<Tstd_Option_1153bb03>>,
__nm_c9a93ecca2af2ec5d: std::cell::RefCell<Option<Tstd_Option_d8d9c43b>>,
__nm_c9bd4ad998a21d944: std::cell::RefCell<Option<Tstrata_kernel_query_plan_End>>,
__nm_c9d373b63f6c42c90: std::cell::RefCell<Option<Tstd_Option_cd91190e>>,
__nm_c9f673f5a2a69a1cd: std::cell::RefCell<Option<Tstd_Option_fe180200>>,
__nm_ca05056f23871c564: std::cell::RefCell<Option<Tstd_Option_51a4190c>>,
__nm_ca27f583841fead17: std::cell::RefCell<Option<Tstd_Option_c7491922>>,
__nm_ca4031d6280991d54: std::cell::RefCell<Option<Tstrata_types_Shape>>,
__nm_ca4590ecef211bce0: std::cell::RefCell<Option<Tstrata_kernel_query_plan_Resolved>>,
__nm_ca5c460900df92390: std::cell::RefCell<Option<Tstd_Option_db8da725>>,
__nm_ca84fc4e093690a3d: std::cell::RefCell<Option<Tstd_Option_34ed3045>>,
__nm_cb1c747e34f3723ed: std::cell::RefCell<Option<Tstd_Option_bef930c9>>,
__nm_cb2c5fbf66129cd23: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cbb0a8aa7379e001d: std::cell::RefCell<Option<Tstd_Option_59b01493>>,
__nm_cbc40585e8246c5b5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cc120bd7a76ac76d9: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_ccf7bdee992812be3: std::cell::RefCell<Option<Tstrata_kernel_query_plan_Operand>>,
__nm_cd13f80275934f8c2: std::cell::RefCell<Option<Tstrata_kernel_query_plan_Resolved>>,
__nm_cd4f486d452b67794: std::cell::RefCell<Option<Tstd_Option_bdfa7315>>,
__nm_cd61bfcc30a3c7c2a: std::cell::RefCell<Option<Tstd_Ordering>>,
__nm_cd73a0f4de3d891cc: std::cell::RefCell<Option<Tstrata_types_Expr>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cd97ee056c543aca5: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_ce452cf717c83a965: std::cell::RefCell<Option<Tstrata_kernel_query_plan_PlanOrder>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cf0c71234f1891674: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cf1311f71696000e6: std::cell::RefCell<Option<Tstd_Option_6699705b>>,
__nm_cf16e0cad431f522d: std::cell::RefCell<Option<Tstrata_kernel_query_plan_End>>,
__nm_cf22da2df691ccc87: std::cell::RefCell<Option<Tstd_Option_e957be88>>,
__nm_cfa2c4bd5bbabe6f5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cfd7a0b61ec6c5d34: std::cell::RefCell<Option<Tstd_Option_b0897ed0>>,
__nm_cfff64f15c99268f9: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_t016f98a9635c7c33: std::cell::RefCell<Option<Arc<String>>>,
__nm_t020220ccbf0b0aaa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t026ddbcdf94bb9e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t030393d72718b642: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0564d40907a81a20: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0975288d0e7b577e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0ab7e99f85fffc71: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0b5c76170b30dd0a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0bcdd6f9ef392993: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0e0575826b48ca44: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0e826d759e6f6fb5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t144efb3e57b7f4b1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t147bb94a94d87089: std::cell::RefCell<Option<Arc<String>>>,
__nm_t14d884f2d85b50b6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t15cf6f3eb0b2d6d0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t16e5e07391663283: std::cell::RefCell<Option<Arc<String>>>,
__nm_t19a8ac2a85bdac0e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1a2bf721f2bbc389: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1a8ecd217493c0a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1cbe2c3134e0ac8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e384b53d9f9f063: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e4c5332e54ceae0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t20cda1a2a283c406: std::cell::RefCell<Option<Arc<String>>>,
__nm_t21ff3a8b81f5b0ab: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2279f79158ea7472: std::cell::RefCell<Option<Arc<String>>>,
__nm_t258a1e4b80338236: std::cell::RefCell<Option<Arc<String>>>,
__nm_t27b2cf6447c93c30: std::cell::RefCell<Option<Arc<String>>>,
__nm_t293eb564e11f0780: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b06a397736a6827: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2bdd614fcb6ccba3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t330d018e85c070ac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t33788065f57c5828: std::cell::RefCell<Option<Arc<String>>>,
__nm_t342967f5872e9640: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3443643f98558050: std::cell::RefCell<Option<Arc<String>>>,
__nm_t34ec40d5596e4cca: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35f5a9d53ca7f267: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36dcc78845bf56a2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37e236fe44b47346: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37ff06bfdfdc9b43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t385bf7f3e66b4eba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t39894d2441d20853: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a17d52cd659c0ac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b140fd6ebd8fd73: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b8cd80840d11ba8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3bc41e5e703883eb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3c5aeb5c0a86ceb8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3dfa92cf0770a7a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t431f77e4d2b517de: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4321983836e4199f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4456975ac489300d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4539b6b32416426e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t468ea366965c92ea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48ce91d1cc303714: std::cell::RefCell<Option<Arc<String>>>,
__nm_t49099cb04d19a031: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4a083b85c2f932cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4baf4c15162fbb2b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4cfe04af4dda8281: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4ead36615eb69424: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4ebf50e7eadbafe6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4f5409aadd269e7c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5048edee0aab0de5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t525b8a727ecb8f16: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5260650a9abd9bde: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5360e10c02f30dc2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5534a739d9d20f7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t55a796e6e2a74813: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58ade8b554129308: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58c8a9722fc546a8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5903b5e6bc15b8ed: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5abcc2f43b5de8f2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5bf55db4d309c43c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5caba1b6f875b78d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5cb69644eea3cb65: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5cb79b34cf139381: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5ecffb9a4a99476b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t60265979e9b68a26: std::cell::RefCell<Option<Arc<String>>>,
__nm_t604a7d77e9238547: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6288ef56f7273a52: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b16b525440c66c1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b3a51fd8ac7a6d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6b942daf902a27a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6bb5503a21e16070: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ddef9ab3676c4a7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ff621dbdc720f9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7067a6eec88c27b9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72837e700429d137: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72abdabd1ba9e6aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73c39676df36e7a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t74fc3d2cefeeff3c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t76b9b9e6c9f963ec: std::cell::RefCell<Option<Arc<String>>>,
__nm_t76cd6a221d564827: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77413b11a83af426: std::cell::RefCell<Option<Arc<String>>>,
__nm_t77ad6e5353d9880e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t79790f7b5ae47301: std::cell::RefCell<Option<Arc<String>>>,
__nm_t79aef6c576b4c77a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7b7e6b232f3ae025: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7b97bd8aec032247: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7d088546e4384d00: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7d2744876416b8ae: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7e15593219a5c010: std::cell::RefCell<Option<Arc<String>>>,
__nm_t806cee69beaf2805: std::cell::RefCell<Option<Arc<String>>>,
__nm_t81aab85281e0c45f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t835ee9e2a8ddc9b9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t83ffbce60b62dd64: std::cell::RefCell<Option<Arc<String>>>,
__nm_t845cbaf71d78daef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t85b8a7c4413c1b38: std::cell::RefCell<Option<Arc<String>>>,
__nm_t86c1a12869404014: std::cell::RefCell<Option<Arc<String>>>,
__nm_t89d60fc329ef21b7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8a53c05961107e0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8c924dbcc041f269: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d0ddf9c9fee418c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8e18b6d102b7559f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t914e0fcb24e8fba3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9230f6337ef9df60: std::cell::RefCell<Option<Arc<String>>>,
__nm_t945abf4c7178574f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96edf8b66b5ed670: std::cell::RefCell<Option<Arc<String>>>,
__nm_t975caf8125214109: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9880ae915aa7ed53: std::cell::RefCell<Option<Arc<String>>>,
__nm_t995e708dbd48dbac: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9b6f773ca321876b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9d9e7e604f0b9448: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9da0d72fcbfcf519: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9f017a9d645012c2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9fa5a261ab02946c: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta1c644921e38110b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta275af5eea1b9e1e: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta45055dd782b6bf5: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta59d23c59408040f: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta79dc0c08fc9336b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7ce2e9ba5625416: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta80dca30531fbe90: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta95f8ff22f7d6031: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab52609e76b500d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tad4f21a841a08fa1: std::cell::RefCell<Option<Arc<String>>>,
__nm_taf8b082d79710d8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tafe937620bd1256f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb4c96ed605367a7c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb4fa2cc3b3605c12: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb6de26b1bbd9d889: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb774f43c919cd362: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb91ea74054fa0b9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9da67b8d20cad93: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9e0216f5f77d9cd: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbb2fcd486f632f1f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbeebe9748c706a7f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc004e1c1c6dfe911: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc010e61e87718a88: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc03d9f88b4b8fd69: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc3dd9d8ca95ff476: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4522a444aceff5b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc514fc8ce804aafe: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc53076276e0c0460: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc5cdababc933a5f6: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc68c3812d6b485ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc6a75dc591a18b2d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcd1baad4935da9c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_td0d85b739f0d7558: std::cell::RefCell<Option<Arc<String>>>,
__nm_td11d891040c0dcfc: std::cell::RefCell<Option<Arc<String>>>,
__nm_td124620b3dfc6828: std::cell::RefCell<Option<Arc<String>>>,
__nm_td581b20c7077afd4: std::cell::RefCell<Option<Arc<String>>>,
__nm_td908d1a805aa0d75: std::cell::RefCell<Option<Arc<String>>>,
__nm_tda199bfacab9eaf2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaa18e78549b2fe7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaf9fa8b04c447a4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdb37e21d694f3b64: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdbd301b66a566134: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc08fd4b33c93f1e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tde17a19a338f845f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdedb540cc20281e7: std::cell::RefCell<Option<Arc<String>>>,
__nm_te075a63141d4228c: std::cell::RefCell<Option<Arc<String>>>,
__nm_te14a0e7367e5f154: std::cell::RefCell<Option<Arc<String>>>,
__nm_te3ca256e584378cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_te46c69f6326f4773: std::cell::RefCell<Option<Arc<String>>>,
__nm_te624daf3a98cbb7d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te81c311aa928f18e: std::cell::RefCell<Option<Arc<String>>>,
__nm_te8800e4c78fe295d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te88e93ef3437097d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te8c3a8eaa31e378d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te951750f2c5ba3b7: std::cell::RefCell<Option<Arc<String>>>,
__nm_te95850d222b07583: std::cell::RefCell<Option<Arc<String>>>,
__nm_te9e0780b014284be: std::cell::RefCell<Option<Arc<String>>>,
__nm_teb79b8839102eddf: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecb33fca1e10cfc7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf10f56694a0b739d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf1328dece72f67ae: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf4e1a7f171f8b89a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf70a09c2b56fff15: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf7b28048d9c03414: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf8052105d22ab7c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfcf780d655761898: std::cell::RefCell<Option<Arc<String>>>,
k_std_array_filter_59a5e8fa_u_kb0d60501: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c9bbe0e9>>>>,
k_std_map_empty_c746780d: std::cell::RefCell<Option<Tstd_Map_1853843c>>,
k_std_map_empty_c746780d_k70ac766d: std::cell::RefCell<Option<Tstd_Map_1853843c>>,
k_strata_kernel_debug_str_366768f8_k27edc633: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161: std::cell::RefCell<Option<Tstrata_types_Result_7ece02a5>>,
k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_json_text_9f83c7e0_k1aca4643: std::cell::RefCell<Option<Arc<Vec<u8>>>>,
k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128: std::cell::RefCell<Option<Tstrata_types_Result_b389dc1d>>,
k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58: std::cell::RefCell<Option<Tstrata_types_Result_b389dc1d>>,
k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41: std::cell::RefCell<Option<Tstrata_types_Result_7a93bc8b>>,
k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e: std::cell::RefCell<Option<Tstrata_types_Result_7a93bc8b>>,
k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983: std::cell::RefCell<Option<Arc<Vec<u32>>>>,
k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d: std::cell::RefCell<Option<Tstd_Tuple2_ae8f356c>>,
k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee: std::cell::RefCell<Option<Big>>,
k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368: std::cell::RefCell<Option<Tstrata_types_Result_bbb79185>>,
k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982: std::cell::RefCell<Option<Tstrata_types_Result_bbb79185>>,
k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551: std::cell::RefCell<Option<Tstrata_types_Result_f9bc265d>>,
k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474: std::cell::RefCell<Option<Tstrata_types_Result_f9bc265d>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d: std::cell::RefCell<Option<Tstd_Option_4876a7a4>>,
k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7: std::cell::RefCell<Option<Tstrata_types_Result_862bda5f>>,
k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c: std::cell::RefCell<Option<Tstrata_types_Result_05a9ac21>>,
k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1: std::cell::RefCell<Option<Tstrata_types_Result_7c8f0d18>>,
k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017: std::cell::RefCell<Option<Tstrata_types_Result_48a6c641>>,
k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_RecordId>>>>,
k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_94ed71ff>>>>,
k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_RecordId>>>>,
k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Record>>>>,
k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3: std::cell::RefCell<Option<Tstrata_types_Result_475e6759>>,
k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3: std::cell::RefCell<Option<Tstd_Option_1153bb03>>,
k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9: std::cell::RefCell<Option<Tstrata_types_Result_b4953279>>,
k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e: std::cell::RefCell<Option<Tstrata_types_Result_ead41353>>,
k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd: std::cell::RefCell<Option<Big>>,
k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Record>>>>,
k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d: std::cell::RefCell<Option<Tstd_Option_e957be88>>,
k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3: std::cell::RefCell<Option<Tstd_Option_c822ccc5>>,
k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28: std::cell::RefCell<Option<Tstrata_types_Result_3de91a2c>>,
k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Record>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_3e60253a>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912: std::cell::RefCell<Option<Tstrata_kernel_query_plan_QueryPlan>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Expr>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_059acdc9>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435: std::cell::RefCell<Option<Tstrata_kernel_query_plan_QueryPlan>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_query_plan_Atom>>>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98: std::cell::RefCell<Option<Tstd_Option_db8da725>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4: std::cell::RefCell<Option<Tstd_Option_db8da725>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d: std::cell::RefCell<Option<Tstd_Option_db8da725>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_eb5678cb>>>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_StateNeed>>>>,
k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe: std::cell::RefCell<Option<Tstrata_types_Result_b82adcc2>>,
k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_eb5678cb>>>>,
k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Expr>>>>,
k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_query_plan_QueryPlan>>>>,
k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6: std::cell::RefCell<Option<Tstd_Option_9f82d4c6>>,
k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107: std::cell::RefCell<Option<Tstrata_types_DomainError>>,
k_strata_kernel_read_read_with_stats_08389071_u_k99425f82: std::cell::RefCell<Option<Tstrata_types_Result_ead41353>>,
k_strata_kernel_read_redact_690b229f_u_ke05cbc2f: std::cell::RefCell<Option<Tstrata_types_Result_ad5e655a>>,
k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_6f32a235>>>>,
k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195: std::cell::RefCell<Option<Tstrata_types_Result_e4a67d84>>,
k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_ScopedRole>>>>,
k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7: std::cell::RefCell<Option<Tstd_Option_bdfa7315>>,
k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376: std::cell::RefCell<Option<Tstd_Option_bdfa7315>>,
k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a: std::cell::RefCell<Option<Tstd_Option_bdfa7315>>,
k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f: std::cell::RefCell<Option<Tstd_Option_bdfa7315>>,
k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Grant>>>>,
k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_TeamDef>>>>,
k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Grant>>>>,
k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Permission>>>>,
k_strata_kernel_scoped_of_8d431571_u_k507a52e5: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_ScopedRole>>>>,
k_strata_kernel_types_owner_role_01c29659_k5d714dac: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
k_strata_kernel_types_public_role_c2db6245_k610d61a8: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c079952335442a15b: std::cell::RefCell::new(None), __nm_c0b013b4f828b2743: std::cell::RefCell::new(None), __nm_c0b211b0b6b0d61b4: std::cell::RefCell::new(None), __nm_c0d1130738e181488: std::cell::RefCell::new(None), __nm_c0dea5eb309ec0d97: std::cell::RefCell::new(None), __nm_c12b78aca4344a45f: std::cell::RefCell::new(None), __nm_c1a0de76569eee8d8: std::cell::RefCell::new(None), __nm_c1b702981a87e507f: std::cell::RefCell::new(None), __nm_c1cb97e7aea4839a7: std::cell::RefCell::new(None), __nm_c2204d3ecf77bfbc6: std::cell::RefCell::new(None), __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c2f6602f79962d4fa: std::cell::RefCell::new(None), __nm_c39be7b67c33bbd00: std::cell::RefCell::new(None), __nm_c3be3d1401b04b4c7: std::cell::RefCell::new(None), __nm_c3c38e3731f53ecd3: std::cell::RefCell::new(None), __nm_c40fe626116957586: std::cell::RefCell::new(None), __nm_c4406cf77e749bec8: std::cell::RefCell::new(None), __nm_c47e228dc861c67ea: std::cell::RefCell::new(None), __nm_c4c7638dc76247297: std::cell::RefCell::new(None), __nm_c4d585f84faff0289: std::cell::RefCell::new(None), __nm_c4dc67e8346867aff: std::cell::RefCell::new(None), __nm_c55222d24c48abbd7: std::cell::RefCell::new(None), __nm_c5581865b997b95ce: std::cell::RefCell::new(None), __nm_c565af3e4c61071da: std::cell::RefCell::new(None), __nm_c5ec0a693e96fd3c1: std::cell::RefCell::new(None), __nm_c630012048abeb1e2: std::cell::RefCell::new(None), __nm_c63b58db0ea682dc4: std::cell::RefCell::new(None), __nm_c6a0499dae2158113: std::cell::RefCell::new(None), __nm_c748d5846b8237367: std::cell::RefCell::new(None), __nm_c7541c5d03b436176: std::cell::RefCell::new(None), __nm_c77900374458a0d90: std::cell::RefCell::new(None), __nm_c81b90d32d0bbff26: std::cell::RefCell::new(None), __nm_c849d5159edbca3dc: std::cell::RefCell::new(None), __nm_c86fce3aa7dcab325: std::cell::RefCell::new(None), __nm_c8980303cc5222626: std::cell::RefCell::new(None), __nm_c89ca33b24182fe79: std::cell::RefCell::new(None), __nm_c8f2f6d5f4c4b3801: std::cell::RefCell::new(None), __nm_c8f332e4dc8f6f412: std::cell::RefCell::new(None), __nm_c948c4bcc47824dab: std::cell::RefCell::new(None), __nm_c95badf89945451fb: std::cell::RefCell::new(None), __nm_c969d2bfe37756acf: std::cell::RefCell::new(None), __nm_c983bbe54bab08cd4: std::cell::RefCell::new(None), __nm_c98c7ca382314218e: std::cell::RefCell::new(None), __nm_c9a93ecca2af2ec5d: std::cell::RefCell::new(None), __nm_c9bd4ad998a21d944: std::cell::RefCell::new(None), __nm_c9d373b63f6c42c90: std::cell::RefCell::new(None), __nm_c9f673f5a2a69a1cd: std::cell::RefCell::new(None), __nm_ca05056f23871c564: std::cell::RefCell::new(None), __nm_ca27f583841fead17: std::cell::RefCell::new(None), __nm_ca4031d6280991d54: std::cell::RefCell::new(None), __nm_ca4590ecef211bce0: std::cell::RefCell::new(None), __nm_ca5c460900df92390: std::cell::RefCell::new(None), __nm_ca84fc4e093690a3d: std::cell::RefCell::new(None), __nm_cb1c747e34f3723ed: std::cell::RefCell::new(None), __nm_cb2c5fbf66129cd23: std::cell::RefCell::new(None), __nm_cbb0a8aa7379e001d: std::cell::RefCell::new(None), __nm_cbc40585e8246c5b5: std::cell::RefCell::new(None), __nm_cc120bd7a76ac76d9: std::cell::RefCell::new(None), __nm_ccf7bdee992812be3: std::cell::RefCell::new(None), __nm_cd13f80275934f8c2: std::cell::RefCell::new(None), __nm_cd4f486d452b67794: std::cell::RefCell::new(None), __nm_cd61bfcc30a3c7c2a: std::cell::RefCell::new(None), __nm_cd73a0f4de3d891cc: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_cd97ee056c543aca5: std::cell::RefCell::new(None), __nm_ce452cf717c83a965: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cf0c71234f1891674: std::cell::RefCell::new(None), __nm_cf1311f71696000e6: std::cell::RefCell::new(None), __nm_cf16e0cad431f522d: std::cell::RefCell::new(None), __nm_cf22da2df691ccc87: std::cell::RefCell::new(None), __nm_cfa2c4bd5bbabe6f5: std::cell::RefCell::new(None), __nm_cfd7a0b61ec6c5d34: std::cell::RefCell::new(None), __nm_cfff64f15c99268f9: std::cell::RefCell::new(None), __nm_t016f98a9635c7c33: std::cell::RefCell::new(None), __nm_t020220ccbf0b0aaa: std::cell::RefCell::new(None), __nm_t026ddbcdf94bb9e5: std::cell::RefCell::new(None), __nm_t030393d72718b642: std::cell::RefCell::new(None), __nm_t0564d40907a81a20: std::cell::RefCell::new(None), __nm_t0975288d0e7b577e: std::cell::RefCell::new(None), __nm_t0ab7e99f85fffc71: std::cell::RefCell::new(None), __nm_t0b5c76170b30dd0a: std::cell::RefCell::new(None), __nm_t0bcdd6f9ef392993: std::cell::RefCell::new(None), __nm_t0e0575826b48ca44: std::cell::RefCell::new(None), __nm_t0e826d759e6f6fb5: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t144efb3e57b7f4b1: std::cell::RefCell::new(None), __nm_t147bb94a94d87089: std::cell::RefCell::new(None), __nm_t14d884f2d85b50b6: std::cell::RefCell::new(None), __nm_t15cf6f3eb0b2d6d0: std::cell::RefCell::new(None), __nm_t16e5e07391663283: std::cell::RefCell::new(None), __nm_t19a8ac2a85bdac0e: std::cell::RefCell::new(None), __nm_t1a2bf721f2bbc389: std::cell::RefCell::new(None), __nm_t1a8ecd217493c0a3: std::cell::RefCell::new(None), __nm_t1cbe2c3134e0ac8e: std::cell::RefCell::new(None), __nm_t1e384b53d9f9f063: std::cell::RefCell::new(None), __nm_t1e4c5332e54ceae0: std::cell::RefCell::new(None), __nm_t20cda1a2a283c406: std::cell::RefCell::new(None), __nm_t21ff3a8b81f5b0ab: std::cell::RefCell::new(None), __nm_t2279f79158ea7472: std::cell::RefCell::new(None), __nm_t258a1e4b80338236: std::cell::RefCell::new(None), __nm_t27b2cf6447c93c30: std::cell::RefCell::new(None), __nm_t293eb564e11f0780: std::cell::RefCell::new(None), __nm_t2b06a397736a6827: std::cell::RefCell::new(None), __nm_t2bdd614fcb6ccba3: std::cell::RefCell::new(None), __nm_t330d018e85c070ac: std::cell::RefCell::new(None), __nm_t33788065f57c5828: std::cell::RefCell::new(None), __nm_t342967f5872e9640: std::cell::RefCell::new(None), __nm_t3443643f98558050: std::cell::RefCell::new(None), __nm_t34ec40d5596e4cca: std::cell::RefCell::new(None), __nm_t35f5a9d53ca7f267: std::cell::RefCell::new(None), __nm_t36dcc78845bf56a2: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t37e236fe44b47346: std::cell::RefCell::new(None), __nm_t37ff06bfdfdc9b43: std::cell::RefCell::new(None), __nm_t385bf7f3e66b4eba: std::cell::RefCell::new(None), __nm_t39894d2441d20853: std::cell::RefCell::new(None), __nm_t3a17d52cd659c0ac: std::cell::RefCell::new(None), __nm_t3b140fd6ebd8fd73: std::cell::RefCell::new(None), __nm_t3b8cd80840d11ba8: std::cell::RefCell::new(None), __nm_t3bc41e5e703883eb: std::cell::RefCell::new(None), __nm_t3c5aeb5c0a86ceb8: std::cell::RefCell::new(None), __nm_t3dfa92cf0770a7a6: std::cell::RefCell::new(None), __nm_t431f77e4d2b517de: std::cell::RefCell::new(None), __nm_t4321983836e4199f: std::cell::RefCell::new(None), __nm_t4456975ac489300d: std::cell::RefCell::new(None), __nm_t4539b6b32416426e: std::cell::RefCell::new(None), __nm_t468ea366965c92ea: std::cell::RefCell::new(None), __nm_t48ce91d1cc303714: std::cell::RefCell::new(None), __nm_t49099cb04d19a031: std::cell::RefCell::new(None), __nm_t4a083b85c2f932cb: std::cell::RefCell::new(None), __nm_t4baf4c15162fbb2b: std::cell::RefCell::new(None), __nm_t4cfe04af4dda8281: std::cell::RefCell::new(None), __nm_t4ead36615eb69424: std::cell::RefCell::new(None), __nm_t4ebf50e7eadbafe6: std::cell::RefCell::new(None), __nm_t4f5409aadd269e7c: std::cell::RefCell::new(None), __nm_t5048edee0aab0de5: std::cell::RefCell::new(None), __nm_t525b8a727ecb8f16: std::cell::RefCell::new(None), __nm_t5260650a9abd9bde: std::cell::RefCell::new(None), __nm_t5360e10c02f30dc2: std::cell::RefCell::new(None), __nm_t5534a739d9d20f7f: std::cell::RefCell::new(None), __nm_t55a796e6e2a74813: std::cell::RefCell::new(None), __nm_t58ade8b554129308: std::cell::RefCell::new(None), __nm_t58c8a9722fc546a8: std::cell::RefCell::new(None), __nm_t5903b5e6bc15b8ed: std::cell::RefCell::new(None), __nm_t5abcc2f43b5de8f2: std::cell::RefCell::new(None), __nm_t5bf55db4d309c43c: std::cell::RefCell::new(None), __nm_t5caba1b6f875b78d: std::cell::RefCell::new(None), __nm_t5cb69644eea3cb65: std::cell::RefCell::new(None), __nm_t5cb79b34cf139381: std::cell::RefCell::new(None), __nm_t5ecffb9a4a99476b: std::cell::RefCell::new(None), __nm_t60265979e9b68a26: std::cell::RefCell::new(None), __nm_t604a7d77e9238547: std::cell::RefCell::new(None), __nm_t6288ef56f7273a52: std::cell::RefCell::new(None), __nm_t6b16b525440c66c1: std::cell::RefCell::new(None), __nm_t6b3a51fd8ac7a6d4: std::cell::RefCell::new(None), __nm_t6b942daf902a27a5: std::cell::RefCell::new(None), __nm_t6bb5503a21e16070: std::cell::RefCell::new(None), __nm_t6ddef9ab3676c4a7: std::cell::RefCell::new(None), __nm_t6ff621dbdc720f9a: std::cell::RefCell::new(None), __nm_t7067a6eec88c27b9: std::cell::RefCell::new(None), __nm_t72837e700429d137: std::cell::RefCell::new(None), __nm_t72abdabd1ba9e6aa: std::cell::RefCell::new(None), __nm_t73c39676df36e7a3: std::cell::RefCell::new(None), __nm_t74fc3d2cefeeff3c: std::cell::RefCell::new(None), __nm_t76b9b9e6c9f963ec: std::cell::RefCell::new(None), __nm_t76cd6a221d564827: std::cell::RefCell::new(None), __nm_t77413b11a83af426: std::cell::RefCell::new(None), __nm_t77ad6e5353d9880e: std::cell::RefCell::new(None), __nm_t79790f7b5ae47301: std::cell::RefCell::new(None), __nm_t79aef6c576b4c77a: std::cell::RefCell::new(None), __nm_t7b7e6b232f3ae025: std::cell::RefCell::new(None), __nm_t7b97bd8aec032247: std::cell::RefCell::new(None), __nm_t7d088546e4384d00: std::cell::RefCell::new(None), __nm_t7d2744876416b8ae: std::cell::RefCell::new(None), __nm_t7e15593219a5c010: std::cell::RefCell::new(None), __nm_t806cee69beaf2805: std::cell::RefCell::new(None), __nm_t81aab85281e0c45f: std::cell::RefCell::new(None), __nm_t835ee9e2a8ddc9b9: std::cell::RefCell::new(None), __nm_t83ffbce60b62dd64: std::cell::RefCell::new(None), __nm_t845cbaf71d78daef: std::cell::RefCell::new(None), __nm_t85b8a7c4413c1b38: std::cell::RefCell::new(None), __nm_t86c1a12869404014: std::cell::RefCell::new(None), __nm_t89d60fc329ef21b7: std::cell::RefCell::new(None), __nm_t8a53c05961107e0d: std::cell::RefCell::new(None), __nm_t8c924dbcc041f269: std::cell::RefCell::new(None), __nm_t8d0ddf9c9fee418c: std::cell::RefCell::new(None), __nm_t8e18b6d102b7559f: std::cell::RefCell::new(None), __nm_t914e0fcb24e8fba3: std::cell::RefCell::new(None), __nm_t9230f6337ef9df60: std::cell::RefCell::new(None), __nm_t945abf4c7178574f: std::cell::RefCell::new(None), __nm_t96edf8b66b5ed670: std::cell::RefCell::new(None), __nm_t975caf8125214109: std::cell::RefCell::new(None), __nm_t9880ae915aa7ed53: std::cell::RefCell::new(None), __nm_t995e708dbd48dbac: std::cell::RefCell::new(None), __nm_t9b6f773ca321876b: std::cell::RefCell::new(None), __nm_t9d9e7e604f0b9448: std::cell::RefCell::new(None), __nm_t9da0d72fcbfcf519: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_t9f017a9d645012c2: std::cell::RefCell::new(None), __nm_t9fa5a261ab02946c: std::cell::RefCell::new(None), __nm_ta1c644921e38110b: std::cell::RefCell::new(None), __nm_ta275af5eea1b9e1e: std::cell::RefCell::new(None), __nm_ta45055dd782b6bf5: std::cell::RefCell::new(None), __nm_ta59d23c59408040f: std::cell::RefCell::new(None), __nm_ta79dc0c08fc9336b: std::cell::RefCell::new(None), __nm_ta7ce2e9ba5625416: std::cell::RefCell::new(None), __nm_ta80dca30531fbe90: std::cell::RefCell::new(None), __nm_ta95f8ff22f7d6031: std::cell::RefCell::new(None), __nm_tab52609e76b500d8: std::cell::RefCell::new(None), __nm_tad4f21a841a08fa1: std::cell::RefCell::new(None), __nm_taf8b082d79710d8e: std::cell::RefCell::new(None), __nm_tafe937620bd1256f: std::cell::RefCell::new(None), __nm_tb4c96ed605367a7c: std::cell::RefCell::new(None), __nm_tb4fa2cc3b3605c12: std::cell::RefCell::new(None), __nm_tb6de26b1bbd9d889: std::cell::RefCell::new(None), __nm_tb774f43c919cd362: std::cell::RefCell::new(None), __nm_tb91ea74054fa0b9a: std::cell::RefCell::new(None), __nm_tb9da67b8d20cad93: std::cell::RefCell::new(None), __nm_tb9e0216f5f77d9cd: std::cell::RefCell::new(None), __nm_tbb2fcd486f632f1f: std::cell::RefCell::new(None), __nm_tbeebe9748c706a7f: std::cell::RefCell::new(None), __nm_tc004e1c1c6dfe911: std::cell::RefCell::new(None), __nm_tc010e61e87718a88: std::cell::RefCell::new(None), __nm_tc03d9f88b4b8fd69: std::cell::RefCell::new(None), __nm_tc3dd9d8ca95ff476: std::cell::RefCell::new(None), __nm_tc4522a444aceff5b: std::cell::RefCell::new(None), __nm_tc514fc8ce804aafe: std::cell::RefCell::new(None), __nm_tc53076276e0c0460: std::cell::RefCell::new(None), __nm_tc5cdababc933a5f6: std::cell::RefCell::new(None), __nm_tc68c3812d6b485ba: std::cell::RefCell::new(None), __nm_tc6a75dc591a18b2d: std::cell::RefCell::new(None), __nm_tcd1baad4935da9c5: std::cell::RefCell::new(None), __nm_td0d85b739f0d7558: std::cell::RefCell::new(None), __nm_td11d891040c0dcfc: std::cell::RefCell::new(None), __nm_td124620b3dfc6828: std::cell::RefCell::new(None), __nm_td581b20c7077afd4: std::cell::RefCell::new(None), __nm_td908d1a805aa0d75: std::cell::RefCell::new(None), __nm_tda199bfacab9eaf2: std::cell::RefCell::new(None), __nm_tdaa18e78549b2fe7: std::cell::RefCell::new(None), __nm_tdaf9fa8b04c447a4: std::cell::RefCell::new(None), __nm_tdb37e21d694f3b64: std::cell::RefCell::new(None), __nm_tdbd301b66a566134: std::cell::RefCell::new(None), __nm_tdc08fd4b33c93f1e: std::cell::RefCell::new(None), __nm_tde17a19a338f845f: std::cell::RefCell::new(None), __nm_tdedb540cc20281e7: std::cell::RefCell::new(None), __nm_te075a63141d4228c: std::cell::RefCell::new(None), __nm_te14a0e7367e5f154: std::cell::RefCell::new(None), __nm_te3ca256e584378cb: std::cell::RefCell::new(None), __nm_te46c69f6326f4773: std::cell::RefCell::new(None), __nm_te624daf3a98cbb7d: std::cell::RefCell::new(None), __nm_te81c311aa928f18e: std::cell::RefCell::new(None), __nm_te8800e4c78fe295d: std::cell::RefCell::new(None), __nm_te88e93ef3437097d: std::cell::RefCell::new(None), __nm_te8c3a8eaa31e378d: std::cell::RefCell::new(None), __nm_te951750f2c5ba3b7: std::cell::RefCell::new(None), __nm_te95850d222b07583: std::cell::RefCell::new(None), __nm_te9e0780b014284be: std::cell::RefCell::new(None), __nm_teb79b8839102eddf: std::cell::RefCell::new(None), __nm_tecb33fca1e10cfc7: std::cell::RefCell::new(None), __nm_tf10f56694a0b739d: std::cell::RefCell::new(None), __nm_tf1328dece72f67ae: std::cell::RefCell::new(None), __nm_tf4e1a7f171f8b89a: std::cell::RefCell::new(None), __nm_tf70a09c2b56fff15: std::cell::RefCell::new(None), __nm_tf7b28048d9c03414: std::cell::RefCell::new(None), __nm_tf8052105d22ab7c5: std::cell::RefCell::new(None), __nm_tfcf780d655761898: std::cell::RefCell::new(None), k_std_array_filter_59a5e8fa_u_kb0d60501: std::cell::RefCell::new(None), k_std_map_empty_c746780d: std::cell::RefCell::new(None), k_std_map_empty_c746780d_k70ac766d: std::cell::RefCell::new(None), k_strata_kernel_debug_str_366768f8_k27edc633: std::cell::RefCell::new(None), k_strata_kernel_debug_types_IndexBound_fec7ed95_k0254d74a: std::cell::RefCell::new(None), k_strata_kernel_debug_types_IndexPosition_a0d3e96c_k5364696d: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k3335d5ef: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k4216f69d: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k45d37bf4: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k5fb85c0a: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k7ab31a8b: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_k9953059d: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_kc08e882e: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerNeed_f4404449_kc7089eea: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerOwner_224ff0c5_k88fa93a6: std::cell::RefCell::new(None), k_strata_kernel_debug_types_LedgerOwner_224ff0c5_kd0180f1c: std::cell::RefCell::new(None), k_strata_kernel_debug_types_Resource_2b5dfc2e_k5492c0cc: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k11fcf18b: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k2192873b: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k3252c039: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k7c8affef: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_k95bc04cb: std::cell::RefCell::new(None), k_strata_kernel_debug_types_StateNeed_daab0f04_kad085dd7: std::cell::RefCell::new(None), k_strata_kernel_expr_Scopes_follow_1bc7a87a_u_ked413161: std::cell::RefCell::new(None), k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56: std::cell::RefCell::new(None), k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab: std::cell::RefCell::new(None), k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a: std::cell::RefCell::new(None), k_strata_kernel_intent_DomainError_new_996df661_u_kefbcffd0: std::cell::RefCell::new(None), k_strata_kernel_json_text_9f83c7e0_k1aca4643: std::cell::RefCell::new(None), k_strata_kernel_model_FieldId_new_e8fb91f0_k3c999128: std::cell::RefCell::new(None), k_strata_kernel_model_FieldId_new_e8fb91f0_kfe0f5d58: std::cell::RefCell::new(None), k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k7e049a41: std::cell::RefCell::new(None), k_strata_kernel_model_ObjectTypeId_new_a0bd6147_k9ebb5a4e: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_1ed4a1d9_u_ke81941d2: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3338f249_u_ka61d9595: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3550992f_k7e8d7983: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3550992f_k8044b37d: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u_k1d97c957: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_5d347665_u_k019407ae: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2bac6dee: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_k2e7928cd: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u_kd4b5a18f: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_99b29a62_ka1536368: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_9b46794f_k8a410af9: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_bb09982c_k5fde1982: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_k5d5b3551: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_c7897f17_u_ke256c474: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k2c8c492e: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k568bcece: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k77f7a504: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_d767be75_u_k8d810f7d: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_ecc17e13_u_k4c9f61f7: std::cell::RefCell::new(None), k_strata_kernel_model_core_tenant_rule_lan_f713735d_u_k5d2d0c09: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k29e0403c: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k2f47f4c1: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_k5e2f1017: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kbc178b12: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_descenda_8ccd6204_u_kedb73bec: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_descenda_e6ca56a4_u_k1254dab7: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_k6d996f04: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_evaluate_72879edc_u_kead152ae: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_index_26451b77_u_ka20cb2a1: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_index_lo_162ab9e3_u_k4f2f07e3: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k29e032aa: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_k88dddfb3: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_keyed_0ba260e2_u_kf99d0ff9: std::cell::RefCell::new(None), k_strata_kernel_query_plan_Reader_window_084c6731_u_k91c2027e: std::cell::RefCell::new(None), k_strata_kernel_query_plan_estimate_1c8481f0_u_k29da71fd: std::cell::RefCell::new(None), k_strata_kernel_query_plan_fetch_c93eca5f_u_k01121e1b: std::cell::RefCell::new(None), k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d: std::cell::RefCell::new(None), k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3: std::cell::RefCell::new(None), k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2: std::cell::RefCell::new(None), k_strata_kernel_query_plan_page_size_57a74bdd_u_k59be006b: std::cell::RefCell::new(None), k_strata_kernel_query_plan_page_size_57a74bdd_u_kaaf32b28: std::cell::RefCell::new(None), k_strata_kernel_query_plan_pair_page_4a1187d5_u_k448fae3c: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k31915e98: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k51eee6b4: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k532b7d00: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k6d95dc27: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k77b9622b: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_k940ad48d: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kacbd523b: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kb6234e80: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kc4f8b60b: std::cell::RefCell::new(None), k_strata_kernel_query_plan_range_streams_eb3c9ba9_u_kd2cfaeee: std::cell::RefCell::new(None), k_strata_kernel_query_plan_read_missing_wi_0147f859_u_k8a25ba4d: std::cell::RefCell::new(None), k_strata_kernel_query_plan_read_named_with_c2f5adbd_u_kc34333fe: std::cell::RefCell::new(None), k_strata_kernel_query_plan_resolve_1acd0202_u_ke8ae1510: std::cell::RefCell::new(None), k_strata_kernel_query_plan_sound_plans_6dba8d55_u_k1a501b95: std::cell::RefCell::new(None), k_strata_kernel_query_plan_sound_plans_6dba8d55_u_keb4d8959: std::cell::RefCell::new(None), k_strata_kernel_query_plan_start_of_a78a3ee4_u_kb92a16d6: std::cell::RefCell::new(None), k_strata_kernel_query_plan_wrong_cursor_001d6ac0_k7da81107: std::cell::RefCell::new(None), k_strata_kernel_read_read_with_stats_08389071_u_k99425f82: std::cell::RefCell::new(None), k_strata_kernel_read_redact_690b229f_u_ke05cbc2f: std::cell::RefCell::new(None), k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0: std::cell::RefCell::new(None), k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1: std::cell::RefCell::new(None), k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195: std::cell::RefCell::new(None), k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b: std::cell::RefCell::new(None), k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0: std::cell::RefCell::new(None), k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7: std::cell::RefCell::new(None), k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376: std::cell::RefCell::new(None), k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a: std::cell::RefCell::new(None), k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f: std::cell::RefCell::new(None), k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006: std::cell::RefCell::new(None), k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093: std::cell::RefCell::new(None), k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e: std::cell::RefCell::new(None), k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796: std::cell::RefCell::new(None), k_strata_kernel_scoped_of_8d431571_u_k507a52e5: std::cell::RefCell::new(None), k_strata_kernel_types_owner_role_01c29659_k5d714dac: std::cell::RefCell::new(None), k_strata_kernel_types_public_role_c2db6245_k610d61a8: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c079952335442a15b() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c079952335442a15b, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) })) }
#[inline]
fn __nm_c0b013b4f828b2743() -> Tstrata_kernel_query_plan_End { __NM_KS.with(|k| __nm_kget(&k.__nm_c0b013b4f828b2743, || Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C2) })) }
#[inline]
fn __nm_c0b211b0b6b0d61b4() -> Tstd_Option_4876a7a4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0b211b0b6b0d61b4, || Tstd_Option_4876a7a4 { v: Arc::new(__nm_Tstd_Option_4876a7a4::C0) })) }
#[inline]
fn __nm_c0d1130738e181488() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c0d1130738e181488, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) })) }
#[inline]
fn __nm_c0dea5eb309ec0d97() -> Tstd_Option_9c2dd50d { __NM_KS.with(|k| __nm_kget(&k.__nm_c0dea5eb309ec0d97, || Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) })) }
#[inline]
fn __nm_c12b78aca4344a45f() -> Tstd_Option_c822ccc5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c12b78aca4344a45f, || Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) })) }
#[inline]
fn __nm_c1a0de76569eee8d8() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c1a0de76569eee8d8, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) })) }
#[inline]
fn __nm_c1b702981a87e507f() -> Tstd_Option_960e8fd3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b702981a87e507f, || Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) })) }
#[inline]
fn __nm_c1cb97e7aea4839a7() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1cb97e7aea4839a7, || Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) })) }
#[inline]
fn __nm_c2204d3ecf77bfbc6() -> Tstd_Option_bb81b09c { __NM_KS.with(|k| __nm_kget(&k.__nm_c2204d3ecf77bfbc6, || Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) })) }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c2f6602f79962d4fa() -> Tstd_Option_236bd226 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2f6602f79962d4fa, || Tstd_Option_236bd226 { v: Arc::new(__nm_Tstd_Option_236bd226::C0) })) }
#[inline]
fn __nm_c39be7b67c33bbd00() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c39be7b67c33bbd00, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) })) }
#[inline]
fn __nm_c3be3d1401b04b4c7() -> Tstd_Option_7c596d00 { __NM_KS.with(|k| __nm_kget(&k.__nm_c3be3d1401b04b4c7, || Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) })) }
#[inline]
fn __nm_c3c38e3731f53ecd3() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c3c38e3731f53ecd3, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) })) }
#[inline]
fn __nm_c40fe626116957586() -> Tstd_Option_0e9265c3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c40fe626116957586, || Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) })) }
#[inline]
fn __nm_c4406cf77e749bec8() -> Tstd_Ordering { __NM_KS.with(|k| __nm_kget(&k.__nm_c4406cf77e749bec8, || Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) })) }
#[inline]
fn __nm_c47e228dc861c67ea() -> Tstd_Option_be7687be { __NM_KS.with(|k| __nm_kget(&k.__nm_c47e228dc861c67ea, || Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) })) }
#[inline]
fn __nm_c4c7638dc76247297() -> Tstd_Option_05b8896e { __NM_KS.with(|k| __nm_kget(&k.__nm_c4c7638dc76247297, || Tstd_Option_05b8896e { v: Arc::new(__nm_Tstd_Option_05b8896e::C0) })) }
#[inline]
fn __nm_c4d585f84faff0289() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4d585f84faff0289, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) })) }
#[inline]
fn __nm_c4dc67e8346867aff() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4dc67e8346867aff, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) })) }
#[inline]
fn __nm_c55222d24c48abbd7() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.__nm_c55222d24c48abbd7, || Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) })) }
#[inline]
fn __nm_c5581865b997b95ce() -> Tstrata_kernel_query_plan_QueryPlan { __NM_KS.with(|k| __nm_kget(&k.__nm_c5581865b997b95ce, || Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) })) }
#[inline]
fn __nm_c565af3e4c61071da() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c565af3e4c61071da, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) })) }
#[inline]
fn __nm_c5ec0a693e96fd3c1() -> Tstd_Option_9f82d4c6 { __NM_KS.with(|k| __nm_kget(&k.__nm_c5ec0a693e96fd3c1, || Tstd_Option_9f82d4c6 { v: Arc::new(__nm_Tstd_Option_9f82d4c6::C0) })) }
#[inline]
fn __nm_c630012048abeb1e2() -> Tstd_Option_7793767e { __NM_KS.with(|k| __nm_kget(&k.__nm_c630012048abeb1e2, || Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) })) }
#[inline]
fn __nm_c63b58db0ea682dc4() -> Tstd_Ordering { __NM_KS.with(|k| __nm_kget(&k.__nm_c63b58db0ea682dc4, || Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) })) }
#[inline]
fn __nm_c6a0499dae2158113() -> Tstrata_kernel_query_plan_Resolved { __NM_KS.with(|k| __nm_kget(&k.__nm_c6a0499dae2158113, || Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C1) })) }
#[inline]
fn __nm_c748d5846b8237367() -> Tstd_Option_af2ab5ca { __NM_KS.with(|k| __nm_kget(&k.__nm_c748d5846b8237367, || Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) })) }
#[inline]
fn __nm_c7541c5d03b436176() -> Tstd_Option_d7d56b19 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7541c5d03b436176, || Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) })) }
#[inline]
fn __nm_c77900374458a0d90() -> Tstrata_types_Principal { __NM_KS.with(|k| __nm_kget(&k.__nm_c77900374458a0d90, || Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) })) }
#[inline]
fn __nm_c81b90d32d0bbff26() -> Tstd_Option_d8ae6517 { __NM_KS.with(|k| __nm_kget(&k.__nm_c81b90d32d0bbff26, || Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) })) }
#[inline]
fn __nm_c849d5159edbca3dc() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_c849d5159edbca3dc, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) })) }
#[inline]
fn __nm_c86fce3aa7dcab325() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_c86fce3aa7dcab325, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C1) })) }
#[inline]
fn __nm_c8980303cc5222626() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.__nm_c8980303cc5222626, || Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) })) }
#[inline]
fn __nm_c89ca33b24182fe79() -> Tstd_Option_4d2b4fbd { __NM_KS.with(|k| __nm_kget(&k.__nm_c89ca33b24182fe79, || Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) })) }
#[inline]
fn __nm_c8f2f6d5f4c4b3801() -> Tstrata_kernel_query_plan_Start { __NM_KS.with(|k| __nm_kget(&k.__nm_c8f2f6d5f4c4b3801, || Tstrata_kernel_query_plan_Start { v: Arc::new(__nm_Tstrata_kernel_query_plan_Start::C0) })) }
#[inline]
fn __nm_c8f332e4dc8f6f412() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_c8f332e4dc8f6f412, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) })) }
#[inline]
fn __nm_c948c4bcc47824dab() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c948c4bcc47824dab, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) })) }
#[inline]
fn __nm_c95badf89945451fb() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_c95badf89945451fb, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C3) })) }
#[inline]
fn __nm_c969d2bfe37756acf() -> Tstd_Option_ff2f1b3a { __NM_KS.with(|k| __nm_kget(&k.__nm_c969d2bfe37756acf, || Tstd_Option_ff2f1b3a { v: Arc::new(__nm_Tstd_Option_ff2f1b3a::C0) })) }
#[inline]
fn __nm_c983bbe54bab08cd4() -> Tstd_Option_c3522f9c { __NM_KS.with(|k| __nm_kget(&k.__nm_c983bbe54bab08cd4, || Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) })) }
#[inline]
fn __nm_c98c7ca382314218e() -> Tstd_Option_1153bb03 { __NM_KS.with(|k| __nm_kget(&k.__nm_c98c7ca382314218e, || Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) })) }
#[inline]
fn __nm_c9a93ecca2af2ec5d() -> Tstd_Option_d8d9c43b { __NM_KS.with(|k| __nm_kget(&k.__nm_c9a93ecca2af2ec5d, || Tstd_Option_d8d9c43b { v: Arc::new(__nm_Tstd_Option_d8d9c43b::C0) })) }
#[inline]
fn __nm_c9bd4ad998a21d944() -> Tstrata_kernel_query_plan_End { __NM_KS.with(|k| __nm_kget(&k.__nm_c9bd4ad998a21d944, || Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C0) })) }
#[inline]
fn __nm_c9d373b63f6c42c90() -> Tstd_Option_cd91190e { __NM_KS.with(|k| __nm_kget(&k.__nm_c9d373b63f6c42c90, || Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) })) }
#[inline]
fn __nm_c9f673f5a2a69a1cd() -> Tstd_Option_fe180200 { __NM_KS.with(|k| __nm_kget(&k.__nm_c9f673f5a2a69a1cd, || Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) })) }
#[inline]
fn __nm_ca05056f23871c564() -> Tstd_Option_51a4190c { __NM_KS.with(|k| __nm_kget(&k.__nm_ca05056f23871c564, || Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) })) }
#[inline]
fn __nm_ca27f583841fead17() -> Tstd_Option_c7491922 { __NM_KS.with(|k| __nm_kget(&k.__nm_ca27f583841fead17, || Tstd_Option_c7491922 { v: Arc::new(__nm_Tstd_Option_c7491922::C0) })) }
#[inline]
fn __nm_ca4031d6280991d54() -> Tstrata_types_Shape { __NM_KS.with(|k| __nm_kget(&k.__nm_ca4031d6280991d54, || Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) })) }
#[inline]
fn __nm_ca4590ecef211bce0() -> Tstrata_kernel_query_plan_Resolved { __NM_KS.with(|k| __nm_kget(&k.__nm_ca4590ecef211bce0, || Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C2) })) }
#[inline]
fn __nm_ca5c460900df92390() -> Tstd_Option_db8da725 { __NM_KS.with(|k| __nm_kget(&k.__nm_ca5c460900df92390, || Tstd_Option_db8da725 { v: Arc::new(__nm_Tstd_Option_db8da725::C0) })) }
#[inline]
fn __nm_ca84fc4e093690a3d() -> Tstd_Option_34ed3045 { __NM_KS.with(|k| __nm_kget(&k.__nm_ca84fc4e093690a3d, || Tstd_Option_34ed3045 { v: Arc::new(__nm_Tstd_Option_34ed3045::C0) })) }
#[inline]
fn __nm_cb1c747e34f3723ed() -> Tstd_Option_bef930c9 { __NM_KS.with(|k| __nm_kget(&k.__nm_cb1c747e34f3723ed, || Tstd_Option_bef930c9 { v: Arc::new(__nm_Tstd_Option_bef930c9::C0) })) }
#[inline]
fn __nm_cb2c5fbf66129cd23() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cb2c5fbf66129cd23, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) })) }
#[inline]
fn __nm_cbb0a8aa7379e001d() -> Tstd_Option_59b01493 { __NM_KS.with(|k| __nm_kget(&k.__nm_cbb0a8aa7379e001d, || Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) })) }
#[inline]
fn __nm_cbc40585e8246c5b5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cbc40585e8246c5b5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) })) }
#[inline]
fn __nm_cc120bd7a76ac76d9() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_cc120bd7a76ac76d9, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C2) })) }
#[inline]
fn __nm_ccf7bdee992812be3() -> Tstrata_kernel_query_plan_Operand { __NM_KS.with(|k| __nm_kget(&k.__nm_ccf7bdee992812be3, || Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C2) })) }
#[inline]
fn __nm_cd13f80275934f8c2() -> Tstrata_kernel_query_plan_Resolved { __NM_KS.with(|k| __nm_kget(&k.__nm_cd13f80275934f8c2, || Tstrata_kernel_query_plan_Resolved { v: Arc::new(__nm_Tstrata_kernel_query_plan_Resolved::C0) })) }
#[inline]
fn __nm_cd4f486d452b67794() -> Tstd_Option_bdfa7315 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd4f486d452b67794, || Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C0) })) }
#[inline]
fn __nm_cd61bfcc30a3c7c2a() -> Tstd_Ordering { __NM_KS.with(|k| __nm_kget(&k.__nm_cd61bfcc30a3c7c2a, || Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) })) }
#[inline]
fn __nm_cd73a0f4de3d891cc() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.__nm_cd73a0f4de3d891cc, || Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_cd97ee056c543aca5() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_cd97ee056c543aca5, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) })) }
#[inline]
fn __nm_ce452cf717c83a965() -> Tstrata_kernel_query_plan_PlanOrder { __NM_KS.with(|k| __nm_kget(&k.__nm_ce452cf717c83a965, || Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cf0c71234f1891674() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cf0c71234f1891674, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) })) }
#[inline]
fn __nm_cf1311f71696000e6() -> Tstd_Option_6699705b { __NM_KS.with(|k| __nm_kget(&k.__nm_cf1311f71696000e6, || Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) })) }
#[inline]
fn __nm_cf16e0cad431f522d() -> Tstrata_kernel_query_plan_End { __NM_KS.with(|k| __nm_kget(&k.__nm_cf16e0cad431f522d, || Tstrata_kernel_query_plan_End { v: Arc::new(__nm_Tstrata_kernel_query_plan_End::C1) })) }
#[inline]
fn __nm_cf22da2df691ccc87() -> Tstd_Option_e957be88 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf22da2df691ccc87, || Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) })) }
#[inline]
fn __nm_cfa2c4bd5bbabe6f5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfa2c4bd5bbabe6f5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) })) }
#[inline]
fn __nm_cfd7a0b61ec6c5d34() -> Tstd_Option_b0897ed0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cfd7a0b61ec6c5d34, || Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) })) }
#[inline]
fn __nm_cfff64f15c99268f9() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfff64f15c99268f9, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) })) }
#[inline]
fn __nm_t016f98a9635c7c33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t016f98a9635c7c33, || Arc::new(String::from("minutes")))) }
#[inline]
fn __nm_t020220ccbf0b0aaa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t020220ccbf0b0aaa, || Arc::new(String::from("AnyObject")))) }
#[inline]
fn __nm_t026ddbcdf94bb9e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t026ddbcdf94bb9e5, || Arc::new(String::from("Members")))) }
#[inline]
fn __nm_t030393d72718b642() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t030393d72718b642, || Arc::new(String::from("Ledger { ")))) }
#[inline]
fn __nm_t0564d40907a81a20() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0564d40907a81a20, || Arc::new(String::from("descendants: a record has more than ")))) }
#[inline]
fn __nm_t0975288d0e7b577e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0975288d0e7b577e, || Arc::new(String::from("ms_between")))) }
#[inline]
fn __nm_t0ab7e99f85fffc71() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0ab7e99f85fffc71, || Arc::new(String::from("unknown attribute ")))) }
#[inline]
fn __nm_t0b5c76170b30dd0a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0b5c76170b30dd0a, || Arc::new(String::from(" is deeper than ")))) }
#[inline]
fn __nm_t0bcdd6f9ef392993() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0bcdd6f9ef392993, || Arc::new(String::from("Ledger(")))) }
#[inline]
fn __nm_t0e0575826b48ca44() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e0575826b48ca44, || Arc::new(String::from("ancestor_of:")))) }
#[inline]
fn __nm_t0e826d759e6f6fb5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e826d759e6f6fb5, || Arc::new(String::from("Str(")))) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t144efb3e57b7f4b1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t144efb3e57b7f4b1, || Arc::new(String::from("descendants: the tree has more than ")))) }
#[inline]
fn __nm_t147bb94a94d87089() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t147bb94a94d87089, || Arc::new(String::from("text")))) }
#[inline]
fn __nm_t14d884f2d85b50b6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t14d884f2d85b50b6, || Arc::new(String::from("descendants: the references through ")))) }
#[inline]
fn __nm_t15cf6f3eb0b2d6d0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t15cf6f3eb0b2d6d0, || Arc::new(String::from("\\\\")))) }
#[inline]
fn __nm_t16e5e07391663283() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t16e5e07391663283, || Arc::new(String::from("\\r")))) }
#[inline]
fn __nm_t19a8ac2a85bdac0e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t19a8ac2a85bdac0e, || Arc::new(String::from("{\"Ref\":")))) }
#[inline]
fn __nm_t1a2bf721f2bbc389() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a2bf721f2bbc389, || Arc::new(String::from("LedgerAccountId(")))) }
#[inline]
fn __nm_t1a8ecd217493c0a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a8ecd217493c0a3, || Arc::new(String::from("query ")))) }
#[inline]
fn __nm_t1cbe2c3134e0ac8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1cbe2c3134e0ac8e, || Arc::new(String::from("[")))) }
#[inline]
fn __nm_t1e384b53d9f9f063() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e384b53d9f9f063, || Arc::new(String::from("days(")))) }
#[inline]
fn __nm_t1e4c5332e54ceae0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e4c5332e54ceae0, || Arc::new(String::from("IndexBound { ")))) }
#[inline]
fn __nm_t20cda1a2a283c406() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t20cda1a2a283c406, || Arc::new(String::from("starts_with(")))) }
#[inline]
fn __nm_t21ff3a8b81f5b0ab() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t21ff3a8b81f5b0ab, || Arc::new(String::from("descendants: the tree through ")))) }
#[inline]
fn __nm_t2279f79158ea7472() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2279f79158ea7472, || Arc::new(String::from("integer-overflow")))) }
#[inline]
fn __nm_t258a1e4b80338236() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t258a1e4b80338236, || Arc::new(String::from("new")))) }
#[inline]
fn __nm_t27b2cf6447c93c30() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t27b2cf6447c93c30, || Arc::new(String::from("no query ")))) }
#[inline]
fn __nm_t293eb564e11f0780() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t293eb564e11f0780, || Arc::new(String::from("a page size of ")))) }
#[inline]
fn __nm_t2b06a397736a6827() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b06a397736a6827, || Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level on another field, which a pair index (field, ")))) }
#[inline]
fn __nm_t2bdd614fcb6ccba3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2bdd614fcb6ccba3, || Arc::new(String::from("pattern")))) }
#[inline]
fn __nm_t330d018e85c070ac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t330d018e85c070ac, || Arc::new(String::from("Create")))) }
#[inline]
fn __nm_t33788065f57c5828() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t33788065f57c5828, || Arc::new(String::from("Schema")))) }
#[inline]
fn __nm_t342967f5872e9640() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t342967f5872e9640, || Arc::new(String::from("\"")))) }
#[inline]
fn __nm_t3443643f98558050() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3443643f98558050, || Arc::new(String::from("policy:")))) }
#[inline]
fn __nm_t34ec40d5596e4cca() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t34ec40d5596e4cca, || Arc::new(String::from("no policy grants ")))) }
#[inline]
fn __nm_t35f5a9d53ca7f267() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35f5a9d53ca7f267, || Arc::new(String::from("GreatestFirst")))) }
#[inline]
fn __nm_t36dcc78845bf56a2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36dcc78845bf56a2, || Arc::new(String::from("lower")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t37e236fe44b47346() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37e236fe44b47346, || Arc::new(String::from("{\"Str\":")))) }
#[inline]
fn __nm_t37ff06bfdfdc9b43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37ff06bfdfdc9b43, || Arc::new(String::from(" is ")))) }
#[inline]
fn __nm_t385bf7f3e66b4eba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t385bf7f3e66b4eba, || Arc::new(String::from("hours(")))) }
#[inline]
fn __nm_t39894d2441d20853() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t39894d2441d20853, || Arc::new(String::from("object-type-id")))) }
#[inline]
fn __nm_t3a17d52cd659c0ac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a17d52cd659c0ac, || Arc::new(String::from("if(")))) }
#[inline]
fn __nm_t3b140fd6ebd8fd73() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b140fd6ebd8fd73, || Arc::new(String::from("Int(")))) }
#[inline]
fn __nm_t3b8cd80840d11ba8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b8cd80840d11ba8, || Arc::new(String::from("-")))) }
#[inline]
fn __nm_t3bc41e5e703883eb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3bc41e5e703883eb, || Arc::new(String::from("policy:builtin_owner")))) }
#[inline]
fn __nm_t3c5aeb5c0a86ceb8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3c5aeb5c0a86ceb8, || Arc::new(String::from("FieldId(")))) }
#[inline]
fn __nm_t3dfa92cf0770a7a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3dfa92cf0770a7a6, || Arc::new(String::from("Bool(")))) }
#[inline]
fn __nm_t431f77e4d2b517de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t431f77e4d2b517de, || Arc::new(String::from("Null")))) }
#[inline]
fn __nm_t4321983836e4199f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4321983836e4199f, || Arc::new(String::from("Delete")))) }
#[inline]
fn __nm_t4456975ac489300d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4456975ac489300d, || Arc::new(String::from("Update")))) }
#[inline]
fn __nm_t4539b6b32416426e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4539b6b32416426e, || Arc::new(String::from(" is not a field of ")))) }
#[inline]
fn __nm_t468ea366965c92ea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t468ea366965c92ea, || Arc::new(String::from("RecordId(")))) }
#[inline]
fn __nm_t48ce91d1cc303714() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48ce91d1cc303714, || Arc::new(String::from(" on ")))) }
#[inline]
fn __nm_t49099cb04d19a031() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t49099cb04d19a031, || Arc::new(String::from("permission:role")))) }
#[inline]
fn __nm_t4a083b85c2f932cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4a083b85c2f932cb, || Arc::new(String::from("$")))) }
#[inline]
fn __nm_t4baf4c15162fbb2b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4baf4c15162fbb2b, || Arc::new(String::from("contains")))) }
#[inline]
fn __nm_t4cfe04af4dda8281() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4cfe04af4dda8281, || Arc::new(String::from("\\0")))) }
#[inline]
fn __nm_t4ead36615eb69424() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4ead36615eb69424, || Arc::new(String::from("if")))) }
#[inline]
fn __nm_t4ebf50e7eadbafe6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4ebf50e7eadbafe6, || Arc::new(String::from("Object(")))) }
#[inline]
fn __nm_t4f5409aadd269e7c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4f5409aadd269e7c, || Arc::new(String::from(" children through ")))) }
#[inline]
fn __nm_t5048edee0aab0de5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5048edee0aab0de5, || Arc::new(String::from("\\'")))) }
#[inline]
fn __nm_t525b8a727ecb8f16() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t525b8a727ecb8f16, || Arc::new(String::from("is_slug")))) }
#[inline]
fn __nm_t5260650a9abd9bde() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5260650a9abd9bde, || Arc::new(String::from("and")))) }
#[inline]
fn __nm_t5360e10c02f30dc2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5360e10c02f30dc2, || Arc::new(String::from("graphemes(")))) }
#[inline]
fn __nm_t5534a739d9d20f7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5534a739d9d20f7f, || Arc::new(String::from("LedgerUnit(")))) }
#[inline]
fn __nm_t55a796e6e2a74813() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t55a796e6e2a74813, || Arc::new(String::from("the snapshot does not cover ")))) }
#[inline]
fn __nm_t58ade8b554129308() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58ade8b554129308, || Arc::new(String::from("the cursor is not one this query issued")))) }
#[inline]
fn __nm_t58c8a9722fc546a8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58c8a9722fc546a8, || Arc::new(String::from(" must be a record reference, not ")))) }
#[inline]
fn __nm_t5903b5e6bc15b8ed() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5903b5e6bc15b8ed, || Arc::new(String::from(", ")))) }
#[inline]
fn __nm_t5abcc2f43b5de8f2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5abcc2f43b5de8f2, || Arc::new(String::from("{\"Time\":")))) }
#[inline]
fn __nm_t5bf55db4d309c43c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5bf55db4d309c43c, || Arc::new(String::from("a page size is at least 1")))) }
#[inline]
fn __nm_t5caba1b6f875b78d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5caba1b6f875b78d, || Arc::new(String::from("Entries { ")))) }
#[inline]
fn __nm_t5cb69644eea3cb65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5cb69644eea3cb65, || Arc::new(String::from("contains(")))) }
#[inline]
fn __nm_t5cb79b34cf139381() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5cb79b34cf139381, || Arc::new(String::from("following a reference")))) }
#[inline]
fn __nm_t5ecffb9a4a99476b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5ecffb9a4a99476b, || Arc::new(String::from("concat")))) }
#[inline]
fn __nm_t60265979e9b68a26() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t60265979e9b68a26, || Arc::new(String::from("is_slug(")))) }
#[inline]
fn __nm_t604a7d77e9238547() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t604a7d77e9238547, || Arc::new(String::from("true")))) }
#[inline]
fn __nm_t6288ef56f7273a52() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6288ef56f7273a52, || Arc::new(String::from("LedgerScope(")))) }
#[inline]
fn __nm_t6b16b525440c66c1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b16b525440c66c1, || Arc::new(String::from("PoolUsed { ")))) }
#[inline]
fn __nm_t6b3a51fd8ac7a6d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b3a51fd8ac7a6d4, || Arc::new(String::from("Manage")))) }
#[inline]
fn __nm_t6b942daf902a27a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6b942daf902a27a5, || Arc::new(String::from("ByFields { ")))) }
#[inline]
fn __nm_t6bb5503a21e16070() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6bb5503a21e16070, || Arc::new(String::from("$created_at")))) }
#[inline]
fn __nm_t6ddef9ab3676c4a7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ddef9ab3676c4a7, || Arc::new(String::from("Read")))) }
#[inline]
fn __nm_t6ff621dbdc720f9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ff621dbdc720f9a, || Arc::new(String::from("it orders by more than one key, and an index serves an order by one field or by the record id")))) }
#[inline]
fn __nm_t7067a6eec88c27b9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7067a6eec88c27b9, || Arc::new(String::from("or")))) }
#[inline]
fn __nm_t72837e700429d137() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72837e700429d137, || Arc::new(String::from("PrincipalId(")))) }
#[inline]
fn __nm_t72abdabd1ba9e6aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72abdabd1ba9e6aa, || Arc::new(String::from("Ranked { ")))) }
#[inline]
fn __nm_t73c39676df36e7a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73c39676df36e7a3, || Arc::new(String::from("LeastFirst")))) }
#[inline]
fn __nm_t74fc3d2cefeeff3c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t74fc3d2cefeeff3c, || Arc::new(String::from("timestamp")))) }
#[inline]
fn __nm_t76b9b9e6c9f963ec() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t76b9b9e6c9f963ec, || Arc::new(String::from("scope:")))) }
#[inline]
fn __nm_t76cd6a221d564827() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t76cd6a221d564827, || Arc::new(String::from("no such tenant")))) }
#[inline]
fn __nm_t77413b11a83af426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77413b11a83af426, || Arc::new(String::from("null")))) }
#[inline]
fn __nm_t77ad6e5353d9880e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t77ad6e5353d9880e, || Arc::new(String::from("lower(")))) }
#[inline]
fn __nm_t79790f7b5ae47301() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t79790f7b5ae47301, || Arc::new(String::from("concat(")))) }
#[inline]
fn __nm_t79aef6c576b4c77a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t79aef6c576b4c77a, || Arc::new(String::from("is_emoji")))) }
#[inline]
fn __nm_t7b7e6b232f3ae025() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7b7e6b232f3ae025, || Arc::new(String::from("not(")))) }
#[inline]
fn __nm_t7b97bd8aec032247() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7b97bd8aec032247, || Arc::new(String::from("ancestor_of")))) }
#[inline]
fn __nm_t7d088546e4384d00() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7d088546e4384d00, || Arc::new(String::from("it orders by the record id descending, and an index serves the id ascending")))) }
#[inline]
fn __nm_t7d2744876416b8ae() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7d2744876416b8ae, || Arc::new(String::from("is_null(")))) }
#[inline]
fn __nm_t7e15593219a5c010() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7e15593219a5c010, || Arc::new(String::from("in")))) }
#[inline]
fn __nm_t806cee69beaf2805() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t806cee69beaf2805, || Arc::new(String::from("it compares ")))) }
#[inline]
fn __nm_t81aab85281e0c45f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t81aab85281e0c45f, || Arc::new(String::from("public")))) }
#[inline]
fn __nm_t835ee9e2a8ddc9b9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t835ee9e2a8ddc9b9, || Arc::new(String::from("string-too-long")))) }
#[inline]
fn __nm_t83ffbce60b62dd64() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t83ffbce60b62dd64, || Arc::new(String::from("List(")))) }
#[inline]
fn __nm_t845cbaf71d78daef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t845cbaf71d78daef, || Arc::new(String::from(": ")))) }
#[inline]
fn __nm_t85b8a7c4413c1b38() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t85b8a7c4413c1b38, || Arc::new(String::from("ordering")))) }
#[inline]
fn __nm_t86c1a12869404014() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t86c1a12869404014, || Arc::new(String::from("{\"Int\":")))) }
#[inline]
fn __nm_t89d60fc329ef21b7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t89d60fc329ef21b7, || Arc::new(String::from("Expiring { ")))) }
#[inline]
fn __nm_t8a53c05961107e0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8a53c05961107e0d, || Arc::new(String::from("\\u{")))) }
#[inline]
fn __nm_t8c924dbcc041f269() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8c924dbcc041f269, || Arc::new(String::from(" is more than the maximum of ")))) }
#[inline]
fn __nm_t8d0ddf9c9fee418c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d0ddf9c9fee418c, || Arc::new(String::from(" where ")))) }
#[inline]
fn __nm_t8e18b6d102b7559f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8e18b6d102b7559f, || Arc::new(String::from("ms_between(")))) }
#[inline]
fn __nm_t914e0fcb24e8fba3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t914e0fcb24e8fba3, || Arc::new(String::from("Limit { ")))) }
#[inline]
fn __nm_t9230f6337ef9df60() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9230f6337ef9df60, || Arc::new(String::from("PairPage { ")))) }
#[inline]
fn __nm_t945abf4c7178574f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t945abf4c7178574f, || Arc::new(String::from("(")))) }
#[inline]
fn __nm_t96edf8b66b5ed670() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96edf8b66b5ed670, || Arc::new(String::from("ancestor_of: the references through ")))) }
#[inline]
fn __nm_t975caf8125214109() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t975caf8125214109, || Arc::new(String::from("Summary(")))) }
#[inline]
fn __nm_t9880ae915aa7ed53() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9880ae915aa7ed53, || Arc::new(String::from("no object type ")))) }
#[inline]
fn __nm_t995e708dbd48dbac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t995e708dbd48dbac, || Arc::new(String::from("text(")))) }
#[inline]
fn __nm_t9b6f773ca321876b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9b6f773ca321876b, || Arc::new(String::from("\"Null\"")))) }
#[inline]
fn __nm_t9d9e7e604f0b9448() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9d9e7e604f0b9448, || Arc::new(String::from("maxLength")))) }
#[inline]
fn __nm_t9da0d72fcbfcf519() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9da0d72fcbfcf519, || Arc::new(String::from("the pair index (")))) }
#[inline]
fn __nm_t9dc9fd89e92834aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9dc9fd89e92834aa, || Arc::new(String::from("int")))) }
#[inline]
fn __nm_t9f017a9d645012c2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9f017a9d645012c2, || Arc::new(String::from("it orders by ")))) }
#[inline]
fn __nm_t9fa5a261ab02946c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9fa5a261ab02946c, || Arc::new(String::from("now")))) }
#[inline]
fn __nm_ta1c644921e38110b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta1c644921e38110b, || Arc::new(String::from("has_role(")))) }
#[inline]
fn __nm_ta275af5eea1b9e1e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta275af5eea1b9e1e, || Arc::new(String::from("ancestor_of: the walk is longer than ")))) }
#[inline]
fn __nm_ta45055dd782b6bf5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta45055dd782b6bf5, || Arc::new(String::from(") serves it: ")))) }
#[inline]
fn __nm_ta59d23c59408040f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta59d23c59408040f, || Arc::new(String::from("string")))) }
#[inline]
fn __nm_ta79dc0c08fc9336b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta79dc0c08fc9336b, || Arc::new(String::from("record")))) }
#[inline]
fn __nm_ta7ce2e9ba5625416() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7ce2e9ba5625416, || Arc::new(String::from(" ")))) }
#[inline]
fn __nm_ta80dca30531fbe90() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta80dca30531fbe90, || Arc::new(String::from("IndexPage { ")))) }
#[inline]
fn __nm_ta95f8ff22f7d6031() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta95f8ff22f7d6031, || Arc::new(String::from("scan-bound:")))) }
#[inline]
fn __nm_tab52609e76b500d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab52609e76b500d8, || Arc::new(String::from("Ref(")))) }
#[inline]
fn __nm_tad4f21a841a08fa1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tad4f21a841a08fa1, || Arc::new(String::from(":scoped:")))) }
#[inline]
fn __nm_taf8b082d79710d8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taf8b082d79710d8e, || Arc::new(String::from("minutes(")))) }
#[inline]
fn __nm_tafe937620bd1256f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tafe937620bd1256f, || Arc::new(String::from("the root parameter ")))) }
#[inline]
fn __nm_tb4c96ed605367a7c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb4c96ed605367a7c, || Arc::new(String::from("the query is not served by a window of the object type")))) }
#[inline]
fn __nm_tb4fa2cc3b3605c12() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb4fa2cc3b3605c12, || Arc::new(String::from("false")))) }
#[inline]
fn __nm_tb6de26b1bbd9d889() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb6de26b1bbd9d889, || Arc::new(String::from("]")))) }
#[inline]
fn __nm_tb774f43c919cd362() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb774f43c919cd362, || Arc::new(String::from("UnitUsed { ")))) }
#[inline]
fn __nm_tb91ea74054fa0b9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb91ea74054fa0b9a, || Arc::new(String::from("ByField { ")))) }
#[inline]
fn __nm_tb9da67b8d20cad93() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9da67b8d20cad93, || Arc::new(String::from("*")))) }
#[inline]
fn __nm_tb9e0216f5f77d9cd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9e0216f5f77d9cd, || Arc::new(String::from("param.")))) }
#[inline]
fn __nm_tbb2fcd486f632f1f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbb2fcd486f632f1f, || Arc::new(String::from("PageOf { ")))) }
#[inline]
fn __nm_tbeebe9748c706a7f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbeebe9748c706a7f, || Arc::new(String::from("+")))) }
#[inline]
fn __nm_tc004e1c1c6dfe911() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc004e1c1c6dfe911, || Arc::new(String::from("Limits")))) }
#[inline]
fn __nm_tc010e61e87718a88() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc010e61e87718a88, || Arc::new(String::from("graphemes")))) }
#[inline]
fn __nm_tc03d9f88b4b8fd69() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc03d9f88b4b8fd69, || Arc::new(String::from("ancestor_of(")))) }
#[inline]
fn __nm_tc3dd9d8ca95ff476() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc3dd9d8ca95ff476, || Arc::new(String::from("IndexPosition { ")))) }
#[inline]
fn __nm_tc4522a444aceff5b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4522a444aceff5b, || Arc::new(String::from("reference")))) }
#[inline]
fn __nm_tc514fc8ce804aafe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc514fc8ce804aafe, || Arc::new(String::from("Principal { ")))) }
#[inline]
fn __nm_tc53076276e0c0460() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc53076276e0c0460, || Arc::new(String::from("principal")))) }
#[inline]
fn __nm_tc5cdababc933a5f6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc5cdababc933a5f6, || Arc::new(String::from("Time(")))) }
#[inline]
fn __nm_tc68c3812d6b485ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc68c3812d6b485ba, || Arc::new(String::from("Record { ")))) }
#[inline]
fn __nm_tc6a75dc591a18b2d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc6a75dc591a18b2d, || Arc::new(String::from("{\"List\":")))) }
#[inline]
fn __nm_tcd1baad4935da9c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcd1baad4935da9c5, || Arc::new(String::from("\\t")))) }
#[inline]
fn __nm_td0d85b739f0d7558() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td0d85b739f0d7558, || Arc::new(String::from("list")))) }
#[inline]
fn __nm_td11d891040c0dcfc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td11d891040c0dcfc, || Arc::new(String::from("policy:none")))) }
#[inline]
fn __nm_td124620b3dfc6828() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td124620b3dfc6828, || Arc::new(String::from("AllOf(")))) }
#[inline]
fn __nm_td581b20c7077afd4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td581b20c7077afd4, || Arc::new(String::from("{\"Bool\":")))) }
#[inline]
fn __nm_td908d1a805aa0d75() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td908d1a805aa0d75, || Arc::new(String::from("is_emoji(")))) }
#[inline]
fn __nm_tda199bfacab9eaf2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tda199bfacab9eaf2, || Arc::new(String::from(" is not an integer or time field, and the pair index orders only integers and times (text longer than ")))) }
#[inline]
fn __nm_tdaa18e78549b2fe7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaa18e78549b2fe7, || Arc::new(String::from("len")))) }
#[inline]
fn __nm_tdaf9fa8b04c447a4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaf9fa8b04c447a4, || Arc::new(String::from("snapshot is of another tenant")))) }
#[inline]
fn __nm_tdb37e21d694f3b64() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdb37e21d694f3b64, || Arc::new(String::from("Pool { ")))) }
#[inline]
fn __nm_tdbd301b66a566134() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdbd301b66a566134, || Arc::new(String::from("\\")))) }
#[inline]
fn __nm_tdc08fd4b33c93f1e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc08fd4b33c93f1e, || Arc::new(String::from("old")))) }
#[inline]
fn __nm_tde17a19a338f845f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tde17a19a338f845f, || Arc::new(String::from("no pair index (field, ")))) }
#[inline]
fn __nm_tdedb540cc20281e7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdedb540cc20281e7, || Arc::new(String::from("field-id")))) }
#[inline]
fn __nm_te075a63141d4228c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te075a63141d4228c, || Arc::new(String::from("cannot compare a ")))) }
#[inline]
fn __nm_te14a0e7367e5f154() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te14a0e7367e5f154, || Arc::new(String::from("EntryByKey { ")))) }
#[inline]
fn __nm_te3ca256e584378cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te3ca256e584378cb, || Arc::new(String::from("not")))) }
#[inline]
fn __nm_te46c69f6326f4773() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te46c69f6326f4773, || Arc::new(String::from("LedgerPoolName(")))) }
#[inline]
fn __nm_te624daf3a98cbb7d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te624daf3a98cbb7d, || Arc::new(String::from(") cannot serve it: ")))) }
#[inline]
fn __nm_te81c311aa928f18e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te81c311aa928f18e, || Arc::new(String::from("automation:")))) }
#[inline]
fn __nm_te8800e4c78fe295d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te8800e4c78fe295d, || Arc::new(String::from(" and ")))) }
#[inline]
fn __nm_te88e93ef3437097d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te88e93ef3437097d, || Arc::new(String::from("ancestor_of takes a string literal here")))) }
#[inline]
fn __nm_te8c3a8eaa31e378d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te8c3a8eaa31e378d, || Arc::new(String::from("ObjectTypeId(")))) }
#[inline]
fn __nm_te951750f2c5ba3b7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te951750f2c5ba3b7, || Arc::new(String::from("it has no filter and orders by ")))) }
#[inline]
fn __nm_te95850d222b07583() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te95850d222b07583, || Arc::new(String::from("ancestor_of: ")))) }
#[inline]
fn __nm_te9e0780b014284be() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te9e0780b014284be, || Arc::new(String::from("coverage")))) }
#[inline]
fn __nm_teb79b8839102eddf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teb79b8839102eddf, || Arc::new(String::from("days")))) }
#[inline]
fn __nm_tecb33fca1e10cfc7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecb33fca1e10cfc7, || Arc::new(String::from("a value of type ")))) }
#[inline]
fn __nm_tf10f56694a0b739d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf10f56694a0b739d, || Arc::new(String::from("permission:scoped:")))) }
#[inline]
fn __nm_tf1328dece72f67ae() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf1328dece72f67ae, || Arc::new(String::from("len(")))) }
#[inline]
fn __nm_tf4e1a7f171f8b89a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf4e1a7f171f8b89a, || Arc::new(String::from("Account { ")))) }
#[inline]
fn __nm_tf70a09c2b56fff15() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf70a09c2b56fff15, || Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level, which is what an index serves in record id order")))) }
#[inline]
fn __nm_tf7b28048d9c03414() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf7b28048d9c03414, || Arc::new(String::from("\\n")))) }
#[inline]
fn __nm_tf8052105d22ab7c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf8052105d22ab7c5, || Arc::new(String::from("starts_with")))) }
#[inline]
fn __nm_tfcf780d655761898() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfcf780d655761898, || Arc::new(String::from("hours")))) }

