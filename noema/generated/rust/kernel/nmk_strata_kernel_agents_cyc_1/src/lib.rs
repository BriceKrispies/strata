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
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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
pub enum __nm_Tstd_Option_98a2e51a {
C0,
C1(Tstrata_kernel_erasure_Declared),
}
#[derive(Clone)]
pub struct Tstd_Option_98a2e51a { pub v: Arc<__nm_Tstd_Option_98a2e51a> }

impl Tstd_Option_98a2e51a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) } }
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
pub struct Tstd_Tuple2_5af82ece {
pub f_0: Tstrata_types_Result_af8d8444,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstd_Tuple2_5af82ece {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5af82ece { f_0: Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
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
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_summary_Declared,
}

impl Tstd_Tuple2_adeac801 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_adeac801 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } } }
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
pub enum __nm_Tstrata_kernel_approvals_Refusal {
C0,
C1,
C2(Tstd_Set_a4e5261e),
C3,
C4,
}
#[derive(Clone)]
pub struct Tstrata_kernel_approvals_Refusal { pub v: Arc<__nm_Tstrata_kernel_approvals_Refusal> }

impl Tstrata_kernel_approvals_Refusal {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_computed_Dependent {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_FieldId,
pub f_2: Tstd_Set_284063f7,
}

impl Tstrata_kernel_computed_Dependent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_computed_Dependent { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstrata_kernel_erasure_Declared {
pub f_0: Tstrata_types_ObjectTypeDef,
pub f_1: Tstd_Set_9f8c6afd,
pub f_2: Tstd_Set_9f8c6afd,
pub f_3: u8,
}

impl Tstrata_kernel_erasure_Declared {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Declared { f_0: Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } }, f_1: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_3: 0u8 } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_summary_Declared { f_0: Tstrata_types_QueryDef { f_0: Tstrata_types_QueryId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) }, f_3: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_4: Arc::new(Vec::new()), f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) }, f_7: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_8: Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) } }, f_1: Tstrata_types_AggregateDef { f_0: Tstrata_types_AggregateId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) }, f_2: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_3: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_4: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_5: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_6: 0u8, f_7: 0u32, f_8: Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) }, f_9: Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) } }, f_2: Tstrata_types_SummaryDecl { f_0: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) } } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_22bac7af {
C0(Tstrata_types_PrincipalId),
C1(Tstrata_kernel_approvals_Refusal),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_22bac7af { pub v: Arc<__nm_Tstrata_types_Result_22bac7af> }

impl Tstrata_types_Result_22bac7af {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C0(Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) })) } }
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

pub fn k_std_array_bsearch_1d853553_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<String>) -> Big {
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

pub fn k_std_array_bsearch_go_b831b94c_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>, mut a2: Arc<Vec<Tstd_Tuple2_adeac801>>, mut a3: Arc<String>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<String>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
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

pub fn k_std_fst_16c2b486(mut a0: Tstd_Tuple2_a62a73c8) -> Arc<Vec<Tstd_Tuple2_07de8b64>> {
return a0.f_0;
}

fn k_std_map_empty_5253eb1d__nm_init() -> Tstd_Map_e838bb02 {
return k_std_map_empty_5253eb1d_kedb6eb4e();
}

pub fn k_std_map_empty_5253eb1d() -> Tstd_Map_e838bb02 { __nm_konst(3079773689915884543u64, "k_std_map_empty_5253eb1d", k_std_map_empty_5253eb1d__nm_init) }

fn k_std_map_empty_5253eb1d_kedb6eb4e__nm_init() -> Tstd_Map_e838bb02 {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_adeac801>::new());
return Tstd_Map_e838bb02 { f_0: t_0 };
}

pub fn k_std_map_empty_5253eb1d_kedb6eb4e() -> Tstd_Map_e838bb02 { __nm_konst(11563431798875986350u64, "k_std_map_empty_5253eb1d_kedb6eb4e", k_std_map_empty_5253eb1d_kedb6eb4e__nm_init) }

fn k_std_map_empty_c8f857b8__nm_init() -> Tstd_Map_8da33cbf {
return k_std_map_empty_c8f857b8_k0dae8044();
}

pub fn k_std_map_empty_c8f857b8() -> Tstd_Map_8da33cbf { __nm_konst(6523507605113545488u64, "k_std_map_empty_c8f857b8", k_std_map_empty_c8f857b8__nm_init) }

fn k_std_map_empty_c8f857b8_k0dae8044__nm_init() -> Tstd_Map_8da33cbf {
let mut t_0: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a62a73c8>::new());
return Tstd_Map_8da33cbf { f_0: t_0 };
}

pub fn k_std_map_empty_c8f857b8_k0dae8044() -> Tstd_Map_8da33cbf { __nm_konst(3024749281595205887u64, "k_std_map_empty_c8f857b8_k0dae8044", k_std_map_empty_c8f857b8_k0dae8044__nm_init) }

pub fn k_std_map_entries_0733fae9(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Tstd_Tuple2_adeac801>> {
return a0.f_0;
}

pub fn k_std_map_entries_d69e4caf(mut a0: Tstd_Map_8da33cbf) -> Arc<Vec<Tstd_Tuple2_a62a73c8>> {
return a0.f_0;
}

pub fn k_std_map_get_3eba894e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_8da33cbf, mut a2: Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Option_6a090b69 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut r_6: Tstd_Option_6a090b69 = Tstd_Option_6a090b69::__nm_zero();
x_0 = k_std_map_search_7aa4ee6e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_d69e4caf(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_3eba894e_u_k4289b9ec();
}
return r_6;
}

fn k_std_map_get_3eba894e_u_k4289b9ec__nm_init() -> Tstd_Option_6a090b69 {
return Tstd_Option_6a090b69 { v: Arc::new(__nm_Tstd_Option_6a090b69::C0) };
}

pub fn k_std_map_get_3eba894e_u_k4289b9ec() -> Tstd_Option_6a090b69 { __nm_konst(14298746449173214948u64, "k_std_map_get_3eba894e_u_k4289b9ec", k_std_map_get_3eba894e_u_k4289b9ec__nm_init) }

pub fn k_std_map_get_fde456ee_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> Tstd_Option_0802e22f {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut r_6: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
x_0 = k_std_map_search_a86fbae0_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_insert_72ef31d5_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>, mut a3: Tstrata_kernel_summary_Declared) -> Tstd_Map_e838bb02 {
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_search_a86fbae0_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Map_e838bb02, mut a2: Arc<String>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_adeac801| -> Arc<String> { k_std_fst_0cc6cba2(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>) };
t_1 = k_std_map_entries_0733fae9(a1);
return k_std_array_bsearch_1d853553_u(a0, t_0, t_1, a2);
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

pub fn k_strata_kernel_agents_visible_operations_713587f8_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstd_Tuple2_075b27df>> {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_5: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_6: Arc<Vec<Tstd_Tuple2_91c38160>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple2_91c38160 = Tstd_Tuple2_91c38160::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut v_14: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_15: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut x_16: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_17: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstd_Tuple2_075b27df = Tstd_Tuple2_075b27df::__nm_zero();
let mut r_24: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), a1.clone());
t_2 = k_std_set_size_09cafd70(t_1);
t_3 = __nm_blt(t_0, t_2);
if (t_3) != 0 {
r_26 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
} else {
t_4 = a0.f_5.f_12.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_25 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_5 = __f0;
t_6 = k_std_map_entries_b25383ff(v_5);
t_7 = k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.agents.visible_operations");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
t_13 = t_9.f_1.f_7.clone();
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_15 = k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_14 = __f0;
r_15 = v_14;
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa();
t_18 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_16.clone(), t_17);
t_19 = ((t_18) ^ (1u8));
t_20 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_21 = k_strata_kernel_agents_may_invoke_d72525f1_u(a0.clone(), t_20, t_9.f_1);
t_22 = ((t_19) & (t_21));
if (t_22) != 0 {
t_23 = Tstd_Tuple2_075b27df { f_0: t_9.f_0, f_1: x_16 };
r_24 = { let mut __t = t_8; let __v = t_23; __nm_push("strata.kernel.agents.visible_operations", &mut __t, __v); __t };
} else {
r_24 = t_8;
}
t_8 = r_24;
t_10 = (t_10).wrapping_add(1u64);
}
r_25 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
return r_26;
}

fn k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa() -> Tstrata_types_AgentPolicy { __nm_konst(1845183718914752783u64, "k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa", k_strata_kernel_agents_visible_operations_713587f8_u_kbb7eaeaa__nm_init) }

fn k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab__nm_init() -> Arc<Vec<Tstd_Tuple2_075b27df>> {
return Arc::new(Vec::<Tstd_Tuple2_075b27df>::new());
}

pub fn k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab() -> Arc<Vec<Tstd_Tuple2_075b27df>> { __nm_konst(2368371342341633847u64, "k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab", k_strata_kernel_agents_visible_operations_713587f8_u_kc9b2b8ab__nm_init) }

pub fn k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(mut a0: u8) -> Arc<String> {
return k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5_k528cedc6();
}

fn k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5_k528cedc6__nm_init() -> Arc<String> {
return Arc::new(String::from("group-bound-exceeded"));
}

pub fn k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5_k528cedc6() -> Arc<String> { __nm_konst(8991882655621705895u64, "k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5_k528cedc6", k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5_k528cedc6__nm_init) }

pub fn k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(mut a0: u8) -> Arc<String> {
return k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad_k6313e76c();
}

fn k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad_k6313e76c__nm_init() -> Arc<String> {
return Arc::new(String::from("scan-bound-exceeded"));
}

pub fn k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad_k6313e76c() -> Arc<String> { __nm_konst(9948383887578335642u64, "k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad_k6313e76c", k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad_k6313e76c__nm_init) }

pub fn k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(mut a0: u8) -> Arc<String> {
return k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd_kd8228b85();
}

fn k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd_kd8228b85__nm_init() -> Arc<String> {
return Arc::new(String::from("sum-overflow"));
}

pub fn k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd_kd8228b85() -> Arc<String> { __nm_konst(13287016878288921577u64, "k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd_kd8228b85", k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd_kd8228b85__nm_init) }

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_AggregateDef>> {
let mut v_0: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_1: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_1 = k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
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

fn k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970__nm_init() -> Arc<Vec<Tstrata_types_AggregateDef>> {
return Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}

pub fn k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970() -> Arc<Vec<Tstrata_types_AggregateDef>> { __nm_konst(3571828615319584405u64, "k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970", k_strata_kernel_aggregates_aggregates_of_f9b6f456_k1a2dd970__nm_init) }

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b(mut a0: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_FieldId>> {
let mut v_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_1 = k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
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

fn k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(7868281291419740302u64, "k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a", k_strata_kernel_aggregates_declared_of_bb9a615b_k81d7ab1a__nm_init) }

pub fn k_strata_kernel_aggregates_dependencies_15d4c558_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstd_Option_0035ef32 {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_5: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_6: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_13: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_14: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_15: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_16: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_17: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
let mut r_18: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8.clone(), a1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_18 = k_strata_kernel_aggregates_dependencies_15d4c558_u_k18a2f925();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_2.clone());
t_4 = k_strata_kernel_aggregates_dependencies_15d4c558_u_kf442e252();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.aggregates.dependencies");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_10 = k_strata_types_AggregateId_eq_ff20ac64_u(t_6.f_0.clone(), a2.clone());
if (t_10) != 0 {
r_11 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_6)) };
} else {
r_11 = k_strata_kernel_aggregates_dependencies_15d4c558_u_kf442e252();
}
r_13 = r_11;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_12 = __f0.clone();
r_13 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_13;
t_7 = (t_7).wrapping_add(1u64);
}
x_14 = t_5;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
r_17 = k_strata_kernel_aggregates_dependencies_15d4c558_u_k18a2f925();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_aggregates_depends_on_e19dde97_u(a0, v_2, v_15);
r_17 = Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C1(t_16)) };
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

fn k_strata_kernel_aggregates_dependencies_15d4c558_u_k18a2f925__nm_init() -> Tstd_Option_0035ef32 {
return Tstd_Option_0035ef32 { v: Arc::new(__nm_Tstd_Option_0035ef32::C0) };
}

pub fn k_strata_kernel_aggregates_dependencies_15d4c558_u_k18a2f925() -> Tstd_Option_0035ef32 { __nm_konst(5646960732780254722u64, "k_strata_kernel_aggregates_dependencies_15d4c558_u_k18a2f925", k_strata_kernel_aggregates_dependencies_15d4c558_u_k18a2f925__nm_init) }

fn k_strata_kernel_aggregates_dependencies_15d4c558_u_kf442e252__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_dependencies_15d4c558_u_kf442e252() -> Tstd_Option_414b82b7 { __nm_konst(16214838975673919208u64, "k_strata_kernel_aggregates_dependencies_15d4c558_u_kf442e252", k_strata_kernel_aggregates_dependencies_15d4c558_u_kf442e252__nm_init) }

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Set_ea0251ef {
let mut x_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_2: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_6: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_124: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>);
let mut t_125: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_128: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_132: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_136: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut v_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_140: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_141: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_142: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_143: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_149: u8 = 0u8;
let mut t_150: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_151: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_152: u8 = 0u8;
let mut t_153: u8 = 0u8;
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_155: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_156: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_157: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_158: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_159: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_160: u64 = 0u64;
let mut t_161: u64 = 0u64;
let mut t_163: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_164: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_165: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_166: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_167: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_168: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_169: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_170: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
x_0 = a1.f_1.clone();
x_1 = a0.f_1;
x_2 = k_std_set_singleton_d1d78338(x_0.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_72d7be2b_u(t_3, x_1, x_0.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_170 = x_2;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0;
x_6 = v_5.f_2;
x_124 = { let __c0 = x_6.clone(); (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>) };
t_125 = k_strata_kernel_aggregates_declared_of_bb9a615b(a1.clone());
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_128 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_126 = __f0;
t_127 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e();
r_128 = { let mut __t = t_127; let __v = v_126; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_129 = k_std_array_concat_02eb6597_u(t_125, r_128);
{ let __nm_s = a2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_132 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_130 = __f0;
t_131 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e();
r_132 = { let mut __t = t_131; let __v = v_130; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_133 = k_std_array_concat_02eb6597_u(t_129, r_132);
{ let __nm_s = a2.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_136 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_134 = __f0;
t_135 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e();
r_136 = { let mut __t = t_135; let __v = v_134; __nm_push("strata.kernel.aggregates.depends_on", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_137 = k_std_array_concat_02eb6597_u(t_133, r_136);
t_138 = k_std_map_values_8f64977d(a0.f_6);
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_141 = x_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_139 = __f0;
t_140 = (&*(x_124.clone()))(v_139);
r_141 = (&*(t_140))(x_2);
}
_ => {
__nm_trap();
}
}
}
t_142 = r_141;
t_144 = 0u64;
t_145 = (t_138.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = t_138[__nm_ix(t_144)].clone();
{ let __nm_s = t_143.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_147 = __f0;
r_149 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_147, x_0.clone());
}
__nm_Tstrata_types_Resource::C1 => {
r_149 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_149 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_149 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_148 = __f0;
r_149 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_150 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_151 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kcc1d145e();
t_152 = k_std_set_has_996aac9e_u(t_150, t_143.f_3, t_151);
t_153 = ((r_149) & (t_152));
if (t_153) != 0 {
{ let __nm_s = t_143.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_156 = t_142;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_154 = __f0;
t_155 = (&*(x_124.clone()))(v_154);
r_156 = (&*(t_155))(t_142);
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
} else {
r_157 = t_142;
}
t_142 = r_157;
t_144 = (t_144).wrapping_add(1u64);
}
t_158 = t_142;
t_160 = 0u64;
t_161 = (t_137.len() as u64);
'l_L_162: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_160) >= (t_161)) as u8)) != 0 {
break 'l_L_162;
} else {
}
t_159 = t_137[__nm_ix(t_160)].clone();
t_163 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_164 = k_std_map_get_57f6cd71_u(t_163, x_6.clone(), t_159);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_169 = t_158;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_165 = __f0;
{ let __nm_s = v_165.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_168 = t_158;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_166 = __f0;
t_167 = (&*(x_124.clone()))(v_166);
r_168 = (&*(t_167))(t_158);
}
_ => {
__nm_trap();
}
}
}
r_169 = r_168;
}
_ => {
__nm_trap();
}
}
}
t_158 = r_169;
t_160 = (t_160).wrapping_add(1u64);
}
r_170 = t_158;
}
_ => {
__nm_trap();
}
}
}
return r_170;
}

fn k_strata_kernel_aggregates_depends_on_e19dde97_u_kcc1d145e__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_kcc1d145e() -> Tstrata_types_Action { __nm_konst(3736597814948197144u64, "k_strata_kernel_aggregates_depends_on_e19dde97_u_kcc1d145e", k_strata_kernel_aggregates_depends_on_e19dde97_u_kcc1d145e__nm_init) }

fn k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(7280076219203780698u64, "k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e", k_strata_kernel_aggregates_depends_on_e19dde97_u_kd90d662e__nm_init) }

fn k_strata_kernel_aggregates_depends_on_e19dde97_u_ke36dca1f__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_ke36dca1f() -> Tstd_Option_0e9265c3 { __nm_konst(5208533190327626186u64, "k_strata_kernel_aggregates_depends_on_e19dde97_u_ke36dca1f", k_strata_kernel_aggregates_depends_on_e19dde97_u_ke36dca1f__nm_init) }

fn k_strata_kernel_aggregates_depends_on_e19dde97_u_kf8c0928b__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_kf8c0928b() -> Tstd_Option_e67dac91 { __nm_konst(2563156601159222986u64, "k_strata_kernel_aggregates_depends_on_e19dde97_u_kf8c0928b", k_strata_kernel_aggregates_depends_on_e19dde97_u_kf8c0928b__nm_init) }

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(mut cp_123: Tstd_Map_32c06dab, mut a0: Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> {
let mut slf: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>);
slf = { let __c0 = cp_123.clone(); (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>) };
return { let __c0 = a0; let __c1 = cp_123; let __c2 = slf; (Arc::new(move |_a0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { k_strata_kernel_aggregates_depends_on_e19dde97_u_l_8(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>) };
}

pub fn k_strata_kernel_aggregates_depends_on_e19dde97_u_l_8(mut cp_9: Tstrata_types_Expr, mut cp_22: Tstd_Map_32c06dab, mut cp_33: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>>, mut a0: Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef {
let mut v_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_11: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_19: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_23: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_24: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_25: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_26: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_28: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_29: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_35: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_36: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_42: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_43: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_49: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_53: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_54: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_58: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_59: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_69: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_70: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_73: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_74: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_75: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_86: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_87: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_88: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_89: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_90: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_91: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_92: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_97: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_98: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_99: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_100: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_101: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_105: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_106: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_110: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_111: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_112: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_114: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_118: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut t_119: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_121: Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef> = (Arc::new(|_p0: Tstd_Set_ea0251ef| -> Tstd_Set_ea0251ef { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_ea0251ef) -> Tstd_Set_ea0251ef>);
let mut r_122: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
{ let __nm_s = cp_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_10 = __f0;
r_122 = a0;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_122 = a0;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_13 = __f0;
v_14 = __f1;
v_15 = __f2;
t_16 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_14);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_17 = __f0;
r_19 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_17)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_18 = __f0;
r_19 = k_strata_kernel_aggregates_depends_on_e19dde97_u_kf8c0928b();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_23 = k_strata_kernel_aggregates_depends_on_e19dde97_u_ke36dca1f();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_23 = k_std_map_get_57f6cd71_u(t_21, cp_22, v_20);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_29 = a0;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_types_FieldType_ref_target_01044950(v_24.f_2);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_28 = a0;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_28 = k_std_set_insert_05310601_u(t_27, a0, v_26.f_0);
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
r_122 = r_29;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_30 = __f0;
r_122 = a0;
}
__nm_Tstrata_types_Expr::C4 => {
r_122 = a0;
}
__nm_Tstrata_types_Expr::C5 => {
r_122 = a0;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_31 = __f0;
r_122 = a0;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_32 = __f0;
t_34 = (&*(cp_33))(v_32);
r_122 = (&*(t_34))(a0);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_35 = __f0;
t_36 = a0;
t_38 = 0u64;
t_39 = (v_35.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = v_35[__nm_ix(t_38)].clone();
t_41 = (&*(cp_33.clone()))(t_37);
t_36 = (&*(t_41))(t_36);
t_38 = (t_38).wrapping_add(1u64);
}
r_122 = t_36;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_42 = __f0;
t_43 = a0;
t_45 = 0u64;
t_46 = (v_42.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.aggregates.depends_on");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = v_42[__nm_ix(t_45)].clone();
t_48 = (&*(cp_33.clone()))(t_44);
t_43 = (&*(t_48))(t_43);
t_45 = (t_45).wrapping_add(1u64);
}
r_122 = t_43;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
t_52 = (&*(cp_33.clone()))(v_50);
t_53 = (&*(cp_33))(v_51);
t_54 = (&*(t_53))(a0);
r_122 = (&*(t_52))(t_54);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = (&*(cp_33.clone()))(v_55);
t_58 = (&*(cp_33))(v_56);
t_59 = (&*(t_58))(a0);
r_122 = (&*(t_57))(t_59);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_60 = __f0;
t_61 = (&*(cp_33))(v_60);
r_122 = (&*(t_61))(a0);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_62 = __f0;
t_63 = (&*(cp_33))(v_62);
r_122 = (&*(t_63))(a0);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_64 = __f0;
t_65 = (&*(cp_33))(v_64);
r_122 = (&*(t_65))(a0);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
t_68 = (&*(cp_33.clone()))(v_66);
t_69 = (&*(cp_33))(v_67);
t_70 = (&*(t_69))(a0);
r_122 = (&*(t_68))(t_70);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_71 = __f0;
v_72 = __f1;
t_73 = (&*(cp_33.clone()))(v_71);
t_74 = (&*(cp_33))(v_72);
t_75 = (&*(t_74))(a0);
r_122 = (&*(t_73))(t_75);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_76 = __f0;
t_77 = (&*(cp_33))(v_76);
r_122 = (&*(t_77))(a0);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_78 = __f0;
t_79 = (&*(cp_33))(v_78);
r_122 = (&*(t_79))(a0);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_80 = __f0;
t_81 = (&*(cp_33))(v_80);
r_122 = (&*(t_81))(a0);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
t_86 = (&*(cp_33.clone()))(v_82);
t_87 = (&*(cp_33.clone()))(v_83);
t_88 = (&*(cp_33.clone()))(v_84);
t_89 = (&*(cp_33))(v_85);
t_90 = (&*(t_89))(a0);
t_91 = (&*(t_88))(t_90);
t_92 = (&*(t_87))(t_91);
r_122 = (&*(t_86))(t_92);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
t_96 = (&*(cp_33.clone()))(v_93);
t_97 = (&*(cp_33.clone()))(v_94);
t_98 = (&*(cp_33))(v_95);
t_99 = (&*(t_98))(a0);
t_100 = (&*(t_97))(t_99);
r_122 = (&*(t_96))(t_100);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_101 = __f0;
v_102 = __f1;
v_103 = __f2;
t_104 = (&*(cp_33.clone()))(v_102);
t_105 = (&*(cp_33))(v_103);
t_106 = (&*(t_105))(a0);
r_122 = (&*(t_104))(t_106);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_107 = __f0;
v_108 = __f1;
t_109 = (&*(cp_33.clone()))(v_107);
t_110 = (&*(cp_33))(v_108);
t_111 = (&*(t_110))(a0);
r_122 = (&*(t_109))(t_111);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_112 = __f0;
v_113 = __f1;
t_114 = (&*(cp_33))(v_113);
r_122 = (&*(t_114))(a0);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_115 = __f0;
v_116 = __f1;
t_117 = (&*(cp_33.clone()))(v_115);
t_118 = (&*(cp_33))(v_116);
t_119 = (&*(t_118))(a0);
r_122 = (&*(t_117))(t_119);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_120 = __f0;
t_121 = (&*(cp_33))(v_120);
r_122 = (&*(t_121))(a0);
}
_ => {
__nm_trap();
}
}
}
return r_122;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u(mut a0: Tstrata_types_AggregateDef, mut a1: Arc<Vec<Tstrata_kernel_aggregates_Row>>) -> Tstrata_types_Result_9f885fb7 {
let mut t_0: Big = Big::default();
let mut t_1: i64 = 0i64;
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: i64 = 0i64;
let mut t_15: Big = Big::default();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: i64 = 0i64;
let mut v_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_20: Big = Big::default();
let mut r_21: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: i64 = 0i64;
let mut t_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_30: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut v_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_49: u8 = 0u8;
let mut v_50: i64 = 0i64;
let mut t_51: Big = Big::default();
let mut v_52: Arc<String> = Arc::new(String::new());
let mut v_53: i64 = 0i64;
let mut v_54: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_56: Big = Big::default();
let mut r_57: Big = Big::default();
let mut x_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut v_65: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_66: u8 = 0u8;
let mut v_67: i64 = 0i64;
let mut t_68: Big = Big::default();
let mut v_69: Arc<String> = Arc::new(String::new());
let mut v_70: i64 = 0i64;
let mut v_71: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_72: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_73: Big = Big::default();
let mut r_74: Big = Big::default();
let mut x_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut x_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: u8 = 0u8;
let mut t_84: i64 = 0i64;
let mut t_85: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_86: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_88: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_89: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut r_94: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut t_95: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_96: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_97: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut v_101: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_102: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_103: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_104: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_105: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_106: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_107: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_109: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_110: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_111: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_112: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_113: u64 = 0u64;
let mut t_114: u64 = 0u64;
let mut v_116: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_117: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_118: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_119: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_120: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_121: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_122: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_124: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_125: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_127: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut v_131: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_132: Tstd_Tuple2_ff752859 = Tstd_Tuple2_ff752859::__nm_zero();
let mut r_133: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut x_134: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_145: Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_ff752859| -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>>);
let mut x_146: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut v_147: u32 = 0u32;
let mut r_148: Big = Big::default();
let mut x_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: Big = Big::default();
let mut t_152: Big = Big::default();
let mut t_153: Big = Big::default();
let mut x_154: Arc<Vec<Tstd_Tuple2_ff752859>> = Arc::new(Vec::new());
let mut t_155: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_168: Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap> = (Arc::new(|_p0: Tstd_Tuple2_ff752859| -> Tstrata_types_ValueMap { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap>);
let mut t_169: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_170: u64 = 0u64;
let mut t_171: u64 = 0u64;
let mut t_173: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut r_174: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
t_0 = __nm_bofu(((({a1}.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as i64);
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_1)) };
t_3 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_2)) };
t_4 = k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76();
t_5 = Tstd_Tuple2_dc06b7c6 { f_0: t_3, f_1: t_4 };
r_174 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_5)) };
}
__nm_Tstrata_types_AggregateKind::C1 => {
t_6 = Big::S(0i64);
t_7 = t_6;
t_9 = 0u64;
t_10 = (a1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a1[__nm_ix(t_9)].clone();
{ let __nm_s = t_8.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_21 = t_7;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_12 = __f0;
{ let __nm_s = v_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_20 = t_7;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_13 = __f0;
r_20 = t_7;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_14 = __f0;
t_15 = __nm_bofs(((v_14) as i128));
r_20 = __nm_badd(t_7, t_15);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_16 = __f0;
r_20 = t_7;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_17 = __f0;
r_20 = t_7;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_18 = __f0;
r_20 = t_7;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_19 = __f0;
r_20 = t_7;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_21;
t_9 = (t_9).wrapping_add(1u64);
}
x_22 = t_7;
t_23 = k_strata_kernel_aggregates_finish_c05260f7_u_k5f4d93d5();
t_24 = __nm_ble(t_23, x_22.clone());
t_25 = Big::S(9223372036854775807i64);
t_26 = __nm_ble(x_22.clone(), t_25);
t_27 = ((t_24) & (t_26));
if (t_27) != 0 {
if (((__nm_blt(x_22.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_22.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_28 = ((__nm_btos(x_22)) as i64);
t_29 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_28)) };
t_30 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_29)) };
t_31 = k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76();
t_32 = Tstd_Tuple2_dc06b7c6 { f_0: t_30, f_1: t_31 };
r_41 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_32)) };
} else {
t_33 = k_strata_kernel_aggregates_finish_c05260f7_u_kfc0132a3();
t_34 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_35 = k_strata_kernel_aggregates_finish_c05260f7_u_ke730ddcd();
t_36 = __nm_bdec(x_22);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_aggregates_finish_c05260f7_u_ke1393368();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_33, t_34, t_39);
r_41 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C1(t_40)) };
}
r_174 = r_41;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_42 = Big::S(0i64);
t_43 = t_42;
t_45 = 0u64;
t_46 = (a1.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = a1[__nm_ix(t_45)].clone();
{ let __nm_s = t_44.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_57 = t_43;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_56 = t_43;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_49 = __f0;
r_56 = t_43;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_50 = __f0;
t_51 = __nm_bofs(((v_50) as i128));
r_56 = __nm_badd(t_43, t_51);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_52 = __f0;
r_56 = t_43;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_53 = __f0;
r_56 = t_43;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_54 = __f0;
r_56 = t_43;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_55 = __f0;
r_56 = t_43;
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
t_43 = r_57;
t_45 = (t_45).wrapping_add(1u64);
}
x_58 = t_43;
t_59 = Big::S(0i64);
t_60 = t_59;
t_62 = 0u64;
t_63 = (a1.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = a1[__nm_ix(t_62)].clone();
{ let __nm_s = t_61.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_74 = t_60;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_65 = __f0;
{ let __nm_s = v_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_73 = t_60;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_66 = __f0;
r_73 = t_60;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_67 = __f0;
t_68 = Big::S(1i64);
r_73 = __nm_badd(t_60, t_68);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_69 = __f0;
r_73 = t_60;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_70 = __f0;
r_73 = t_60;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_71 = __f0;
r_73 = t_60;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_72 = __f0;
r_73 = t_60;
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
_ => {
__nm_trap();
}
}
}
t_60 = r_74;
t_62 = (t_62).wrapping_add(1u64);
}
x_75 = t_60;
t_76 = Big::S(0i64);
t_77 = __nm_beq(x_75.clone(), t_76);
if (t_77) != 0 {
r_94 = k_strata_kernel_aggregates_finish_c05260f7_u_k75226eed();
} else {
x_78 = k_std_int_div_trunc_aa261f63_u(x_58, x_75);
t_79 = k_strata_kernel_aggregates_finish_c05260f7_u_k5f4d93d5();
t_80 = __nm_ble(t_79, x_78.clone());
t_81 = Big::S(9223372036854775807i64);
t_82 = __nm_ble(x_78.clone(), t_81);
t_83 = ((t_80) & (t_82));
if (t_83) != 0 {
if (((__nm_blt(x_78.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_78.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_84 = ((__nm_btos(x_78)) as i64);
t_85 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_84)) };
t_86 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_85)) };
t_87 = k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76();
t_88 = Tstd_Tuple2_dc06b7c6 { f_0: t_86, f_1: t_87 };
r_93 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_88)) };
} else {
t_89 = k_strata_kernel_aggregates_finish_c05260f7_u_kfc0132a3();
t_90 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_91 = k_strata_kernel_aggregates_finish_c05260f7_u_k3f062f73();
t_92 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_89, t_90, t_91);
r_93 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C1(t_92)) };
}
r_94 = r_93;
}
r_174 = r_94;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_95 = k_strata_kernel_aggregates_finish_c05260f7_u_k596c5888();
t_96 = t_95;
t_98 = 0u64;
t_99 = (a1.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = a1[__nm_ix(t_98)].clone();
{ let __nm_s = t_97.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_106 = t_96;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_101 = __f0;
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_105 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_101)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_102 = __f0;
t_103 = k_strata_types_Value_cmp_bb1e0072_u(v_101.clone(), v_102.clone());
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_104 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_101)) };
}
__nm_Tstd_Ordering::C1 => {
r_104 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_102)) };
}
__nm_Tstd_Ordering::C2 => {
r_104 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_102)) };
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
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
t_96 = r_106;
t_98 = (t_98).wrapping_add(1u64);
}
x_107 = t_96;
t_108 = k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76();
t_109 = Tstd_Tuple2_dc06b7c6 { f_0: x_107, f_1: t_108 };
r_174 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_109)) };
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_110 = k_strata_kernel_aggregates_finish_c05260f7_u_k596c5888();
t_111 = t_110;
t_113 = 0u64;
t_114 = (a1.len() as u64);
'l_L_115: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_113) >= (t_114)) as u8)) != 0 {
break 'l_L_115;
} else {
}
t_112 = a1[__nm_ix(t_113)].clone();
{ let __nm_s = t_112.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_121 = t_111;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_116 = __f0;
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_120 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_116)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_117 = __f0;
t_118 = k_strata_types_Value_cmp_bb1e0072_u(v_116.clone(), v_117.clone());
{ let __nm_s = t_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_119 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_117)) };
}
__nm_Tstd_Ordering::C1 => {
r_119 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_116)) };
}
__nm_Tstd_Ordering::C2 => {
r_119 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
r_121 = r_120;
}
_ => {
__nm_trap();
}
}
}
t_111 = r_121;
t_113 = (t_113).wrapping_add(1u64);
}
x_122 = t_111;
t_123 = k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76();
t_124 = Tstd_Tuple2_dc06b7c6 { f_0: x_122, f_1: t_123 };
r_174 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_124)) };
}
__nm_Tstrata_types_AggregateKind::C5 => {
t_125 = k_strata_kernel_aggregates_finish_c05260f7_u_kc471bf04();
t_126 = t_125;
t_128 = 0u64;
t_129 = (a1.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = a1[__nm_ix(t_128)].clone();
{ let __nm_s = t_127.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_133 = t_126;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_131 = __f0;
t_132 = Tstd_Tuple2_ff752859 { f_0: v_131, f_1: t_127.f_0 };
r_133 = { let mut __t = t_126; let __v = t_132; __nm_push("strata.kernel.aggregates.finish", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_126 = r_133;
t_128 = (t_128).wrapping_add(1u64);
}
x_134 = t_126;
t_145 = { let __c0 = a0.f_6; (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> { k_strata_kernel_aggregates_finish_c05260f7_u_l_135(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>>) };
x_146 = k_std_array_sort_9bde1ecb_u(t_145, x_134);
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_148 = Big::S(1i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_147 = __f0;
r_148 = __nm_bofu(((v_147) as u128));
}
_ => {
__nm_trap();
}
}
}
x_149 = r_148;
t_150 = Big::S(0i64);
t_151 = __nm_bofu((((x_146.len() as u64)) as u128));
t_152 = k_std_int_min_dc475d91_u(x_149, t_151);
t_153 = __nm_bofu((((x_146.len() as u64)) as u128));
if (((__nm_blt(t_150.clone(), Big::S(0i64))) | (((__nm_blt(t_152.clone(), Big::S(0i64))) | (((__nm_blt(t_153.clone(), t_150.clone())) | (__nm_blt(__nm_bsub(t_153.clone(), t_150.clone()), t_152.clone())))))))) != 0 {
__nm_fail("strata.kernel.aggregates.finish", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_154 = __nm_arr_slice("strata.kernel.aggregates.finish", x_146, ((__nm_btos(t_150)) as u64), ((__nm_btos(t_152)) as u64));
t_155 = k_strata_kernel_aggregates_finish_c05260f7_u_k596c5888();
t_168 = { (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Tstrata_types_ValueMap { k_strata_kernel_aggregates_finish_c05260f7_u_l_156(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap>) };
t_169 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_170 = 0u64;
t_171 = (x_154.len() as u64);
'l_L_172: loop {
__nm_tick("strata.kernel.aggregates.finish");
if ((((t_170) >= (t_171)) as u8)) != 0 {
break 'l_L_172;
} else {
}
{ let __v = (&*(t_168.clone()))(x_154[__nm_ix(t_170)].clone()); __nm_push("strata.kernel.aggregates.finish", &mut t_169, __v); }
t_170 = (t_170).wrapping_add(1u64);
}
t_173 = Tstd_Tuple2_dc06b7c6 { f_0: t_155, f_1: t_169 };
r_174 = Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_173)) };
}
_ => {
__nm_trap();
}
}
}
return r_174;
}

fn k_strata_kernel_aggregates_finish_c05260f7_u_k3f062f73__nm_init() -> Arc<String> {
return Arc::new(String::from("an average does not fit the type of its field"));
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_k3f062f73() -> Arc<String> { __nm_konst(17443777453947598293u64, "k_strata_kernel_aggregates_finish_c05260f7_u_k3f062f73", k_strata_kernel_aggregates_finish_c05260f7_u_k3f062f73__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_k596c5888__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_k596c5888() -> Tstd_Option_c822ccc5 { __nm_konst(5409359524957333595u64, "k_strata_kernel_aggregates_finish_c05260f7_u_k596c5888", k_strata_kernel_aggregates_finish_c05260f7_u_k596c5888__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_k5f4d93d5__nm_init() -> Big {
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_k5f4d93d5() -> Big { __nm_konst(14821264610785571986u64, "k_strata_kernel_aggregates_finish_c05260f7_u_k5f4d93d5", k_strata_kernel_aggregates_finish_c05260f7_u_k5f4d93d5__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_k75226eed__nm_init() -> Tstrata_types_Result_9f885fb7 {
let mut t_0: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
t_0 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
t_1 = Arc::new(Vec::<Tstrata_types_ValueMap>::new());
t_2 = Tstd_Tuple2_dc06b7c6 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_9f885fb7 { v: Arc::new(__nm_Tstrata_types_Result_9f885fb7::C0(t_2)) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_k75226eed() -> Tstrata_types_Result_9f885fb7 { __nm_konst(8646149167533733155u64, "k_strata_kernel_aggregates_finish_c05260f7_u_k75226eed", k_strata_kernel_aggregates_finish_c05260f7_u_k75226eed__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_k801103f9__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_k801103f9() -> Tstd_Ordering { __nm_konst(12660994205443512896u64, "k_strata_kernel_aggregates_finish_c05260f7_u_k801103f9", k_strata_kernel_aggregates_finish_c05260f7_u_k801103f9__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_ka15c6a83__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_ka15c6a83() -> Arc<String> { __nm_konst(13882710124597448152u64, "k_strata_kernel_aggregates_finish_c05260f7_u_ka15c6a83", k_strata_kernel_aggregates_finish_c05260f7_u_ka15c6a83__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_ka15df326__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_ka15df326() -> Arc<String> { __nm_konst(15711050729585518158u64, "k_strata_kernel_aggregates_finish_c05260f7_u_ka15df326", k_strata_kernel_aggregates_finish_c05260f7_u_ka15df326__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76__nm_init() -> Arc<Vec<Tstrata_types_ValueMap>> {
return Arc::new(Vec::<Tstrata_types_ValueMap>::new());
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76() -> Arc<Vec<Tstrata_types_ValueMap>> { __nm_konst(2096808172377974309u64, "k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76", k_strata_kernel_aggregates_finish_c05260f7_u_kb7b02c76__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_kc471bf04__nm_init() -> Arc<Vec<Tstd_Tuple2_ff752859>> {
return Arc::new(Vec::<Tstd_Tuple2_ff752859>::new());
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_kc471bf04() -> Arc<Vec<Tstd_Tuple2_ff752859>> { __nm_konst(14600108723721703895u64, "k_strata_kernel_aggregates_finish_c05260f7_u_kc471bf04", k_strata_kernel_aggregates_finish_c05260f7_u_kc471bf04__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_ke1393368__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not fit the type of its field"));
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_ke1393368() -> Arc<String> { __nm_konst(10848952909583680656u64, "k_strata_kernel_aggregates_finish_c05260f7_u_ke1393368", k_strata_kernel_aggregates_finish_c05260f7_u_ke1393368__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_ke730ddcd__nm_init() -> Arc<String> {
return Arc::new(String::from("a sum of "));
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_ke730ddcd() -> Arc<String> { __nm_konst(14693203203969761102u64, "k_strata_kernel_aggregates_finish_c05260f7_u_ke730ddcd", k_strata_kernel_aggregates_finish_c05260f7_u_ke730ddcd__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_kee6b9a01__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_kee6b9a01() -> Tstd_Ordering { __nm_konst(6937082862505141700u64, "k_strata_kernel_aggregates_finish_c05260f7_u_kee6b9a01", k_strata_kernel_aggregates_finish_c05260f7_u_kee6b9a01__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_kf238ad9f__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_kf238ad9f() -> Tstd_Ordering { __nm_konst(11910868351490788163u64, "k_strata_kernel_aggregates_finish_c05260f7_u_kf238ad9f", k_strata_kernel_aggregates_finish_c05260f7_u_kf238ad9f__nm_init) }

fn k_strata_kernel_aggregates_finish_c05260f7_u_kfc0132a3__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_kfc0132a3() -> Tstrata_types_ErrorKind { __nm_konst(15730167152722884771u64, "k_strata_kernel_aggregates_finish_c05260f7_u_kfc0132a3", k_strata_kernel_aggregates_finish_c05260f7_u_kfc0132a3__nm_init) }

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_135(mut cp_144: u8, mut a0: Tstd_Tuple2_ff752859) -> Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering> {
return { let __c0 = a0; let __c1 = cp_144; (Arc::new(move |_a0: Tstd_Tuple2_ff752859| -> Tstd_Ordering { k_strata_kernel_aggregates_finish_c05260f7_u_l_136(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ff752859) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_136(mut cp_137: Tstd_Tuple2_ff752859, mut cp_139: u8, mut a0: Tstd_Tuple2_ff752859) -> Tstd_Ordering {
let mut x_138: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_140: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_141: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut x_142: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_143: Tstd_Ordering = Tstd_Ordering::__nm_zero();
x_138 = k_strata_types_Value_cmp_bb1e0072_u(cp_137.f_0, a0.f_0);
if (cp_139) != 0 {
{ let __nm_s = x_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_140 = k_strata_kernel_aggregates_finish_c05260f7_u_kee6b9a01();
}
__nm_Tstd_Ordering::C1 => {
r_140 = k_strata_kernel_aggregates_finish_c05260f7_u_kf238ad9f();
}
__nm_Tstd_Ordering::C2 => {
r_140 = k_strata_kernel_aggregates_finish_c05260f7_u_k801103f9();
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
} else {
r_141 = x_138;
}
x_142 = r_141;
{ let __nm_s = x_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_143 = k_strata_kernel_aggregates_finish_c05260f7_u_k801103f9();
}
__nm_Tstd_Ordering::C1 => {
r_143 = k_strata_types_RecordId_cmp_56318dd7_u(cp_137.f_1, a0.f_1);
}
__nm_Tstd_Ordering::C2 => {
r_143 = k_strata_kernel_aggregates_finish_c05260f7_u_kee6b9a01();
}
_ => {
__nm_trap();
}
}
}
return r_143;
}

pub fn k_strata_kernel_aggregates_finish_c05260f7_u_l_156(mut a0: Tstd_Tuple2_ff752859) -> Tstrata_types_ValueMap {
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_159: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_162: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_165: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_166: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_167: Arc<String> = Arc::new(String::new());
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_std_map_empty_0cbb3f3c();
t_160 = k_strata_kernel_aggregates_finish_c05260f7_u_ka15c6a83();
t_161 = k_strata_kernel_json_types_RecordId_5bd2d2d8(a0.f_1);
t_162 = k_std_map_insert_a965dc39_u(t_158, t_159, t_160, t_161);
t_163 = k_strata_kernel_aggregates_finish_c05260f7_u_ka15df326();
t_164 = k_strata_kernel_aggregates_plain_ea276c16(a0.f_0);
t_165 = k_std_map_insert_a965dc39_u(t_157, t_162, t_163, t_164);
t_166 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_165)) };
t_167 = k_strata_kernel_json_text_9f83c7e0(t_166);
return Tstrata_types_ValueMap { f_0: t_167 };
}

pub fn k_strata_kernel_aggregates_group_value_2dc3309f_u(mut a0: Arc<Vec<Tstd_Tuple2_07de8b64>>, mut a1: Big) -> Tstd_Option_c822ccc5 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_4: u8 = 0u8;
let mut r_5: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_6: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
t_2 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_2, a1.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.group_value", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_3 = {a0}[__nm_ix(((__nm_btos(a1)) as u64))].clone();
t_4 = (((x_3.f_0) == (0u8)) as u8);
if (t_4) != 0 {
r_5 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_3.f_1)) };
} else {
r_5 = k_strata_kernel_aggregates_group_value_2dc3309f_u_kc817da5a();
}
r_6 = r_5;
} else {
r_6 = k_strata_kernel_aggregates_group_value_2dc3309f_u_kc817da5a();
}
return r_6;
}

fn k_strata_kernel_aggregates_group_value_2dc3309f_u_kc817da5a__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_aggregates_group_value_2dc3309f_u_kc817da5a() -> Tstd_Option_c822ccc5 { __nm_konst(12967948998075126296u64, "k_strata_kernel_aggregates_group_value_2dc3309f_u_kc817da5a", k_strata_kernel_aggregates_group_value_2dc3309f_u_kc817da5a__nm_init) }

pub fn k_strata_kernel_aggregates_matches_0beed152_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut v_8: u8 = 0u8;
let mut v_9: i64 = 0i64;
let mut v_10: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_aggregates_needs_703c5eda_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AggregateRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>);
let mut t_6: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_7: u8 = 0u8;
let mut x_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_10: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_11: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_12: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_14: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_15: u32 = 0u32;
let mut t_16: u32 = 0u32;
let mut t_17: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed>);
let mut t_24: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut r_28: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_32: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_33: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_34: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8.clone(), a1.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_34 = k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_2 = __f0;
t_5 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> u8 { k_strata_kernel_aggregates_needs_703c5eda_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> u8>) };
t_6 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_2.clone());
t_7 = k_std_array_any_bec6bf04_u(t_5, t_6);
if (t_7) != 0 {
x_8 = k_strata_kernel_summary_served_key_98acb0bd_u(a0.clone(), a1.clone());
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
x_9 = v_2.f_1.clone();
x_10 = a1.f_2;
t_11 = k_strata_kernel_aggregates_needs_703c5eda_u_ka454f65f();
t_12 = k_strata_kernel_query_plan_filter_access_441a7a56_u(a0, v_2, x_10, t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_13 = k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e();
t_14 = k_strata_kernel_aggregates_needs_703c5eda_u_k86f63838();
t_15 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_16 = (t_15).wrapping_add(1u32);
t_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(x_9, t_14, t_16)) };
r_28 = { let mut __t = t_13; let __v = t_17; __nm_push("strata.kernel.aggregates.needs", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
r_28 = k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e();
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
t_23 = { let __c0 = x_9; let __c1 = v_18; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_StateNeed { k_strata_kernel_aggregates_needs_703c5eda_u_l_20(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_StateNeed>) };
t_24 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_25 = 0u64;
t_26 = (v_19.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.aggregates.needs");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
{ let __v = (&*(t_23.clone()))(v_19[__nm_ix(t_25)].clone()); __nm_push("strata.kernel.aggregates.needs", &mut t_24, __v); }
t_25 = (t_25).wrapping_add(1u64);
}
r_28 = t_24;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_28;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_29 = __f0;
t_30 = k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e();
t_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_29)) };
r_32 = { let mut __t = t_30; let __v = t_31; __nm_push("strata.kernel.aggregates.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
} else {
r_33 = k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e();
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

fn k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(8414276633698917062u64, "k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e", k_strata_kernel_aggregates_needs_703c5eda_u_k1b89bd2e__nm_init) }

fn k_strata_kernel_aggregates_needs_703c5eda_u_k86f63838__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_u_k86f63838() -> Tstd_Option_9c2dd50d { __nm_konst(7944930555880237428u64, "k_strata_kernel_aggregates_needs_703c5eda_u_k86f63838", k_strata_kernel_aggregates_needs_703c5eda_u_k86f63838__nm_init) }

fn k_strata_kernel_aggregates_needs_703c5eda_u_ka454f65f__nm_init() -> Tstd_Option_661ee55f {
return Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C0) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_u_ka454f65f() -> Tstd_Option_661ee55f { __nm_konst(11300215864527960499u64, "k_strata_kernel_aggregates_needs_703c5eda_u_ka454f65f", k_strata_kernel_aggregates_needs_703c5eda_u_ka454f65f__nm_init) }

pub fn k_strata_kernel_aggregates_needs_703c5eda_u_l_20(mut cp_21: Tstrata_types_ObjectTypeId, mut cp_22: Tstrata_types_FieldId, mut a0: Tstrata_types_Value) -> Tstrata_types_StateNeed {
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(cp_21, cp_22, a0)) };
}

pub fn k_strata_kernel_aggregates_needs_703c5eda_u_l_3(mut cp_4: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_AggregateDef) -> u8 {
return k_strata_types_AggregateId_eq_ff20ac64_u(a0.f_0, cp_4.f_1);
}

pub fn k_strata_kernel_aggregates_plain_ea276c16(mut a0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut v_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_13: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut r_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_17 = k_strata_kernel_aggregates_plain_ea276c16_k1004521e();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
t_2 = __nm_bofs(((v_1) as i128));
t_3 = __nm_bdec(t_2);
r_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_3)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0;
r_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_4)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0;
t_6 = __nm_bofs(((v_5) as i128));
t_7 = __nm_bdec(t_6);
r_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_7)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_8 = __f0;
t_9 = __nm_bofu(((v_8.f_0) as u128));
t_10 = __nm_bdec(t_9);
r_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_10)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_aggregates_plain_ea276c16(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_13 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_14 = 0u64;
t_15 = (v_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.aggregates.plain");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(v_11[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.aggregates.plain", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
r_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_aggregates_plain_ea276c16_k1004521e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_kernel_aggregates_plain_ea276c16_k1004521e() -> Tstrata_types_Json { __nm_konst(6421172084742883257u64, "k_strata_kernel_aggregates_plain_ea276c16_k1004521e", k_strata_kernel_aggregates_plain_ea276c16_k1004521e__nm_init) }

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c();
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.aggregates.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

fn k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(8900860106754487344u64, "k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c", k_strata_kernel_aggregates_refusal_864b78ef_u_k8e10d99c__nm_init) }

pub fn k_strata_kernel_aggregates_run_aae142fb_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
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
let mut x_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_12: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_13: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_14: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_15: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_26: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_27: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut r_32: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_33: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_34: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_35: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_43: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_45: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut r_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Arc<String> = Arc::new(String::new());
let mut r_56: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_58: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_59: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_66: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_67: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_73: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_92: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_93: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut t_94: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_95: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_98: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_102: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_105: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_106: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_107: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_108: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_110: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_111: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut t_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: u64 = 0u64;
let mut t_114: u64 = 0u64;
let mut v_116: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_117: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_118: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_119: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_125: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_126: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_127: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_129: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_131: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut r_132: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_133: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut r_134: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_135: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_136: Tstrata_types_Result_dc975978 = Tstrata_types_Result_dc975978::__nm_zero();
let mut v_137: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
let mut t_138: Big = Big::default();
let mut t_139: u32 = 0u32;
let mut t_140: Big = Big::default();
let mut t_141: u8 = 0u8;
let mut t_142: u32 = 0u32;
let mut r_143: Big = Big::default();
let mut x_144: Big = Big::default();
let mut t_145: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_146: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_147: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_148: u32 = 0u32;
let mut t_149: u32 = 0u32;
let mut t_150: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_151: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_152: u32 = 0u32;
let mut t_153: Big = Big::default();
let mut t_154: Big = Big::default();
let mut t_155: u8 = 0u8;
let mut t_156: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: u32 = 0u32;
let mut t_171: Big = Big::default();
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_175: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_176: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_177: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_178: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_179: u32 = 0u32;
let mut t_180: u32 = 0u32;
let mut t_181: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_182: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_183: u32 = 0u32;
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: u8 = 0u8;
let mut t_187: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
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
let mut t_201: u32 = 0u32;
let mut t_202: Big = Big::default();
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_206: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_207: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_208: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_210: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_211: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_212: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_213: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_214: u64 = 0u64;
let mut t_215: u64 = 0u64;
let mut v_217: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_218: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_219: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_220: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_221: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_222: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_223: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_224: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_225: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_226: u32 = 0u32;
let mut t_227: Big = Big::default();
let mut t_228: Big = Big::default();
let mut t_229: u8 = 0u8;
let mut t_230: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Big = Big::default();
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: u32 = 0u32;
let mut t_249: Big = Big::default();
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_256: Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>);
let mut t_257: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_258: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_260: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut r_261: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_262: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_263: Big = Big::default();
let mut t_264: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_265: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_266: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_267: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_268: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_269: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_270: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_271: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_272: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_273: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_274: Arc<String> = Arc::new(String::new());
let mut t_275: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_282: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_283: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_284: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_285: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_288: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_289: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_290: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0.clone(), a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = k_strata_kernel_aggregates_run_aae142fb_u_kd74e2725();
t_3 = k_strata_kernel_aggregates_run_aae142fb_u_k63ded9f9();
t_4 = k_strata_kernel_intent_DomainError_new_996df661_u(t_2, t_3);
r_290 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_4)) };
} else {
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_5 = k_strata_kernel_aggregates_run_aae142fb_u_k14574db8();
t_6 = k_strata_kernel_aggregates_run_aae142fb_u_k7ad20d5f();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_6);
r_289 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_types_TenantId_eq_dc38ce95_u(v_8.f_0.clone(), a2.f_0.clone());
if (t_9) != 0 {
x_10 = Tstrata_kernel_rules_Lookup { f_0: v_8.clone(), f_1: a0.f_2.clone() };
x_11 = v_8.f_5.clone();
x_12 = a1.f_0.clone();
x_13 = a2.f_1.clone();
x_14 = a2.f_3.clone();
x_15 = a1.f_2.clone();
x_16 = k_strata_kernel_rules_roles_of_b70b3808_u(v_8.clone(), a2.f_1.clone());
t_17 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_18 = k_std_map_get_44a7418e_u(t_17, x_11.f_8.clone(), x_12.clone());
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_19 = k_strata_kernel_aggregates_run_aae142fb_u_k16a60fb2();
t_20 = k_strata_kernel_aggregates_run_aae142fb_u_k7dcabb4f();
t_21 = __nm_cat(t_20, &*{x_12.f_0});
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_21);
r_284 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_22)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_23.clone());
t_25 = k_strata_kernel_aggregates_run_aae142fb_u_k2138fe20();
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_31 = k_strata_types_AggregateId_eq_ff20ac64_u(t_27.f_0.clone(), a1.f_1.clone());
if (t_31) != 0 {
r_32 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_27)) };
} else {
r_32 = k_strata_kernel_aggregates_run_aae142fb_u_k2138fe20();
}
r_34 = r_32;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_33 = __f0.clone();
r_34 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_34;
t_28 = (t_28).wrapping_add(1u64);
}
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
t_35 = k_strata_kernel_aggregates_run_aae142fb_u_k16a60fb2();
t_36 = k_strata_kernel_aggregates_run_aae142fb_u_k7abe8e5c();
t_37 = __nm_cat(t_36, &*{x_12.f_0});
t_38 = k_strata_kernel_aggregates_run_aae142fb_u_ka0b5a7f0();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = a1.f_1.f_0;
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = k_strata_kernel_intent_DomainError_new_996df661_u(t_35, t_41);
r_283 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_42)) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_43 = __f0;
t_44 = k_std_map_keys_28cb092c(a1.f_2.clone());
t_45 = k_strata_kernel_aggregates_run_aae142fb_u_kf850e0b5();
t_46 = t_45;
t_48 = 0u64;
t_49 = (t_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = t_44[__nm_ix(t_48)].clone();
{ let __nm_s = t_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_std_set_has_d3ea80de_u(t_51, v_23.f_3.clone(), t_47.clone());
t_53 = ((t_52) ^ (1u8));
if (t_53) != 0 {
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_47)) };
} else {
r_54 = k_strata_kernel_aggregates_run_aae142fb_u_kf850e0b5();
}
r_56 = r_54;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0.clone();
r_56 = t_46;
}
_ => {
__nm_trap();
}
}
}
t_46 = r_56;
t_48 = (t_48).wrapping_add(1u64);
}
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_58 = k_std_map_get_72d7be2b_u(t_57, x_11.f_1.clone(), v_23.f_1.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_59 = k_strata_kernel_aggregates_run_aae142fb_u_keeeac694();
t_60 = k_strata_kernel_aggregates_run_aae142fb_u_kc303423a();
t_61 = v_23.f_1.f_0;
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_intent_DomainError_new_996df661_u(t_59, t_62);
r_273 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_63)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_64 = __f0;
t_65 = k_std_map_keys_4df52101(a1.f_3.clone());
t_66 = k_strata_kernel_aggregates_run_aae142fb_u_kfb6cd4fd();
t_67 = t_66;
t_69 = 0u64;
t_70 = (t_65.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = t_65[__nm_ix(t_69)].clone();
{ let __nm_s = t_67.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_72 = k_strata_types_FieldId_eq_929a38f5(t_68.clone());
t_73 = k_strata_kernel_aggregates_declared_of_bb9a615b(v_23.clone());
t_74 = k_std_array_any_5fb98682_u(t_72, t_73);
t_75 = ((t_74) ^ (1u8));
if (t_75) != 0 {
t_76 = k_strata_kernel_aggregates_run_aae142fb_u_kd0114c7e();
t_77 = k_strata_kernel_aggregates_run_aae142fb_u_kad4f5656();
t_78 = __nm_cat(t_77, &*{x_12.f_0.clone()});
t_79 = k_strata_kernel_aggregates_run_aae142fb_u_ke60a0fb6();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = __nm_cat(t_80, &*{t_68.f_0.clone()});
t_82 = k_strata_kernel_aggregates_run_aae142fb_u_k7abe8e5c();
t_83 = __nm_cat(t_82, &*{x_12.f_0.clone()});
t_84 = k_strata_kernel_aggregates_run_aae142fb_u_kd90097e7();
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = __nm_cat(t_85, &*{t_68.f_0});
t_87 = k_strata_kernel_aggregates_run_aae142fb_u_ke45b240a();
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_76, t_81, t_88);
r_90 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_89)) };
} else {
r_90 = k_strata_kernel_aggregates_run_aae142fb_u_kfb6cd4fd();
}
r_92 = r_90;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_91 = __f0.clone();
r_92 = t_67;
}
_ => {
__nm_trap();
}
}
}
t_67 = r_92;
t_69 = (t_69).wrapping_add(1u64);
}
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_93 = k_strata_kernel_summary_answer_94a35133_u(a0, a1.clone(), a2);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a43afa2c::C0 => {
t_94 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_95 = k_std_map_keys_4df52101(a1.f_3.clone());
{ let __nm_s = v_43.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_98 = k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_96 = __f0.clone();
t_97 = k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061();
r_98 = { let mut __t = t_97; let __v = v_96; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_99 = k_std_array_concat_02eb6597_u(t_95, r_98);
{ let __nm_s = v_43.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_102 = k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_100 = __f0.clone();
t_101 = k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061();
r_102 = { let mut __t = t_101; let __v = v_100; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_103 = k_std_array_concat_02eb6597_u(t_99, r_102);
{ let __nm_s = v_43.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_106 = k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_104 = __f0.clone();
t_105 = k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061();
r_106 = { let mut __t = t_105; let __v = v_104; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_107 = k_std_array_concat_02eb6597_u(t_103, r_106);
t_108 = k_std_set_of_array_9490bc44_u(t_94, t_107);
t_109 = k_std_set_elements_78e553b6(t_108);
t_110 = k_strata_kernel_aggregates_run_aae142fb_u_k95d51d37();
t_111 = t_110;
t_113 = 0u64;
t_114 = (t_109.len() as u64);
'l_L_115: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_113) >= (t_114)) as u8)) != 0 {
break 'l_L_115;
} else {
}
t_112 = t_109[__nm_ix(t_113)].clone();
{ let __nm_s = t_111.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_116 = __f0.clone();
t_117 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_118 = k_std_map_get_57f6cd71_u(t_117, v_64.f_2.clone(), t_112.clone());
{ let __nm_s = t_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_119 = k_strata_kernel_aggregates_run_aae142fb_u_k88aad490();
t_120 = v_64.f_0.f_0.clone();
t_121 = k_strata_kernel_aggregates_run_aae142fb_u_k5a3988c2();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = __nm_cat(t_122, &*{t_112.f_0});
t_124 = k_strata_kernel_intent_DomainError_new_996df661_u(t_119, t_123);
r_134 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C1(t_124)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_125 = __f0;
x_126 = v_125.f_2;
x_127 = v_125.f_6;
t_128 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_129 = k_std_map_insert_2ccd6ed1_u(t_128, v_116.f_0, t_112.clone(), x_126);
{ let __nm_s = x_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_132 = v_116.f_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_130 = __f0;
t_131 = Tstd_Tuple2_a2ca5eaf { f_0: t_112, f_1: v_130 };
r_132 = { let mut __t = v_116.f_1; let __v = t_131; __nm_push("strata.kernel.aggregates.run", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_133 = Tstd_Tuple2_a62a8eea { f_0: t_129, f_1: r_132 };
r_134 = Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_133)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_134;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_135 = __f0.clone();
r_136 = t_111;
}
_ => {
__nm_trap();
}
}
}
t_111 = r_136;
t_113 = (t_113).wrapping_add(1u64);
}
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc975978::C0(__f0) => {
v_137 = __f0;
t_138 = __nm_bofu(((v_43.f_7.clone()) as u128));
t_139 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_140 = __nm_bofu(((t_139) as u128));
t_141 = __nm_blt(t_138, t_140);
if (t_141) != 0 {
r_143 = __nm_bofu(((v_43.f_7.clone()) as u128));
} else {
t_142 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
r_143 = __nm_bofu(((t_142) as u128));
}
x_144 = r_143;
t_145 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_13.clone())) };
t_146 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_11.clone(), v_23.clone(), x_15.clone(), t_145);
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
t_147 = k_strata_kernel_aggregates_run_aae142fb_u_k44b6a633();
t_148 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_149 = (t_148).wrapping_add(1u32);
t_150 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_10.clone(), v_23.f_1.clone(), t_147, t_149);
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_151 = __f0;
t_152 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_153 = __nm_bofu(((t_152) as u128));
t_154 = __nm_bofu((((v_151.len() as u64)) as u128));
t_155 = __nm_blt(t_153, t_154);
if (t_155) != 0 {
t_156 = k_strata_kernel_aggregates_run_aae142fb_u_k675a6d80();
t_157 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_158 = k_strata_kernel_aggregates_run_aae142fb_u_k9d4a6ea7();
t_159 = v_43.f_0.f_0.clone();
t_160 = __nm_cat(t_158, &*{t_159});
t_161 = k_strata_kernel_aggregates_run_aae142fb_u_kdb85741f();
t_162 = __nm_cat(t_160, &*{t_161});
t_163 = __nm_cat(t_162, &*{x_12.f_0.clone()});
t_164 = k_strata_kernel_aggregates_run_aae142fb_u_k7fd8d271();
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = v_23.f_1.f_0.clone();
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = k_strata_kernel_aggregates_run_aae142fb_u_kb7d89995();
t_169 = __nm_cat(t_167, &*{t_168});
t_170 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_171 = __nm_bofu(((t_170) as u128));
t_172 = __nm_bdec(t_171);
t_173 = __nm_cat(t_169, &*{t_172});
t_174 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_156, t_157, t_173);
r_175 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_174)) };
} else {
r_175 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_151)) };
}
r_177 = r_175;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_176 = __f0;
r_177 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_176)) };
}
_ => {
__nm_trap();
}
}
}
r_261 = r_177;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
t_178 = k_strata_kernel_aggregates_run_aae142fb_u_k44b6a633();
t_179 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_180 = (t_179).wrapping_add(1u32);
t_181 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(x_10.clone(), v_23.f_1.clone(), t_178, t_180);
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_182 = __f0;
t_183 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_184 = __nm_bofu(((t_183) as u128));
t_185 = __nm_bofu((((v_182.len() as u64)) as u128));
t_186 = __nm_blt(t_184, t_185);
if (t_186) != 0 {
t_187 = k_strata_kernel_aggregates_run_aae142fb_u_k675a6d80();
t_188 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_189 = k_strata_kernel_aggregates_run_aae142fb_u_k9d4a6ea7();
t_190 = v_43.f_0.f_0.clone();
t_191 = __nm_cat(t_189, &*{t_190});
t_192 = k_strata_kernel_aggregates_run_aae142fb_u_kdb85741f();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = __nm_cat(t_193, &*{x_12.f_0.clone()});
t_195 = k_strata_kernel_aggregates_run_aae142fb_u_k7fd8d271();
t_196 = __nm_cat(t_194, &*{t_195});
t_197 = v_23.f_1.f_0.clone();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = k_strata_kernel_aggregates_run_aae142fb_u_kb7d89995();
t_200 = __nm_cat(t_198, &*{t_199});
t_201 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_202 = __nm_bofu(((t_201) as u128));
t_203 = __nm_bdec(t_202);
t_204 = __nm_cat(t_200, &*{t_203});
t_205 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_187, t_188, t_204);
r_206 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_205)) };
} else {
r_206 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(v_182)) };
}
r_208 = r_206;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_207 = __f0;
r_208 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_207)) };
}
_ => {
__nm_trap();
}
}
}
r_261 = r_208;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_209 = __f0;
v_210 = __f1;
t_211 = k_strata_kernel_aggregates_run_aae142fb_u_k48bbe0df();
t_212 = t_211;
t_214 = 0u64;
t_215 = (v_210.len() as u64);
'l_L_216: loop {
__nm_tick("strata.kernel.aggregates.run");
if ((((t_214) >= (t_215)) as u8)) != 0 {
break 'l_L_216;
} else {
}
t_213 = v_210[__nm_ix(t_214)].clone();
{ let __nm_s = t_212.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_217 = __f0.clone();
t_218 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(x_10.clone(), v_23.f_1.clone(), v_209.clone(), t_213);
{ let __nm_s = t_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_219 = __f0;
t_220 = k_std_array_concat_4edfa6b5_u(v_217, v_219);
r_222 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_220)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_221 = __f0;
r_222 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_221)) };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_222;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_223 = __f0.clone();
r_224 = t_212;
}
_ => {
__nm_trap();
}
}
}
t_212 = r_224;
t_214 = (t_214).wrapping_add(1u64);
}
{ let __nm_s = t_212;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_225 = __f0;
t_226 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_227 = __nm_bofu(((t_226) as u128));
t_228 = __nm_bofu((((v_225.len() as u64)) as u128));
t_229 = __nm_blt(t_227, t_228);
if (t_229) != 0 {
t_230 = k_strata_kernel_aggregates_run_aae142fb_u_k675a6d80();
t_231 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_232 = k_strata_kernel_aggregates_run_aae142fb_u_k9d4a6ea7();
t_233 = v_43.f_0.f_0.clone();
t_234 = __nm_cat(t_232, &*{t_233});
t_235 = k_strata_kernel_aggregates_run_aae142fb_u_kdb85741f();
t_236 = __nm_cat(t_234, &*{t_235});
t_237 = __nm_cat(t_236, &*{x_12.f_0.clone()});
t_238 = k_strata_kernel_aggregates_run_aae142fb_u_k7ba402f9();
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = __nm_bofu(((({v_225}.len() as u64)) as u128));
t_241 = __nm_bdec(t_240);
t_242 = __nm_cat(t_239, &*{t_241});
t_243 = k_strata_kernel_aggregates_run_aae142fb_u_kbd3c9903();
t_244 = __nm_cat(t_242, &*{t_243});
t_245 = __nm_cat(t_244, &*{v_209.f_0});
t_246 = k_strata_kernel_aggregates_run_aae142fb_u_k890ce2a8();
t_247 = __nm_cat(t_245, &*{t_246});
t_248 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_249 = __nm_bofu(((t_248) as u128));
t_250 = __nm_bdec(t_249);
t_251 = __nm_cat(t_247, &*{t_250});
t_252 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_230, t_231, t_251);
r_258 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_252)) };
} else {
t_256 = { (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> { k_strata_kernel_aggregates_run_aae142fb_u_l_253(_a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>>) };
t_257 = k_std_array_sort_35bf9234_u(t_256, v_225);
r_258 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_257)) };
}
r_260 = r_258;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_259 = __f0;
r_260 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
r_261 = r_260;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_261;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_262 = __f0;
t_263 = Big::S(0i64);
t_264 = k_strata_kernel_aggregates_run_aae142fb_u_k79aad4ce();
r_266 = k_strata_kernel_aggregates_run_loop0_16b6b066_u(v_262, x_144, v_137.f_1, v_137.f_0, v_43, v_23, x_16, x_15, x_14, x_13, x_12, x_11, x_10, v_8, a1, t_263, t_264);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_265 = __f0;
r_266 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_265)) };
}
_ => {
__nm_trap();
}
}
}
r_268 = r_266;
}
__nm_Tstrata_types_Result_dc975978::C1(__f0) => {
v_267 = __f0;
r_268 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_267)) };
}
_ => {
__nm_trap();
}
}
}
r_270 = r_268;
}
__nm_Tstd_Option_a43afa2c::C1(__f0) => {
v_269 = __f0;
r_270 = v_269;
}
_ => {
__nm_trap();
}
}
}
r_272 = r_270;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_271 = __f0;
r_272 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_271)) };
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
r_282 = r_273;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_274 = __f0;
t_275 = k_strata_kernel_aggregates_run_aae142fb_u_kd0114c7e();
t_276 = k_strata_kernel_aggregates_run_aae142fb_u_k7abe8e5c();
t_277 = __nm_cat(t_276, &*{x_12.f_0});
t_278 = k_strata_kernel_aggregates_run_aae142fb_u_k985c25d6();
t_279 = __nm_cat(t_277, &*{t_278});
t_280 = __nm_cat(t_279, &*{v_274});
t_281 = k_strata_kernel_intent_DomainError_new_996df661_u(t_275, t_280);
r_282 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_281)) };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_282;
}
_ => {
__nm_trap();
}
}
}
r_284 = r_283;
}
_ => {
__nm_trap();
}
}
}
r_288 = r_284;
} else {
t_285 = k_strata_kernel_aggregates_run_aae142fb_u_k14574db8();
t_286 = k_strata_kernel_aggregates_run_aae142fb_u_k7ad20d5f();
t_287 = k_strata_kernel_intent_DomainError_new_996df661_u(t_285, t_286);
r_288 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_287)) };
}
r_289 = r_288;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_289;
}
return r_290;
}

fn k_strata_kernel_aggregates_run_aae142fb_u_k14574db8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k14574db8() -> Tstrata_types_ErrorKind { __nm_konst(3259389887802187263u64, "k_strata_kernel_aggregates_run_aae142fb_u_k14574db8", k_strata_kernel_aggregates_run_aae142fb_u_k14574db8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k16a60fb2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C8) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k16a60fb2() -> Tstrata_types_ErrorKind { __nm_konst(2704109021338193052u64, "k_strata_kernel_aggregates_run_aae142fb_u_k16a60fb2", k_strata_kernel_aggregates_run_aae142fb_u_k16a60fb2__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k2138fe20__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k2138fe20() -> Tstd_Option_414b82b7 { __nm_konst(12482649381551701305u64, "k_strata_kernel_aggregates_run_aae142fb_u_k2138fe20", k_strata_kernel_aggregates_run_aae142fb_u_k2138fe20__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k44b6a633__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k44b6a633() -> Tstd_Option_9c2dd50d { __nm_konst(3174797777725264702u64, "k_strata_kernel_aggregates_run_aae142fb_u_k44b6a633", k_strata_kernel_aggregates_run_aae142fb_u_k44b6a633__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k48bbe0df__nm_init() -> Tstrata_types_Result_ead41353 {
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
return Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_0)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k48bbe0df() -> Tstrata_types_Result_ead41353 { __nm_konst(6869754675622063579u64, "k_strata_kernel_aggregates_run_aae142fb_u_k48bbe0df", k_strata_kernel_aggregates_run_aae142fb_u_k48bbe0df__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k5a3988c2__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no field "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k5a3988c2() -> Arc<String> { __nm_konst(4395043297908306532u64, "k_strata_kernel_aggregates_run_aae142fb_u_k5a3988c2", k_strata_kernel_aggregates_run_aae142fb_u_k5a3988c2__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k63ded9f9__nm_init() -> Arc<String> {
return Arc::new(String::from("snapshot is of another tenant"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k63ded9f9() -> Arc<String> { __nm_konst(6636983800634888067u64, "k_strata_kernel_aggregates_run_aae142fb_u_k63ded9f9", k_strata_kernel_aggregates_run_aae142fb_u_k63ded9f9__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k675a6d80__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k675a6d80() -> Tstrata_types_ErrorKind { __nm_konst(5515746116012378690u64, "k_strata_kernel_aggregates_run_aae142fb_u_k675a6d80", k_strata_kernel_aggregates_run_aae142fb_u_k675a6d80__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(2858627558771121299u64, "k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061", k_strata_kernel_aggregates_run_aae142fb_u_k6f7c0061__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k79aad4ce__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k79aad4ce() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(15336563530550705635u64, "k_strata_kernel_aggregates_run_aae142fb_u_k79aad4ce", k_strata_kernel_aggregates_run_aae142fb_u_k79aad4ce__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k7abe8e5c__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k7abe8e5c() -> Arc<String> { __nm_konst(3326193193771652977u64, "k_strata_kernel_aggregates_run_aae142fb_u_k7abe8e5c", k_strata_kernel_aggregates_run_aae142fb_u_k7abe8e5c__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k7ad20d5f__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k7ad20d5f() -> Arc<String> { __nm_konst(11392062909168460008u64, "k_strata_kernel_aggregates_run_aae142fb_u_k7ad20d5f", k_strata_kernel_aggregates_run_aae142fb_u_k7ad20d5f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k7ba402f9__nm_init() -> Arc<String> {
return Arc::new(String::from(" matches "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k7ba402f9() -> Arc<String> { __nm_konst(13024475687025962025u64, "k_strata_kernel_aggregates_run_aae142fb_u_k7ba402f9", k_strata_kernel_aggregates_run_aae142fb_u_k7ba402f9__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k7dcabb4f__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k7dcabb4f() -> Arc<String> { __nm_konst(5350357076071645282u64, "k_strata_kernel_aggregates_run_aae142fb_u_k7dcabb4f", k_strata_kernel_aggregates_run_aae142fb_u_k7dcabb4f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k7fd8d271__nm_init() -> Arc<String> {
return Arc::new(String::from(" reads "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k7fd8d271() -> Arc<String> { __nm_konst(17285419088864019808u64, "k_strata_kernel_aggregates_run_aae142fb_u_k7fd8d271", k_strata_kernel_aggregates_run_aae142fb_u_k7fd8d271__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k88aad490__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k88aad490() -> Tstrata_types_ErrorKind { __nm_konst(8495243699434239411u64, "k_strata_kernel_aggregates_run_aae142fb_u_k88aad490", k_strata_kernel_aggregates_run_aae142fb_u_k88aad490__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k890ce2a8__nm_init() -> Arc<String> {
return Arc::new(String::from(", more than the scan window of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k890ce2a8() -> Arc<String> { __nm_konst(2736384071179819628u64, "k_strata_kernel_aggregates_run_aae142fb_u_k890ce2a8", k_strata_kernel_aggregates_run_aae142fb_u_k890ce2a8__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k95d51d37__nm_init() -> Tstrata_types_Result_dc975978 {
let mut t_0: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_a62a8eea = Tstd_Tuple2_a62a8eea::__nm_zero();
t_0 = k_std_map_empty_7d07b3a5();
t_1 = Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
t_2 = Tstd_Tuple2_a62a8eea { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_dc975978 { v: Arc::new(__nm_Tstrata_types_Result_dc975978::C0(t_2)) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k95d51d37() -> Tstrata_types_Result_dc975978 { __nm_konst(18260424701058811674u64, "k_strata_kernel_aggregates_run_aae142fb_u_k95d51d37", k_strata_kernel_aggregates_run_aae142fb_u_k95d51d37__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k985c25d6__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no parameter "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k985c25d6() -> Arc<String> { __nm_konst(15678328375736923849u64, "k_strata_kernel_aggregates_run_aae142fb_u_k985c25d6", k_strata_kernel_aggregates_run_aae142fb_u_k985c25d6__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_k9d4a6ea7__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_k9d4a6ea7() -> Arc<String> { __nm_konst(16246846545153540541u64, "k_strata_kernel_aggregates_run_aae142fb_u_k9d4a6ea7", k_strata_kernel_aggregates_run_aae142fb_u_k9d4a6ea7__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_ka0b5a7f0__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no aggregate "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_ka0b5a7f0() -> Arc<String> { __nm_konst(6734947181475184015u64, "k_strata_kernel_aggregates_run_aae142fb_u_ka0b5a7f0", k_strata_kernel_aggregates_run_aae142fb_u_ka0b5a7f0__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kad4f5656__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate-filter:"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kad4f5656() -> Arc<String> { __nm_konst(4220159574720172658u64, "k_strata_kernel_aggregates_run_aae142fb_u_kad4f5656", k_strata_kernel_aggregates_run_aae142fb_u_kad4f5656__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kb7d89995__nm_init() -> Arc<String> {
return Arc::new(String::from(", which holds more records than the scan window of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kb7d89995() -> Arc<String> { __nm_konst(5144511434667418480u64, "k_strata_kernel_aggregates_run_aae142fb_u_kb7d89995", k_strata_kernel_aggregates_run_aae142fb_u_kb7d89995__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kbd3c9903__nm_init() -> Arc<String> {
return Arc::new(String::from(" records through the index of "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kbd3c9903() -> Arc<String> { __nm_konst(7679415119191377510u64, "k_strata_kernel_aggregates_run_aae142fb_u_kbd3c9903", k_strata_kernel_aggregates_run_aae142fb_u_kbd3c9903__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kc303423a__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kc303423a() -> Arc<String> { __nm_konst(654042971880449582u64, "k_strata_kernel_aggregates_run_aae142fb_u_kc303423a", k_strata_kernel_aggregates_run_aae142fb_u_kc303423a__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kd0114c7e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kd0114c7e() -> Tstrata_types_ErrorKind { __nm_konst(5448732360251394659u64, "k_strata_kernel_aggregates_run_aae142fb_u_kd0114c7e", k_strata_kernel_aggregates_run_aae142fb_u_kd0114c7e__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kd74e2725__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kd74e2725() -> Tstrata_types_ErrorKind { __nm_konst(1157259823950647179u64, "k_strata_kernel_aggregates_run_aae142fb_u_kd74e2725", k_strata_kernel_aggregates_run_aae142fb_u_kd74e2725__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kd90097e7__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not declare "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kd90097e7() -> Arc<String> { __nm_konst(9501173435551918589u64, "k_strata_kernel_aggregates_run_aae142fb_u_kd90097e7", k_strata_kernel_aggregates_run_aae142fb_u_kd90097e7__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kdb85741f__nm_init() -> Arc<String> {
return Arc::new(String::from(" of query "));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kdb85741f() -> Arc<String> { __nm_konst(4160879427804950560u64, "k_strata_kernel_aggregates_run_aae142fb_u_kdb85741f", k_strata_kernel_aggregates_run_aae142fb_u_kdb85741f__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_ke45b240a__nm_init() -> Arc<String> {
return Arc::new(String::from(" as a field to filter on"));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_ke45b240a() -> Arc<String> { __nm_konst(15765135330514753904u64, "k_strata_kernel_aggregates_run_aae142fb_u_ke45b240a", k_strata_kernel_aggregates_run_aae142fb_u_ke45b240a__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_ke60a0fb6__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_ke60a0fb6() -> Arc<String> { __nm_konst(2728834183998454501u64, "k_strata_kernel_aggregates_run_aae142fb_u_ke60a0fb6", k_strata_kernel_aggregates_run_aae142fb_u_ke60a0fb6__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_keeeac694__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_keeeac694() -> Tstrata_types_ErrorKind { __nm_konst(13108951386789336156u64, "k_strata_kernel_aggregates_run_aae142fb_u_keeeac694", k_strata_kernel_aggregates_run_aae142fb_u_keeeac694__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kf850e0b5__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kf850e0b5() -> Tstd_Option_ac72a09a { __nm_konst(7235244256774032553u64, "k_strata_kernel_aggregates_run_aae142fb_u_kf850e0b5", k_strata_kernel_aggregates_run_aae142fb_u_kf850e0b5__nm_init) }

fn k_strata_kernel_aggregates_run_aae142fb_u_kfb6cd4fd__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_kfb6cd4fd() -> Tstd_Option_6699705b { __nm_konst(5647457403727036207u64, "k_strata_kernel_aggregates_run_aae142fb_u_kfb6cd4fd", k_strata_kernel_aggregates_run_aae142fb_u_kfb6cd4fd__nm_init) }

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_253(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Ordering { k_strata_kernel_aggregates_run_aae142fb_u_l_254(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_aggregates_run_aae142fb_u_l_254(mut cp_255: Tstrata_types_Record, mut a0: Tstrata_types_Record) -> Tstd_Ordering {
return k_strata_types_RecordId_cmp_56318dd7_u(cp_255.f_0, a0.f_0);
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Big, mut a2: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>, mut a3: Tstd_Map_a09e0c29, mut a4: Tstrata_types_AggregateDef, mut a5: Tstrata_types_QueryDef, mut a6: Tstd_Set_a4e5261e, mut a7: Tstd_Map_7ba94ddd, mut a8: Tstrata_types_Timestamp, mut a9: Tstrata_types_Principal, mut a10: Tstrata_types_QueryId, mut a11: Tstrata_types_TenantSchema, mut a12: Tstrata_kernel_rules_Lookup, mut a13: Tstrata_types_TenantState, mut a14: Tstrata_types_AggregateRequest, mut a15: Big, mut a16: Arc<Vec<Tstrata_types_Record>>) -> Tstrata_types_Result_3a3c1d24 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_10: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_11: u8 = 0u8;
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_17: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_20: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_21: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_22: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_23: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_24: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_25: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut v_29: u8 = 0u8;
let mut t_30: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_33: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_36: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_37: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_39: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut r_46: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_48: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_49: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut r_52: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_55: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_56: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_57: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_58: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_59: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_60: u8 = 0u8;
let mut t_64: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_65: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_66: u8 = 0u8;
let mut v_67: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_68: u8 = 0u8;
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_72: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_73: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_74: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_75: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_76: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_77: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_78: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_79: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut t_80: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut v_84: u8 = 0u8;
let mut t_85: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_86: u8 = 0u8;
let mut v_87: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_88: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_91: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_92: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_94: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_95: u8 = 0u8;
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut r_101: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_102: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_103: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_104: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut r_107: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut r_110: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_111: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_112: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut v_115: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_116: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_117: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_118: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_119: Big = Big::default();
let mut t_120: Big = Big::default();
let mut r_121: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_122: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_123: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_124: Big = Big::default();
let mut t_125: u8 = 0u8;
let mut t_126: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_160: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstrata_kernel_aggregates_Row { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row>);
let mut t_161: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_162: u64 = 0u64;
let mut t_163: u64 = 0u64;
let mut x_165: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut v_166: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_167: u8 = 0u8;
let mut v_168: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_169: u8 = 0u8;
let mut t_170: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut v_171: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_173: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_174: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_175: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut x_176: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_177: Big = Big::default();
let mut t_178: Big = Big::default();
let mut t_179: u8 = 0u8;
let mut t_180: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Big = Big::default();
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Big = Big::default();
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_199: Big = Big::default();
let mut t_200: u32 = 0u32;
let mut t_201: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_202: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_203: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_204: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_205: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_206: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_207: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_208: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_209: Tstrata_kernel_aggregates_Row = Tstrata_kernel_aggregates_Row::__nm_zero();
let mut t_210: u64 = 0u64;
let mut t_211: u64 = 0u64;
let mut t_213: Tstd_Map_8da33cbf = Tstd_Map_8da33cbf::__nm_zero();
let mut t_214: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_215: u64 = 0u64;
let mut t_216: u64 = 0u64;
let mut t_218: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_219: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_220: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_221: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_222: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut t_223: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_224: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_225: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_226: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
let mut t_227: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_07de8b64>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_07de8b64>>) -> Tstd_Ordering>>);
let mut t_228: Tstd_Option_6a090b69 = Tstd_Option_6a090b69::__nm_zero();
let mut v_229: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut r_230: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_231: Arc<Vec<Tstrata_kernel_aggregates_Row>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<Tstd_Tuple2_a62a73c8>> = Arc::new(Vec::new());
let mut t_233: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_234: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_235: Tstd_Tuple2_a62a73c8 = Tstd_Tuple2_a62a73c8::__nm_zero();
let mut t_236: u64 = 0u64;
let mut t_237: u64 = 0u64;
let mut v_239: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_240: Tstrata_types_Result_9f885fb7 = Tstrata_types_Result_9f885fb7::__nm_zero();
let mut v_241: Tstd_Tuple2_dc06b7c6 = Tstd_Tuple2_dc06b7c6::__nm_zero();
let mut t_242: Big = Big::default();
let mut t_243: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_244: Big = Big::default();
let mut t_245: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_246: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut t_247: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut v_248: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_249: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_250: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_251: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_252: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut x_253: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_254: Big = Big::default();
let mut t_255: Big = Big::default();
let mut t_256: u8 = 0u8;
let mut t_257: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Big = Big::default();
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Big = Big::default();
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_276: Big = Big::default();
let mut t_277: u32 = 0u32;
let mut t_278: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_279: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_280: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_281: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_282: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_283: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_284: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_285: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_286: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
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
__nm_fail("strata.kernel.aggregates.run/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_3 = a0[__nm_ix(((__nm_btos(a15.clone())) as u64))].clone();
t_4 = k_strata_kernel_read_visible_in_a16c2a52_u(a12.clone(), a9.clone(), x_3.clone(), a8.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_5 = __f0;
if (v_5) != 0 {
{ let __nm_s = a5.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_9 = { let __c0 = x_3.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_10 = k_std_map_entries_53c3aff2(a14.f_3.clone());
t_11 = k_std_array_all_ed145705_u(t_9, t_10);
if (t_11) != 0 {
{ let __nm_s = a9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_12 = __f0.clone();
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_13) != 0 {
t_14 = Big::S(1i64);
t_15 = __nm_badd(a15, t_14);
t_16 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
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
tcp_a15 = t_15;
tcp_a16 = t_16;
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
t_17 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_18 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_19 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_20 = k_std_map_empty_a5915e25();
t_21 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a12.clone())) };
x_22 = Tstrata_kernel_expr_Env { f_0: t_17, f_1: t_18, f_2: t_19, f_3: t_20, f_4: a8.clone(), f_5: a9.clone(), f_6: a6.clone(), f_7: t_21 };
t_23 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc02e4fd4();
t_24 = t_23;
t_26 = 0u64;
t_27 = (a2.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = a2[__nm_ix(t_26)].clone();
{ let __nm_s = t_24.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_29 = __f0.clone();
if (v_29) != 0 {
t_30 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_25.f_1.clone(), x_22.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_31 = __f0;
r_36 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_31)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_32 = __f0;
t_33 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_25.f_1, x_22.clone());
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_35 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k46538e06();
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_34 = __f0;
r_35 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_34)) };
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
r_37 = r_36;
} else {
r_37 = t_24;
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_38 = __f0.clone();
r_39 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_39;
t_26 = (t_26).wrapping_add(1u64);
}
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_40 = __f0;
if (v_40) != 0 {
t_41 = Big::S(1i64);
t_42 = __nm_badd(a15, t_41);
t_43 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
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
tcp_a15 = t_42;
tcp_a16 = t_43;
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
t_44 = Big::S(1i64);
t_45 = __nm_badd(a15, t_44);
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
tcp_a15 = t_45;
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
r_48 = r_46;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_47 = __f0;
r_48 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
r_52 = r_49;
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
r_118 = r_52;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_53 = __f0.clone();
t_54 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_55 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_56 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_57 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a12.clone())) };
x_58 = Tstrata_kernel_expr_Env { f_0: t_54, f_1: t_55, f_2: t_56, f_3: a7.clone(), f_4: a8.clone(), f_5: a9.clone(), f_6: a6.clone(), f_7: t_57 };
t_59 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_53.clone(), x_58.clone());
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_60 = __f0;
if (v_60) != 0 {
t_64 = { let __c0 = x_3.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_61(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_65 = k_std_map_entries_53c3aff2(a14.f_3.clone());
t_66 = k_std_array_all_ed145705_u(t_64, t_65);
if (t_66) != 0 {
{ let __nm_s = a9.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_68 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_68 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_67 = __f0.clone();
r_68 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_68) != 0 {
t_69 = Big::S(1i64);
t_70 = __nm_badd(a15, t_69);
t_71 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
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
tcp_a15 = t_70;
tcp_a16 = t_71;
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
t_72 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_73 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_74 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_3.clone())) };
t_75 = k_std_map_empty_a5915e25();
t_76 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a12.clone())) };
x_77 = Tstrata_kernel_expr_Env { f_0: t_72, f_1: t_73, f_2: t_74, f_3: t_75, f_4: a8.clone(), f_5: a9.clone(), f_6: a6.clone(), f_7: t_76 };
t_78 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc02e4fd4();
t_79 = t_78;
t_81 = 0u64;
t_82 = (a2.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = a2[__nm_ix(t_81)].clone();
{ let __nm_s = t_79.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_84 = __f0.clone();
if (v_84) != 0 {
t_85 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_80.f_1.clone(), x_77.clone());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_86 = __f0;
r_91 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_86)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_87 = __f0;
t_88 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_80.f_1, x_77.clone());
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_90 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k46538e06();
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_89 = __f0;
r_90 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_89)) };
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
r_92 = r_91;
} else {
r_92 = t_79;
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_93 = __f0.clone();
r_94 = t_79;
}
_ => {
__nm_trap();
}
}
}
t_79 = r_94;
t_81 = (t_81).wrapping_add(1u64);
}
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_95 = __f0;
if (v_95) != 0 {
t_96 = Big::S(1i64);
t_97 = __nm_badd(a15, t_96);
t_98 = { let mut __t = a16; let __v = x_3; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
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
tcp_a15 = t_97;
tcp_a16 = t_98;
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
t_99 = Big::S(1i64);
t_100 = __nm_badd(a15, t_99);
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
tcp_a15 = t_100;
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
r_103 = r_101;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_102 = __f0;
r_103 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_103;
}
r_107 = r_104;
} else {
t_105 = Big::S(1i64);
t_106 = __nm_badd(a15, t_105);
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
tcp_a15 = t_106;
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
r_110 = r_107;
} else {
t_108 = Big::S(1i64);
t_109 = __nm_badd(a15, t_108);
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
tcp_a15 = t_109;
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
r_117 = r_110;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_111 = __f0;
t_112 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_53, x_58);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_113 = Big::S(1i64);
t_114 = __nm_badd(a15, t_113);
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
tcp_a15 = t_114;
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
v_115 = __f0;
r_116 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_115)) };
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
r_118 = r_117;
}
_ => {
__nm_trap();
}
}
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
r_123 = r_121;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_122 = __f0;
r_123 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_286 = r_123;
} else {
t_124 = __nm_bofu((((a16.len() as u64)) as u128));
t_125 = __nm_blt(a1.clone(), t_124);
if (t_125) != 0 {
t_126 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k98aece9c();
t_127 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_128 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_ke38c268a();
t_129 = a4.f_0.f_0;
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7f12b3d5();
t_132 = __nm_cat(t_130, &*{t_131});
t_133 = __nm_cat(t_132, &*{a10.f_0});
t_134 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k882b6906();
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = __nm_bdec(a1);
t_137 = __nm_cat(t_135, &*{t_136});
t_138 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k26083b26();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_126, t_127, t_139);
r_285 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_140)) };
} else {
t_160 = { let __c0 = a4.clone(); let __c1 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstrata_kernel_aggregates_Row { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_141(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row>) };
t_161 = Arc::new(Vec::<Tstrata_kernel_aggregates_Row>::new());
t_162 = 0u64;
t_163 = (a16.len() as u64);
'l_L_164: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_162) >= (t_163)) as u8)) != 0 {
break 'l_L_164;
} else {
}
{ let __v = (&*(t_160.clone()))(a16[__nm_ix(t_162)].clone()); __nm_push("strata.kernel.aggregates.run/loop0", &mut t_161, __v); }
t_162 = (t_162).wrapping_add(1u64);
}
x_165 = t_161;
{ let __nm_s = a4.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
{ let __nm_s = a4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_167 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_166 = __f0.clone();
r_167 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_169 = r_167;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_168 = __f0.clone();
r_169 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_169) != 0 {
t_170 = k_strata_kernel_aggregates_finish_c05260f7_u(a4.clone(), x_165);
{ let __nm_s = t_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f885fb7::C0(__f0) => {
v_171 = __f0;
t_172 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc18f9840();
t_173 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_kb4bb6daa();
t_174 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_kb4bb6daa();
t_175 = Tstrata_types_AggregateGroup { f_0: t_173, f_1: t_174, f_2: v_171.f_0, f_3: v_171.f_1 };
x_176 = { let mut __t = t_172; let __v = t_175; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
t_177 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_178 = __nm_bofu((((x_176.len() as u64)) as u128));
t_179 = __nm_blt(t_177, t_178);
if (t_179) != 0 {
t_180 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k98aece9c();
t_181 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_182 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_ke38c268a();
t_183 = a4.f_0.f_0;
t_184 = __nm_cat(t_182, &*{t_183});
t_185 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7f12b3d5();
t_186 = __nm_cat(t_184, &*{t_185});
t_187 = __nm_cat(t_186, &*{a10.f_0});
t_188 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7b972c98();
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = __nm_bofu(((({x_176}.len() as u64)) as u128));
t_191 = __nm_bdec(t_190);
t_192 = __nm_cat(t_189, &*{t_191});
t_193 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k04d4fcb0();
t_194 = __nm_cat(t_192, &*{t_193});
t_195 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_196 = __nm_bdec(t_195);
t_197 = __nm_cat(t_194, &*{t_196});
t_198 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_180, t_181, t_197);
r_204 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_198)) };
} else {
t_199 = __nm_bofu(((({a16}.len() as u64)) as u128));
if (((__nm_blt(t_199.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_199.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run/loop0", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_200 = ((__nm_btos(t_199)) as u32);
t_201 = k_strata_kernel_aggregates_depends_on_e19dde97_u(a11.clone(), a5, a4.clone());
t_202 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k008d40c4();
t_203 = Tstrata_types_AggregateResult { f_0: a10, f_1: a4.f_0, f_2: x_176, f_3: t_200, f_4: t_201, f_5: a13.f_2, f_6: a11.f_0, f_7: t_202 };
r_204 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_203)) };
}
r_206 = r_204;
}
__nm_Tstrata_types_Result_9f885fb7::C1(__f0) => {
v_205 = __f0;
r_206 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_205)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_206;
} else {
t_207 = k_std_map_empty_c8f857b8();
t_208 = t_207;
t_210 = 0u64;
t_211 = (x_165.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_210) >= (t_211)) as u8)) != 0 {
break 'l_L_212;
} else {
}
t_209 = x_165[__nm_ix(t_210)].clone();
t_213 = t_208;
t_215 = 0u64;
t_216 = (t_209.f_1.len() as u64);
'l_L_217: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_215) >= (t_216)) as u8)) != 0 {
break 'l_L_217;
} else {
}
t_214 = t_209.f_1[__nm_ix(t_215)].clone();
t_218 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_219 = k_std_Tuple2_cmp_0fb8e521(t_218);
t_220 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_221 = (&*(t_219))(t_220);
t_222 = k_std_cmp_array_408a4842(t_221);
t_223 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_224 = k_std_Tuple2_cmp_0fb8e521(t_223);
t_225 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_226 = (&*(t_224))(t_225);
t_227 = k_std_cmp_array_408a4842(t_226);
t_228 = k_std_map_get_3eba894e_u(t_227, t_213.clone(), t_214.clone());
{ let __nm_s = t_228;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6a090b69::C0 => {
r_230 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_kfbe74bcf();
}
__nm_Tstd_Option_6a090b69::C1(__f0) => {
v_229 = __f0;
r_230 = v_229;
}
_ => {
__nm_trap();
}
}
}
t_231 = { let mut __t = r_230; let __v = t_209.clone(); __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
t_213 = k_std_map_insert_254e1cdc_u(t_222, t_213, t_214, t_231);
t_215 = (t_215).wrapping_add(1u64);
}
t_208 = t_213;
t_210 = (t_210).wrapping_add(1u64);
}
t_232 = k_std_map_entries_d69e4caf(t_208);
t_233 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_kcf486b10();
t_234 = t_233;
t_236 = 0u64;
t_237 = (t_232.len() as u64);
'l_L_238: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_236) >= (t_237)) as u8)) != 0 {
break 'l_L_238;
} else {
}
t_235 = t_232[__nm_ix(t_236)].clone();
{ let __nm_s = t_234.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_239 = __f0.clone();
t_240 = k_strata_kernel_aggregates_finish_c05260f7_u(a4.clone(), t_235.f_1);
{ let __nm_s = t_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f885fb7::C0(__f0) => {
v_241 = __f0;
t_242 = Big::S(0i64);
t_243 = k_strata_kernel_aggregates_group_value_2dc3309f_u(t_235.f_0.clone(), t_242);
t_244 = Big::S(1i64);
t_245 = k_strata_kernel_aggregates_group_value_2dc3309f_u(t_235.f_0, t_244);
t_246 = Tstrata_types_AggregateGroup { f_0: t_243, f_1: t_245, f_2: v_241.f_0, f_3: v_241.f_1 };
t_247 = { let mut __t = v_239; let __v = t_246; __nm_push("strata.kernel.aggregates.run/loop0", &mut __t, __v); __t };
r_249 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_247)) };
}
__nm_Tstrata_types_Result_9f885fb7::C1(__f0) => {
v_248 = __f0;
r_249 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_248)) };
}
_ => {
__nm_trap();
}
}
}
r_251 = r_249;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_250 = __f0.clone();
r_251 = t_234;
}
_ => {
__nm_trap();
}
}
}
t_234 = r_251;
t_236 = (t_236).wrapping_add(1u64);
}
{ let __nm_s = t_234;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_252 = __f0;
x_253 = v_252;
t_254 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_255 = __nm_bofu((((x_253.len() as u64)) as u128));
t_256 = __nm_blt(t_254, t_255);
if (t_256) != 0 {
t_257 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k98aece9c();
t_258 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_259 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_ke38c268a();
t_260 = a4.f_0.f_0;
t_261 = __nm_cat(t_259, &*{t_260});
t_262 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7f12b3d5();
t_263 = __nm_cat(t_261, &*{t_262});
t_264 = __nm_cat(t_263, &*{a10.f_0});
t_265 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7b972c98();
t_266 = __nm_cat(t_264, &*{t_265});
t_267 = __nm_bofu(((({x_253}.len() as u64)) as u128));
t_268 = __nm_bdec(t_267);
t_269 = __nm_cat(t_266, &*{t_268});
t_270 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k04d4fcb0();
t_271 = __nm_cat(t_269, &*{t_270});
t_272 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_273 = __nm_bdec(t_272);
t_274 = __nm_cat(t_271, &*{t_273});
t_275 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_257, t_258, t_274);
r_281 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_275)) };
} else {
t_276 = __nm_bofu(((({a16}.len() as u64)) as u128));
if (((__nm_blt(t_276.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_276.clone())))) != 0 {
__nm_fail("strata.kernel.aggregates.run/loop0", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_277 = ((__nm_btos(t_276)) as u32);
t_278 = k_strata_kernel_aggregates_depends_on_e19dde97_u(a11.clone(), a5, a4.clone());
t_279 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k008d40c4();
t_280 = Tstrata_types_AggregateResult { f_0: a10, f_1: a4.f_0, f_2: x_253, f_3: t_277, f_4: t_278, f_5: a13.f_2, f_6: a11.f_0, f_7: t_279 };
r_281 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_280)) };
}
r_283 = r_281;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_282 = __f0;
r_283 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_282)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_283;
}
r_285 = r_284;
}
r_286 = r_285;
}
return r_286;
}
}

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k008d40c4__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k008d40c4() -> Tstd_Option_eb5e3c8e { __nm_konst(17380302530909578239u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k008d40c4", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k008d40c4__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k04d4fcb0__nm_init() -> Arc<String> {
return Arc::new(String::from(" groups, more than the maximum of "));
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k04d4fcb0() -> Arc<String> { __nm_konst(354375219615977413u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k04d4fcb0", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k04d4fcb0__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k26083b26__nm_init() -> Arc<String> {
return Arc::new(String::from(" records"));
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k26083b26() -> Arc<String> { __nm_konst(2972658019344601468u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k26083b26", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k26083b26__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k46538e06__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k46538e06() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(3203295520968132695u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k46538e06", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k46538e06__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7b972c98__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7b972c98() -> Arc<String> { __nm_konst(14556476220268182138u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7b972c98", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7b972c98__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7db64789__nm_init() -> Tstd_Tuple2_07de8b64 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstd_Tuple2_07de8b64 { f_0: 1u8, f_1: t_0 };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7db64789() -> Tstd_Tuple2_07de8b64 { __nm_konst(2747941655887507127u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7db64789", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7db64789__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7f12b3d5__nm_init() -> Arc<String> {
return Arc::new(String::from(" of query "));
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7f12b3d5() -> Arc<String> { __nm_konst(3799825729697549479u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7f12b3d5", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7f12b3d5__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k882b6906__nm_init() -> Arc<String> {
return Arc::new(String::from(" would examine more than its scan bound of "));
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k882b6906() -> Arc<String> { __nm_konst(1097252507889426598u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k882b6906", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k882b6906__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k98aece9c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_k98aece9c() -> Tstrata_types_ErrorKind { __nm_konst(8203958082793704358u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_k98aece9c", k_strata_kernel_aggregates_run_loop0_16b6b066_u_k98aece9c__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kb4bb6daa__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kb4bb6daa() -> Tstd_Option_c822ccc5 { __nm_konst(7405146236451841948u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_kb4bb6daa", k_strata_kernel_aggregates_run_loop0_16b6b066_u_kb4bb6daa__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc02e4fd4__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc02e4fd4() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(13636407182626219156u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc02e4fd4", k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc02e4fd4__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc18f9840__nm_init() -> Arc<Vec<Tstrata_types_AggregateGroup>> {
return Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc18f9840() -> Arc<Vec<Tstrata_types_AggregateGroup>> { __nm_konst(15028056431138939111u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc18f9840", k_strata_kernel_aggregates_run_loop0_16b6b066_u_kc18f9840__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kcf486b10__nm_init() -> Tstrata_types_Result_df077c9f {
let mut t_0: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
return Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_0)) };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kcf486b10() -> Tstrata_types_Result_df077c9f { __nm_konst(16868845066107507083u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_kcf486b10", k_strata_kernel_aggregates_run_loop0_16b6b066_u_kcf486b10__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_ke38c268a__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate "));
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_ke38c268a() -> Arc<String> { __nm_konst(2973056476704979599u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_ke38c268a", k_strata_kernel_aggregates_run_loop0_16b6b066_u_ke38c268a__nm_init) }

fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kfbe74bcf__nm_init() -> Arc<Vec<Tstrata_kernel_aggregates_Row>> {
return Arc::new(Vec::<Tstrata_kernel_aggregates_Row>::new());
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_kfbe74bcf() -> Arc<Vec<Tstrata_kernel_aggregates_Row>> { __nm_konst(17066188874926672777u64, "k_strata_kernel_aggregates_run_loop0_16b6b066_u_kfbe74bcf", k_strata_kernel_aggregates_run_loop0_16b6b066_u_kfbe74bcf__nm_init) }

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_141(mut cp_142: Tstrata_types_AggregateDef, mut cp_143: Tstd_Map_a09e0c29, mut a0: Tstrata_types_Record) -> Tstrata_kernel_aggregates_Row {
let mut t_144: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_154: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>);
let mut t_155: Arc<Vec<Arc<Vec<Tstd_Tuple2_07de8b64>>>> = Arc::new(Vec::new());
let mut t_156: u64 = 0u64;
let mut t_157: u64 = 0u64;
let mut t_159: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_144 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a0.clone(), cp_142.clone(), cp_143.clone());
t_154 = { (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Value>>| -> Arc<Vec<Tstd_Tuple2_07de8b64>> { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_145(_a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>>>) };
t_155 = Arc::new(Vec::<Arc<Vec<Tstd_Tuple2_07de8b64>>>::new());
t_156 = 0u64;
t_157 = (t_144.len() as u64);
'l_L_158: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_156) >= (t_157)) as u8)) != 0 {
break 'l_L_158;
} else {
}
{ let __v = (&*(t_154.clone()))(t_144[__nm_ix(t_156)].clone()); __nm_push("strata.kernel.aggregates.run/loop0", &mut t_155, __v); }
t_156 = (t_156).wrapping_add(1u64);
}
t_159 = k_strata_kernel_aggregates_value_in_a4b03f67_u(a0.clone(), cp_142.f_2, cp_143);
return Tstrata_kernel_aggregates_Row { f_0: a0.f_0, f_1: t_155, f_2: t_159 };
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_145(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<Vec<Tstd_Tuple2_07de8b64>> {
let mut t_149: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>);
let mut t_150: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_151: u64 = 0u64;
let mut t_152: u64 = 0u64;
t_149 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_146(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>) };
t_150 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_151 = 0u64;
t_152 = (a0.len() as u64);
'l_L_153: loop {
__nm_tick("strata.kernel.aggregates.run/loop0");
if ((((t_151) >= (t_152)) as u8)) != 0 {
break 'l_L_153;
} else {
}
{ let __v = (&*(t_149.clone()))(a0[__nm_ix(t_151)].clone()); __nm_push("strata.kernel.aggregates.run/loop0", &mut t_150, __v); }
t_151 = (t_151).wrapping_add(1u64);
}
return t_150;
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_146(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_07de8b64 {
let mut t_147: u8 = 0u8;
let mut r_148: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
t_147 = k_strata_kernel_types_Value_is_null_1f043704(a0.clone());
if (t_147) != 0 {
r_148 = k_strata_kernel_aggregates_run_loop0_16b6b066_u_k7db64789();
} else {
r_148 = Tstd_Tuple2_07de8b64 { f_0: 0u8, f_1: a0 };
}
return r_148;
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_6(mut cp_7: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_8 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_7, a0.f_0);
return k_strata_kernel_aggregates_matches_0beed152_u(t_8, a0.f_1);
}

pub fn k_strata_kernel_aggregates_run_loop0_16b6b066_u_l_61(mut cp_62: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_63: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_63 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_62, a0.f_0);
return k_strata_kernel_aggregates_matches_0beed152_u(t_63, a0.f_1);
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstd_Option_414b82b7 {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_5: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_6: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_13: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut r_14: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8, a1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_14 = k_strata_kernel_aggregates_section_aggrega_402e7555_u_kc18fc99f();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_2);
t_4 = k_strata_kernel_aggregates_section_aggrega_402e7555_u_kc18fc99f();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.aggregates.section_aggregate");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_10 = k_strata_types_AggregateId_eq_ff20ac64_u(t_6.f_0.clone(), a2.clone());
if (t_10) != 0 {
r_11 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_6)) };
} else {
r_11 = k_strata_kernel_aggregates_section_aggrega_402e7555_u_kc18fc99f();
}
r_13 = r_11;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_12 = __f0.clone();
r_13 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_13;
t_7 = (t_7).wrapping_add(1u64);
}
r_14 = t_5;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_aggregates_section_aggrega_402e7555_u_kc18fc99f__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_section_aggrega_402e7555_u_kc18fc99f() -> Tstd_Option_414b82b7 { __nm_konst(1529498063052511064u64, "k_strata_kernel_aggregates_section_aggrega_402e7555_u_kc18fc99f", k_strata_kernel_aggregates_section_aggrega_402e7555_u_kc18fc99f__nm_init) }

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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_0 = __f0;
x_1 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, v_0.clone());
t_2 = k_strata_kernel_types_Value_is_null_1f043704(x_1.clone());
if (t_2) != 0 {
r_9 = k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527();
} else {
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_3a4410c1_u(t_3, a2, v_0);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_265ff280::C0 => {
r_8 = k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527();
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_types_FieldType_admits_1f78a871_u(v_5, x_1.clone());
if (t_6) != 0 {
r_7 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(x_1)) };
} else {
r_7 = k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527();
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

fn k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527() -> Tstd_Option_c822ccc5 { __nm_konst(4715634952174060260u64, "k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527", k_strata_kernel_aggregates_value_in_a4b03f67_u_kf30fe527__nm_init) }

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41(mut a0: Tstrata_kernel_approvals_Refusal) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_5: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<String> = Arc::new(String::new());
let mut x_13: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut r_17: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_approvals_Refusal::C0 => {
r_17 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kd545fbdb();
}
__nm_Tstrata_kernel_approvals_Refusal::C1 => {
t_0 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k1aa772c0();
t_1 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
r_17 = __nm_cat(t_0, &*{t_1});
}
__nm_Tstrata_kernel_approvals_Refusal::C2(__f0) => {
v_2 = __f0;
t_3 = k_std_set_elements_7ed4fff1(v_2);
t_4 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_keb4f9ce1();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.approvals.Refusal.describe");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
if (t_5.f_0) != 0 {
r_12 = t_6.f_0;
} else {
t_10 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k7a220c13();
t_11 = __nm_cat(t_5.f_1, &*{t_10});
r_12 = __nm_cat(t_11, &*{t_6.f_0});
}
t_5 = Tstd_Tuple2_18786e56 { f_0: 0u8, f_1: r_12 };
t_7 = (t_7).wrapping_add(1u64);
}
x_13 = t_5;
t_14 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kdc7ce75e();
t_15 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k8d154a92();
t_16 = __nm_cat(x_13.f_1, &*{t_15});
r_17 = __nm_cat(t_14, &*{t_16});
}
__nm_Tstrata_kernel_approvals_Refusal::C3 => {
r_17 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k78f0902a();
}
__nm_Tstrata_kernel_approvals_Refusal::C4 => {
r_17 = k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kf5d75fa4();
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k1aa772c0__nm_init() -> Arc<String> {
return Arc::new(String::from("deciding an approval needs the permission "));
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k1aa772c0() -> Arc<String> { __nm_konst(2115509405677241673u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k1aa772c0", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k1aa772c0__nm_init) }

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k78f0902a__nm_init() -> Arc<String> {
return Arc::new(String::from("the person who started the run may not approve it"));
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k78f0902a() -> Arc<String> { __nm_konst(10467678265073317053u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k78f0902a", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k78f0902a__nm_init) }

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k7a220c13__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k7a220c13() -> Arc<String> { __nm_konst(360724758550230136u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k7a220c13", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k7a220c13__nm_init) }

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k8d154a92__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the caller does not hold"));
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k8d154a92() -> Arc<String> { __nm_konst(15302751069281767641u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k8d154a92", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_k8d154a92__nm_init) }

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kd545fbdb__nm_init() -> Arc<String> {
return Arc::new(String::from("only a signed-in person decides an approval"));
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kd545fbdb() -> Arc<String> { __nm_konst(15867566026439123848u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kd545fbdb", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kd545fbdb__nm_init) }

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kdc7ce75e__nm_init() -> Arc<String> {
return Arc::new(String::from("the policy of this step names the role "));
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kdc7ce75e() -> Arc<String> { __nm_konst(17962649156896298905u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kdc7ce75e", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kdc7ce75e__nm_init) }

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_keb4f9ce1__nm_init() -> Tstd_Tuple2_18786e56 {
return Tstd_Tuple2_18786e56 { f_0: 1u8, f_1: Arc::new(String::new()) };
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_keb4f9ce1() -> Tstd_Tuple2_18786e56 { __nm_konst(2962210174569904129u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_keb4f9ce1", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_keb4f9ce1__nm_init) }

fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kf5d75fa4__nm_init() -> Arc<String> {
return Arc::new(String::from("the deadline of this approval has passed; the step takes its refused branch"));
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kf5d75fa4() -> Arc<String> { __nm_konst(8154852570963262886u64, "k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kf5d75fa4", k_strata_kernel_approvals_Refusal_describe_8cfa3d41_kf5d75fa4__nm_init) }

pub fn k_strata_kernel_approvals_Refusal_forbidde_19864b14(mut a0: Tstrata_kernel_approvals_Refusal) -> u8 {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_1: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_approvals_Refusal::C0 => {
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C1 => {
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C2(__f0) => {
v_0 = __f0;
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C3 => {
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C4 => {
r_1 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(mut a0: u8) -> Arc<String> {
return k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363_kd847fe1e();
}

fn k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363_kd847fe1e__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow-approve"));
}

pub fn k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363_kd847fe1e() -> Arc<String> { __nm_konst(4400243611731072721u64, "k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363_kd847fe1e", k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363_kd847fe1e__nm_init) }

pub fn k_strata_kernel_approvals_decide_893f247b_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstd_Option_1e1b3699, mut a4: Tstrata_types_Timestamp, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_13: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_23: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_24: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_25: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_28: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_28 = k_strata_kernel_approvals_decide_893f247b_u_kfe78c0cc();
}
__nm_Tstrata_types_Principal::C1 => {
r_28 = k_strata_kernel_approvals_decide_893f247b_u_kfe78c0cc();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_automation_automation_name_41922c09(v_0.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
x_2 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
x_5 = k_std_set_has_4580e789_u(t_3, x_2.clone(), t_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_7 = k_std_set_inter_a80d9909_u(t_6, x_2, a2.clone());
t_8 = k_std_set_size_906a4d9b(t_7);
t_9 = Big::S(0i64);
x_10 = __nm_beq(t_8, t_9);
t_11 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
t_12 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_11)) };
t_13 = k_std_set_singleton_448112f6(t_12);
t_14 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
r_25 = k_strata_kernel_approvals_decide_893f247b_u_k44483932();
} else {
t_16 = ((x_5) ^ (1u8));
t_17 = ((t_16) & (x_10));
if (t_17) != 0 {
t_18 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C2(a2)) };
r_24 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_18)) };
} else {
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_19 = __f0;
r_20 = k_strata_types_PrincipalId_eq_f32e258b_u(v_19, v_0.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_20) != 0 {
r_23 = k_strata_kernel_approvals_decide_893f247b_u_k320a4ed9();
} else {
t_21 = (((a5.f_0) > (a4.f_0)) as u8);
if (t_21) != 0 {
r_22 = k_strata_kernel_approvals_decide_893f247b_u_kdc9395c0();
} else {
r_22 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C0(v_0)) };
}
r_23 = r_22;
}
r_24 = r_23;
}
r_25 = r_24;
}
r_27 = r_25;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_26 = __f0;
r_27 = k_strata_kernel_approvals_decide_893f247b_u_kfe78c0cc();
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

fn k_strata_kernel_approvals_decide_893f247b_u_k320a4ed9__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C3) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_u_k320a4ed9() -> Tstrata_types_Result_22bac7af { __nm_konst(7133379950158407188u64, "k_strata_kernel_approvals_decide_893f247b_u_k320a4ed9", k_strata_kernel_approvals_decide_893f247b_u_k320a4ed9__nm_init) }

fn k_strata_kernel_approvals_decide_893f247b_u_k44483932__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C1) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_u_k44483932() -> Tstrata_types_Result_22bac7af { __nm_konst(6526340527436329224u64, "k_strata_kernel_approvals_decide_893f247b_u_k44483932", k_strata_kernel_approvals_decide_893f247b_u_k44483932__nm_init) }

fn k_strata_kernel_approvals_decide_893f247b_u_kdc9395c0__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C4) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_u_kdc9395c0() -> Tstrata_types_Result_22bac7af { __nm_konst(14715541366905933652u64, "k_strata_kernel_approvals_decide_893f247b_u_kdc9395c0", k_strata_kernel_approvals_decide_893f247b_u_kdc9395c0__nm_init) }

fn k_strata_kernel_approvals_decide_893f247b_u_kfe78c0cc__nm_init() -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
return Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_u_kfe78c0cc() -> Tstrata_types_Result_22bac7af { __nm_konst(14711977541425518847u64, "k_strata_kernel_approvals_decide_893f247b_u_kfe78c0cc", k_strata_kernel_approvals_decide_893f247b_u_kfe78c0cc__nm_init) }

pub fn k_strata_kernel_approvals_policy_roles_48489d3e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c {
let mut t_0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_2: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_4: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_6d22c7d4_u(t_0, a0.f_6, a1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_827ff9e5::C0 => {
r_4 = k_strata_kernel_approvals_policy_roles_48489d3e_u_k49bbb52e();
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_2 = __f0;
t_3 = k_std_set_singleton_da42c43d(v_2.f_1);
r_4 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_kernel_approvals_policy_roles_48489d3e_u_k49bbb52e__nm_init() -> Tstd_Option_c3522f9c {
return Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e_u_k49bbb52e() -> Tstd_Option_c3522f9c { __nm_konst(6008680317027873396u64, "k_strata_kernel_approvals_policy_roles_48489d3e_u_k49bbb52e", k_strata_kernel_approvals_policy_roles_48489d3e_u_k49bbb52e__nm_init) }

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(mut a0: u8) -> Arc<String> {
return k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a();
}

fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a__nm_init() -> Arc<String> {
return Arc::new(String::from("automations-define"));
}

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a() -> Arc<String> { __nm_konst(16981122184715316551u64, "k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a", k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a__nm_init) }

pub fn k_strata_kernel_definitions_all_steps_a0492d2e(mut a0: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Arc<String> = Arc::new(String::new());
let mut v_41: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.all_steps");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = { let mut __t = t_1; let __v = t_2.clone(); __nm_push("strata.kernel.definitions.all_steps", &mut __t, __v); __t };
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
v_21 = __f4;
v_22 = __f5;
v_23 = __f6;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
v_27 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_28 = __f0;
v_29 = __f1;
v_30 = __f2;
v_31 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_32 = __f0;
v_33 = __f1;
v_34 = __f2;
v_35 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
v_39 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
v_43 = __f3;
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(v_42);
t_45 = k_strata_kernel_definitions_all_steps_a0492d2e(v_43);
r_50 = k_std_array_concat_3be11c0c_u(t_44, t_45);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
v_49 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
_ => {
__nm_trap();
}
}
}
t_1 = k_std_array_concat_3be11c0c_u(t_6, r_50);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}

pub fn k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664() -> Arc<Vec<Tstrata_types_TenantOperationStep>> { __nm_konst(17796435727545739645u64, "k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664", k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664__nm_init) }

pub fn k_strata_kernel_definitions_uniques_78652d1e(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Tstrata_types_UniqueDef>> {
let mut v_0: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
r_1 = k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_1c697a39(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b__nm_init() -> Arc<Vec<Tstrata_types_UniqueDef>> {
return Arc::new(Vec::<Tstrata_types_UniqueDef>::new());
}

pub fn k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b() -> Arc<Vec<Tstrata_types_UniqueDef>> { __nm_konst(1983791465892162417u64, "k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b", k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b__nm_init) }

pub fn k_strata_kernel_erasure_BATCH_746b2774(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_erasure_declared_c3d6dc98(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_erasure_Declared>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_8: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_9: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_10: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_11: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_12: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut v_16: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_19: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut v_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut r_28: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_29: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_30: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_31: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut x_32: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_42: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.erasure.declared");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_8 = k_std_set_empty_2e508217();
t_9 = k_std_set_empty_2e508217();
t_10 = Tstd_Tuple3_bf0e2766 { f_0: t_8, f_1: t_9, f_2: 0u8 };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_7.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.erasure.declared");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_7[__nm_ix(t_13)].clone();
{ let __nm_s = t_12.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_31 = t_11;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_16 = __f0;
{ let __nm_s = v_16.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_30 = Tstd_Tuple3_bf0e2766 { f_0: t_11.f_0, f_1: t_11.f_1, f_2: 1u8 };
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_57f6cd71_u(t_18, t_3.f_2.clone(), v_17.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = k_std_set_insert_7629e770_u(t_20, t_11.f_1, v_17);
r_29 = Tstd_Tuple3_bf0e2766 { f_0: t_11.f_0, f_1: t_21, f_2: t_11.f_2 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_erasure_holds_text_e9830d6b(v_22.f_2);
if (t_23) != 0 {
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_25 = k_std_set_insert_7629e770_u(t_24, t_11.f_0, v_17);
r_28 = Tstd_Tuple3_bf0e2766 { f_0: t_25, f_1: t_11.f_1, f_2: t_11.f_2 };
} else {
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = k_std_set_insert_7629e770_u(t_26, t_11.f_1, v_17);
r_28 = Tstd_Tuple3_bf0e2766 { f_0: t_11.f_0, f_1: t_27, f_2: t_11.f_2 };
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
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
t_11 = r_31;
t_13 = (t_13).wrapping_add(1u64);
}
x_32 = t_11;
t_33 = Big::S(0i64);
t_34 = k_std_set_size_ba4be943(x_32.f_0.clone());
t_35 = __nm_blt(t_33, t_34);
t_36 = Big::S(0i64);
t_37 = k_std_set_size_ba4be943(x_32.f_1.clone());
t_38 = __nm_blt(t_36, t_37);
t_39 = ((t_35) | (t_38));
t_40 = ((x_32.f_2.clone()) | (t_39));
if (t_40) != 0 {
t_41 = Tstrata_kernel_erasure_Declared { f_0: t_3, f_1: x_32.f_0, f_2: x_32.f_1, f_3: x_32.f_2 };
r_42 = { let mut __t = t_2; let __v = t_41; __nm_push("strata.kernel.erasure.declared", &mut __t, __v); __t };
} else {
r_42 = t_2;
}
t_2 = r_42;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80__nm_init() -> Arc<Vec<Tstrata_kernel_erasure_Declared>> {
return Arc::new(Vec::<Tstrata_kernel_erasure_Declared>::new());
}

pub fn k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80() -> Arc<Vec<Tstrata_kernel_erasure_Declared>> { __nm_konst(16690811455094126385u64, "k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80", k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80__nm_init) }

pub fn k_strata_kernel_erasure_holds_text_e9830d6b(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_erasure_needs_89af55e5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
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
let mut t_42: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_46: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_47: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_51: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_52: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_59: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_60: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_61: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_63: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_64: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_65: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_66: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_67: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_71: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_72: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut t_77: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_80: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_84: u8 = 0u8;
let mut r_85: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_86: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_87: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_88: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_89: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut t_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_100: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_101: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_102: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_103: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_104: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_105: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_106: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_107: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_108: u64 = 0u64;
let mut v_109: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_110: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_111: Arc<String> = Arc::new(String::new());
let mut v_112: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_113: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_114: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_115: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_117: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_120: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_122: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_123: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_124: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_125: u64 = 0u64;
let mut v_126: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_127: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_128: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_130: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
v_33 = __f3;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
v_41 = __f4;
t_42 = k_strata_kernel_erasure_declared_c3d6dc98(a0.clone());
t_43 = k_strata_kernel_erasure_scan_from_40f6aad5_u(t_42, v_38.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
t_44 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_45 = k_std_set_empty_e303dcfe();
t_46 = t_45;
t_48 = 0u64;
t_49 = (t_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = t_44[__nm_ix(t_48)].clone();
t_51 = k_std_set_elements_78e553b6(t_47.f_1);
t_52 = t_46;
t_54 = 0u64;
t_55 = (t_51.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_58 = t_47.f_0.f_0.clone();
t_59 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_37.f_0.clone())) };
t_60 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_58, t_53, t_59)) };
t_52 = k_std_set_insert_cc1161f9_u(t_57, t_52, t_60);
t_54 = (t_54).wrapping_add(1u64);
}
t_46 = t_52;
t_48 = (t_48).wrapping_add(1u64);
}
r_103 = t_46;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_erasure_declared_c3d6dc98(a0.clone());
t_63 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_erasure_declared_c3d6dc98(a0);
t_65 = k_std_set_empty_e303dcfe();
t_66 = t_65;
t_68 = 0u64;
t_69 = (t_64.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_64[__nm_ix(t_68)].clone();
t_71 = k_std_set_elements_78e553b6(t_67.f_1);
t_72 = t_66;
t_74 = 0u64;
t_75 = (t_71.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
t_73 = t_71[__nm_ix(t_74)].clone();
t_77 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_78 = t_67.f_0.f_0.clone();
t_79 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_37.f_0.clone())) };
t_80 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_78, t_73, t_79)) };
t_72 = k_std_set_insert_cc1161f9_u(t_77, t_72, t_80);
t_74 = (t_74).wrapping_add(1u64);
}
t_66 = t_72;
t_68 = (t_68).wrapping_add(1u64);
}
t_81 = v_61.f_0.f_0.clone();
{ let __nm_s = v_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_82 = __f0;
t_83 = v_61.f_0.f_0.clone();
r_84 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_82, t_83);
}
_ => {
__nm_trap();
}
}
}
if (r_84) != 0 {
r_85 = v_39;
} else {
r_85 = k_strata_kernel_erasure_needs_89af55e5_u_k37c5ecb0();
}
t_86 = k_strata_kernel_erasure_page_need_035fb04c_u(t_81, r_85);
t_87 = k_std_set_insert_cc1161f9_u(t_63, t_66, t_86);
t_88 = t_87;
t_90 = 0u64;
t_91 = (t_62.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.erasure.needs");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = t_62[__nm_ix(t_90)].clone();
t_93 = t_89.f_0.f_0.clone();
t_94 = v_61.f_0.f_0.clone();
t_95 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_93, t_94);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_96 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_96 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_97 = ((t_89.f_3) & (r_96));
if (t_97) != 0 {
t_98 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_99 = t_89.f_0.f_0;
t_100 = k_strata_kernel_erasure_needs_89af55e5_u_k37c5ecb0();
t_101 = k_strata_kernel_erasure_page_need_035fb04c_u(t_99, t_100);
r_102 = k_std_set_insert_cc1161f9_u(t_98, t_88, t_101);
} else {
r_102 = t_88;
}
t_88 = r_102;
t_90 = (t_90).wrapping_add(1u64);
}
r_103 = t_88;
}
_ => {
__nm_trap();
}
}
}
r_130 = k_std_set_elements_51b64cf8(r_103);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_104 = __f0;
v_105 = __f1;
v_106 = __f2;
v_107 = __f3;
v_108 = __f4;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_112 = __f0;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_113 = __f0;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_114 = __f0;
v_115 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_116 = __f0;
v_117 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_118 = __f0;
v_119 = __f1;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_120 = __f0;
v_121 = __f1;
v_122 = __f2;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_123 = __f0;
v_124 = __f1;
v_125 = __f2;
v_126 = __f3;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_127 = __f0;
v_128 = __f1;
v_129 = __f2;
r_130 = k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e();
}
_ => {
__nm_trap();
}
}
}
return r_130;
}

fn k_strata_kernel_erasure_needs_89af55e5_u_k37c5ecb0__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_erasure_needs_89af55e5_u_k37c5ecb0() -> Tstd_Option_9c2dd50d { __nm_konst(4059297952098957630u64, "k_strata_kernel_erasure_needs_89af55e5_u_k37c5ecb0", k_strata_kernel_erasure_needs_89af55e5_u_k37c5ecb0__nm_init) }

fn k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(14247419100853199125u64, "k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e", k_strata_kernel_erasure_needs_89af55e5_u_kbaac206e__nm_init) }

pub fn k_strata_kernel_erasure_page_need_035fb04c_u(mut a0: Tstrata_types_ObjectTypeId, mut a1: Tstd_Option_9c2dd50d) -> Tstrata_types_StateNeed {
let mut t_0: Big = Big::default();
let mut t_1: u32 = 0u32;
t_0 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.page_need", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as u32);
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a0, a1, t_1)) };
}

pub fn k_strata_kernel_erasure_scan_from_40f6aad5_u(mut a0: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut a1: Tstd_Option_e247e6e2) -> Tstd_Option_98a2e51a {
let mut t_0: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_1: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_2: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_13: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_14: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
t_0 = k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.erasure.scan_from");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_10 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_6 = __f0.clone();
t_7 = t_2.f_0.f_0.clone();
t_8 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_7, v_6);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_9 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_9 = 1u8;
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
t_11 = ((t_2.f_3.clone()) & (r_10));
if (t_11) != 0 {
r_12 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_2)) };
} else {
r_12 = k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a();
}
r_14 = r_12;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_13 = __f0.clone();
r_14 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_14;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a__nm_init() -> Tstd_Option_98a2e51a {
return Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}

pub fn k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a() -> Tstd_Option_98a2e51a { __nm_konst(10137200896220576971u64, "k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a", k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a__nm_init) }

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

pub fn k_strata_kernel_expr_attribute_c35d369f_u(mut a0: Tstd_Option_f8e46209, mut a1: Arc<String>) -> Tstrata_types_Result_862bda5f {
let mut v_0: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_1: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u32 = 0u32;
let mut t_10: u8 = 0u8;
let mut t_18: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut x_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_27: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_29: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut r_30: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_30 = k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_expr_system_attribute_0b598687_u(v_0.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
t_2 = k_std_str_char_len_96e96389(a1.clone());
t_3 = Big::S(1i64);
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
r_21 = 0u8;
} else {
t_5 = Big::S(64i64);
t_6 = k_std_str_char_len_96e96389(a1.clone());
t_7 = __nm_blt(t_5, t_6);
if (t_7) != 0 {
r_20 = 0u8;
} else {
t_8 = Big::S(0i64);
t_9 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_8);
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(t_9);
if (t_10) != 0 {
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
x_22 = Tstrata_types_FieldId { f_0: a1 };
t_23 = k_strata_kernel_state_Record_get_4ef205d7_u(v_0, x_22);
r_27 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_23)) };
} else {
t_24 = k_strata_kernel_expr_attribute_c35d369f_u_k9b4d8ff9();
t_25 = __nm_cat(t_24, &*{a1});
t_26 = Tstrata_types_EvalError { f_0: t_25 };
r_27 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C1(t_26)) };
}
r_29 = r_27;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_28 = __f0;
r_29 = Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

fn k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a__nm_init() -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstrata_types_Result_862bda5f { v: Arc::new(__nm_Tstrata_types_Result_862bda5f::C0(t_0)) };
}

pub fn k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a() -> Tstrata_types_Result_862bda5f { __nm_konst(9524398445748985286u64, "k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a", k_strata_kernel_expr_attribute_c35d369f_u_k6dcdca7a__nm_init) }

fn k_strata_kernel_expr_attribute_c35d369f_u_k9b4d8ff9__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown attribute "));
}

pub fn k_strata_kernel_expr_attribute_c35d369f_u_k9b4d8ff9() -> Arc<String> { __nm_konst(2613105001087003890u64, "k_strata_kernel_expr_attribute_c35d369f_u_k9b4d8ff9", k_strata_kernel_expr_attribute_c35d369f_u_k9b4d8ff9__nm_init) }

pub fn k_strata_kernel_expr_attribute_c35d369f_u_l_11(mut a0: u32) -> u8 {
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
t_12 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_12) != 0 {
r_17 = 1u8;
} else {
t_13 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_13) != 0 {
r_16 = 1u8;
} else {
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(95i64);
r_16 = __nm_beq(t_14, t_15);
}
r_17 = r_16;
}
return r_17;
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

pub fn k_strata_kernel_expr_holds_7b3c8b1f_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_f9bc265d {
let mut t_0: Tstrata_kernel_expr_Scopes = Tstrata_kernel_expr_Scopes::__nm_zero();
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env = Tstrata_kernel_model_core_tenant_rule_language_Env::__nm_zero();
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_3c0714c0_u(a0, t_1);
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

pub fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(mut a0: u8) -> Arc<String> {
return k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da();
}

fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da__nm_init() -> Arc<String> {
return Arc::new(String::from("holds-define"));
}

pub fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da() -> Arc<String> { __nm_konst(16367758162981540371u64, "k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da", k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da__nm_init) }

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

pub fn k_strata_kernel_holds_needs_of_f44f386c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_HeldOperationId) -> Tstd_Option_2fb2b9a5 {
let mut v_0: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut v_3: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_4: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_5: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut r_6: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
{ let __nm_s = a0.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_6 = k_strata_kernel_holds_needs_of_f44f386c_u_k30894d9a();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_6b3d96d6_u(t_1, v_0, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e85340a8::C0 => {
r_5 = k_strata_kernel_holds_needs_of_f44f386c_u_k30894d9a();
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_holds_intent_of_c57e0e9d(v_3.f_3);
r_5 = Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C1(t_4)) };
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

fn k_strata_kernel_holds_needs_of_f44f386c_u_k30894d9a__nm_init() -> Tstd_Option_2fb2b9a5 {
return Tstd_Option_2fb2b9a5 { v: Arc::new(__nm_Tstd_Option_2fb2b9a5::C0) };
}

pub fn k_strata_kernel_holds_needs_of_f44f386c_u_k30894d9a() -> Tstd_Option_2fb2b9a5 { __nm_konst(6978030558048567443u64, "k_strata_kernel_holds_needs_of_f44f386c_u_k30894d9a", k_strata_kernel_holds_needs_of_f44f386c_u_k30894d9a__nm_init) }

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6();
}

fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-configure"));
}

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6() -> Arc<String> { __nm_konst(14546861581064197527u64, "k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6", k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init) }

pub fn k_strata_kernel_ledger_account_id_baae09fe_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> Tstrata_types_LedgerAccountId {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>);
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstd_Tuple5_5f6c2af9 = Tstd_Tuple5_5f6c2af9::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut x_10: Arc<String> = Arc::new(String::new());
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut x_13: u8 = 0u8;
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut r_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<String> = Arc::new(String::new());
let mut r_31: Arc<String> = Arc::new(String::new());
let mut x_32: Arc<String> = Arc::new(String::new());
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u64 = 0u64;
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u64 = 0u64;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u64 = 0u64;
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u64 = 0u64;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u64 = 0u64;
let mut t_71: Arc<String> = Arc::new(String::new());
let mut x_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantId_1c4d85bb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerOwner_9fcaea3f(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnit_249374ef(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_5 = k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104();
t_6 = Tstd_Tuple5_5f6c2af9 { f_0: t_5, f_1: a0, f_2: a1, f_3: a2, f_4: a3 };
t_7 = k_strata_kernel_json_tuple5_781b5de1_u(t_0, t_1, t_2, t_3, t_4, t_6);
x_8 = k_strata_kernel_canon_hash_of_d98d0076(t_7);
t_9 = Big::S(32i64);
x_10 = k_std_str_prefix_chars_8554a0ae_u(x_8, t_9);
t_11 = Big::S(16i64);
t_12 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_13 = __nm_sbat(&*{x_10.clone()}, ((__nm_btos(t_11)) as u64));
x_14 = __nm_bofu(((x_13) as u128));
t_15 = Big::S(57i64);
t_16 = __nm_ble(x_14.clone(), t_15);
if (t_16) != 0 {
t_17 = Big::S(48i64);
r_19 = __nm_bsub(x_14, t_17);
} else {
t_18 = Big::S(87i64);
r_19 = __nm_bsub(x_14, t_18);
}
x_20 = r_19;
t_21 = Big::S(4i64);
x_22 = k_std_int_rem_euclid_cb15806e_u(x_20, t_21);
t_23 = Big::S(0i64);
t_24 = __nm_beq(x_22.clone(), t_23);
if (t_24) != 0 {
r_31 = k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d();
} else {
t_25 = Big::S(1i64);
t_26 = __nm_beq(x_22.clone(), t_25);
if (t_26) != 0 {
r_30 = k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018();
} else {
t_27 = Big::S(2i64);
t_28 = __nm_beq(x_22, t_27);
if (t_28) != 0 {
r_29 = k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9();
} else {
r_29 = k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204();
}
r_30 = r_29;
}
r_31 = r_30;
}
x_32 = r_31;
t_33 = Big::S(0i64);
t_34 = Big::S(8i64);
t_35 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), Big::S(0i64))) | (((__nm_blt(t_35.clone(), t_33.clone())) | (__nm_blt(__nm_bsub(t_35.clone(), t_33.clone()), t_34.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_36 = (((__nm_btos(t_33.clone())) as u64)).wrapping_add(((__nm_btos(t_34.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_33.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_36)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_37 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_33)) as u64), ((__nm_btos(t_34)) as u64));
t_38 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = Big::S(8i64);
t_41 = Big::S(4i64);
t_42 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (((__nm_blt(t_41.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), t_40.clone())) | (__nm_blt(__nm_bsub(t_42.clone(), t_40.clone()), t_41.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_43 = (((__nm_btos(t_40.clone())) as u64)).wrapping_add(((__nm_btos(t_41.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_40.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_43)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_44 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_40)) as u64), ((__nm_btos(t_41)) as u64));
t_45 = __nm_cat(t_39, &*{t_44});
t_46 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d();
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = Big::S(13i64);
t_51 = Big::S(3i64);
t_52 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_50.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_50.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_53 = (((__nm_btos(t_50.clone())) as u64)).wrapping_add(((__nm_btos(t_51.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_50.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_53)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_54 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_50)) as u64), ((__nm_btos(t_51)) as u64));
t_55 = __nm_cat(t_49, &*{t_54});
t_56 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = __nm_cat(t_57, &*{x_32});
t_59 = Big::S(17i64);
t_60 = Big::S(3i64);
t_61 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), t_59.clone())) | (__nm_blt(__nm_bsub(t_61.clone(), t_59.clone()), t_60.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_62 = (((__nm_btos(t_59.clone())) as u64)).wrapping_add(((__nm_btos(t_60.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_59.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_62)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_63 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_59)) as u64), ((__nm_btos(t_60)) as u64));
t_64 = __nm_cat(t_58, &*{t_63});
t_65 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = Big::S(20i64);
t_68 = Big::S(12i64);
t_69 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), Big::S(0i64))) | (((__nm_blt(t_69.clone(), t_67.clone())) | (__nm_blt(__nm_bsub(t_69.clone(), t_67.clone()), t_68.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_70 = (((__nm_btos(t_67.clone())) as u64)).wrapping_add(((__nm_btos(t_68.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_67.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_70)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_71 = __nm_sslice(&*{x_10}, ((__nm_btos(t_67)) as u64), ((__nm_btos(t_68)) as u64));
x_72 = __nm_cat(t_66, &*{t_71});
t_73 = Tstrata_types_Uuid { f_0: x_72 };
return Tstrata_types_LedgerAccountId { f_0: t_73 };
}

fn k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a() -> Arc<String> { __nm_konst(15320625359202745254u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a", k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204__nm_init() -> Arc<String> {
return Arc::new(String::from("b"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204() -> Arc<String> { __nm_konst(15866882421287162621u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204", k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-ledger-account"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104() -> Arc<String> { __nm_konst(17264777580978080707u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104", k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018__nm_init() -> Arc<String> {
return Arc::new(String::from("9"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018() -> Arc<String> { __nm_konst(10147605756536815511u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018", k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d__nm_init() -> Arc<String> {
return Arc::new(String::from("8"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d() -> Arc<String> { __nm_konst(16000469063227524713u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d", k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9__nm_init() -> Arc<String> {
return Arc::new(String::from("a"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9() -> Arc<String> { __nm_konst(18078350702511583213u64, "k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9", k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k1a1efc4e__nm_init() -> Arc<String> {
return Arc::new(String::from("remove ledger pool "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k1a1efc4e() -> Arc<String> { __nm_konst(5044158492524220493u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k1a1efc4e", k_strata_kernel_ledger_apply_change_83412a87_u_k1a1efc4e__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k2598815d__nm_init() -> Arc<String> {
return Arc::new(String::from("no such limit of ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k2598815d() -> Arc<String> { __nm_konst(9335528536184882347u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k2598815d", k_strata_kernel_ledger_apply_change_83412a87_u_k2598815d__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k378e3b70__nm_init() -> Arc<String> {
return Arc::new(String::from("no ledger pool "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k378e3b70() -> Arc<String> { __nm_konst(9234248904759536888u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k378e3b70", k_strata_kernel_ledger_apply_change_83412a87_u_k378e3b70__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k3f6b9fd2__nm_init() -> Arc<String> {
return Arc::new(String::from("redeclare ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k3f6b9fd2() -> Arc<String> { __nm_konst(4086785097765510022u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k3f6b9fd2", k_strata_kernel_ledger_apply_change_83412a87_u_k3f6b9fd2__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k5f4c17fd__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k5f4c17fd() -> Arc<Vec<Arc<String>>> { __nm_konst(2907161205095177727u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k5f4c17fd", k_strata_kernel_ledger_apply_change_83412a87_u_k5f4c17fd__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k6465c88f__nm_init() -> Arc<String> {
return Arc::new(String::from("declare ledger pool "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k6465c88f() -> Arc<String> { __nm_konst(7388729558430715633u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k6465c88f", k_strata_kernel_ledger_apply_change_83412a87_u_k6465c88f__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k6b89d717__nm_init() -> Arc<String> {
return Arc::new(String::from("redeclare ledger pool "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k6b89d717() -> Arc<String> { __nm_konst(5792897820468854396u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k6b89d717", k_strata_kernel_ledger_apply_change_83412a87_u_k6b89d717__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k731cb0bf__nm_init() -> Arc<String> {
return Arc::new(String::from("remove a limit of one account of ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k731cb0bf() -> Arc<String> { __nm_konst(4613580625505365535u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k731cb0bf", k_strata_kernel_ledger_apply_change_83412a87_u_k731cb0bf__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k8d6144d9__nm_init() -> Arc<String> {
return Arc::new(String::from("set the limits of ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k8d6144d9() -> Arc<String> { __nm_konst(7380225230546119897u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k8d6144d9", k_strata_kernel_ledger_apply_change_83412a87_u_k8d6144d9__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_k95d7909d__nm_init() -> Arc<String> {
return Arc::new(String::from("not a ledger change: "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_k95d7909d() -> Arc<String> { __nm_konst(7333049454089488567u64, "k_strata_kernel_ledger_apply_change_83412a87_u_k95d7909d", k_strata_kernel_ledger_apply_change_83412a87_u_k95d7909d__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_kab6de486__nm_init() -> Arc<String> {
return Arc::new(String::from("declare ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_kab6de486() -> Arc<String> { __nm_konst(4349472555893928768u64, "k_strata_kernel_ledger_apply_change_83412a87_u_kab6de486", k_strata_kernel_ledger_apply_change_83412a87_u_kab6de486__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_kc50e9758__nm_init() -> Arc<String> {
return Arc::new(String::from("remove ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_kc50e9758() -> Arc<String> { __nm_konst(7115881055700707272u64, "k_strata_kernel_ledger_apply_change_83412a87_u_kc50e9758", k_strata_kernel_ledger_apply_change_83412a87_u_kc50e9758__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_kc569e0a4__nm_init() -> Arc<String> {
return Arc::new(String::from("remove a limit of ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_kc569e0a4() -> Arc<String> { __nm_konst(9919061212238605364u64, "k_strata_kernel_ledger_apply_change_83412a87_u_kc569e0a4", k_strata_kernel_ledger_apply_change_83412a87_u_kc569e0a4__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_kda9bf2f5__nm_init() -> Arc<String> {
return Arc::new(String::from("set the limits of one account of ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_kda9bf2f5() -> Arc<String> { __nm_konst(9830345122709016025u64, "k_strata_kernel_ledger_apply_change_83412a87_u_kda9bf2f5", k_strata_kernel_ledger_apply_change_83412a87_u_kda9bf2f5__nm_init) }

fn k_strata_kernel_ledger_apply_change_83412a87_u_kdd6100b3__nm_init() -> Arc<String> {
return Arc::new(String::from("no ledger unit "));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_kdd6100b3() -> Arc<String> { __nm_konst(106697241353578438u64, "k_strata_kernel_ledger_apply_change_83412a87_u_kdd6100b3", k_strata_kernel_ledger_apply_change_83412a87_u_kdd6100b3__nm_init) }

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_l_187(mut cp_188: Tstrata_types_LedgerUnit, mut cp_189: Tstd_Option_fa0a2375, mut cp_190: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_191: u8 = 0u8;
t_191 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_188, cp_189, cp_190);
return ((t_191) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_l_265(mut cp_266: Tstrata_types_LedgerUnit, mut cp_267: Tstd_Option_fa0a2375, mut cp_268: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_269: u8 = 0u8;
t_269 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_266, cp_267, cp_268);
return ((t_269) ^ (1u8));
}

pub fn k_strata_kernel_ledger_declarations_mut_fb42078c(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_LedgerDeclarations {
let mut v_0: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut r_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_1 = k_strata_kernel_ledger_declarations_mut_fb42078c_kbf57e40e();
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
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

fn k_strata_kernel_ledger_declarations_mut_fb42078c_kbf57e40e__nm_init() -> Tstrata_types_LedgerDeclarations {
let mut t_0: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_1: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
t_0 = k_std_map_empty_51f5c724();
t_1 = k_std_map_empty_80467b7b();
t_2 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
return Tstrata_types_LedgerDeclarations { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_ledger_declarations_mut_fb42078c_kbf57e40e() -> Tstrata_types_LedgerDeclarations { __nm_konst(245648431111834618u64, "k_strata_kernel_ledger_declarations_mut_fb42078c_kbf57e40e", k_strata_kernel_ledger_declarations_mut_fb42078c_kbf57e40e__nm_init) }

pub fn k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerDeclarations) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
t_0 = Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C1(a1)) };
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: t_0, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: u32 = 0u32;
let mut t_2: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_3: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_0 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u_k1159229d();
t_1 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
t_2 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C8(a0, a1.f_0, t_1)) };
t_3 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_2)) };
return { let mut __t = t_0; let __v = t_3; __nm_push("strata.kernel.ledger_expiry.needs", &mut __t, __v); __t };
}

fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_u_k1159229d__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_u_k1159229d() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(14527172167446716176u64, "k_strata_kernel_ledger_expiry_needs_eeb9dc85_u_k1159229d", k_strata_kernel_ledger_expiry_needs_eeb9dc85_u_k1159229d__nm_init) }

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerLimit, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_9: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_34: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_36: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Big = Big::default();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Big = Big::default();
let mut t_54: u8 = 0u8;
let mut t_55: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Big = Big::default();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut r_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_68: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_69: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Big = Big::default();
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Big = Big::default();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut r_85: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_89: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_90: i64 = 0i64;
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Big = Big::default();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut r_106: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_108: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_109: i64 = 0i64;
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u8 = 0u8;
let mut t_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Big = Big::default();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut r_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_128: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_129: u64 = 0u64;
let mut r_130: u8 = 0u8;
let mut v_131: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_143: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_144: u8 = 0u8;
let mut v_145: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_146: u8 = 0u8;
let mut v_147: u64 = 0u64;
let mut r_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: u8 = 0u8;
let mut t_151: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut r_157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_159: u8 = 0u8;
let mut r_160: u8 = 0u8;
let mut v_161: u64 = 0u64;
let mut r_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut r_170: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_171: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_0 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_1 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_2 = a1.f_0.f_0.clone();
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = a1.f_0.f_0;
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = { let mut __t = t_0; let __v = t_7; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
r_171 = k_std_array_concat_2da9cacc_u(a2, t_8);
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_11 = k_std_map_has_cccebae6_u(t_10, v_9.f_0, a1.f_0.clone());
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_14 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_15 = a1.f_0.f_0.clone();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = a1.f_0.f_0.clone();
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = { let mut __t = t_13; let __v = t_20; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_21 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_22 = k_std_array_concat_2da9cacc_u(a2, r_21);
{ let __nm_s = a1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
t_23 = k_strata_kernel_ledger_scope_text_dc8db58d(a1.f_6.clone());
t_24 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef();
t_25 = __nm_seq(&*{t_23}, &*{t_24});
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
t_27 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_28 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_29 = a1.f_0.f_0.clone();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d();
t_32 = __nm_cat(t_30, &*{t_31});
r_33 = { let mut __t = t_27; let __v = t_32; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_33 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_49 = r_33;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_34 = __f0;
{ let __nm_s = v_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_35 = __f0;
r_48 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_38 = k_std_map_has_b0354769_u(t_37, v_9.f_1, v_36.clone());
t_39 = ((t_38) ^ (1u8));
if (t_39) != 0 {
t_40 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_41 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_42 = a1.f_0.f_0.clone();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(t_45, &*{v_36.f_0});
r_47 = { let mut __t = t_40; let __v = t_46; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_47 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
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
t_50 = k_std_array_concat_2da9cacc_u(t_22, r_49);
t_51 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_52 = k_strata_kernel_ledger_scope_text_dc8db58d(a1.f_6);
t_53 = __nm_bofu(((__nm_sblen(&*{t_52})) as u128));
t_54 = __nm_blt(t_51, t_53);
if (t_54) != 0 {
t_55 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_56 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_57 = a1.f_0.f_0.clone();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611();
t_65 = __nm_cat(t_63, &*{t_64});
r_66 = { let mut __t = t_55; let __v = t_65; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_66 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_67 = k_std_array_concat_2da9cacc_u(t_50, r_66);
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_87 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_68 = __f0.clone();
{ let __nm_s = a1.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_86 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_69 = __f0.clone();
t_70 = (((v_69.f_0.clone()) < (v_68.f_0.clone())) as u8);
if (t_70) != 0 {
t_71 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_72 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_73 = a1.f_0.f_0.clone();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_bofs(((v_68.f_0) as i128));
t_78 = __nm_bdec(t_77);
t_79 = __nm_cat(t_76, &*{t_78});
t_80 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = __nm_bofs(((v_69.f_0) as i128));
t_83 = __nm_bdec(t_82);
t_84 = __nm_cat(t_81, &*{t_83});
r_85 = { let mut __t = t_71; let __v = t_84; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_85 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_86 = r_85;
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
t_88 = k_std_array_concat_2da9cacc_u(t_67, r_87);
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_107 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_89 = __f0.clone();
t_90 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_91 = __nm_bofs(((t_90) as i128));
t_92 = __nm_bofs(((v_89.f_0.clone()) as i128));
t_93 = k_std_int_abs_033b994f(t_92);
t_94 = __nm_blt(t_91, t_93);
if (t_94) != 0 {
t_95 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_96 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_97 = a1.f_0.f_0.clone();
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c();
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = __nm_bofs(((v_89.f_0) as i128));
t_102 = __nm_bdec(t_101);
t_103 = __nm_cat(t_100, &*{t_102});
t_104 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06();
t_105 = __nm_cat(t_103, &*{t_104});
r_106 = { let mut __t = t_95; let __v = t_105; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_106 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_126 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_110 = __nm_bofs(((t_109) as i128));
t_111 = __nm_bofs(((v_108.f_0.clone()) as i128));
t_112 = k_std_int_abs_033b994f(t_111);
t_113 = __nm_blt(t_110, t_112);
if (t_113) != 0 {
t_114 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_115 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_116 = a1.f_0.f_0.clone();
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_bofs(((v_108.f_0) as i128));
t_121 = __nm_bdec(t_120);
t_122 = __nm_cat(t_119, &*{t_121});
t_123 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06();
t_124 = __nm_cat(t_122, &*{t_123});
r_125 = { let mut __t = t_114; let __v = t_124; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_125 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_126 = r_125;
}
_ => {
__nm_trap();
}
}
}
t_127 = k_std_array_concat_2da9cacc_u(r_107, r_126);
t_128 = k_std_array_concat_2da9cacc_u(t_88, t_127);
{ let __nm_s = a1.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_130 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_129 = __f0.clone();
r_130 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_132 = 0u8;
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_131 = __f0;
r_132 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_133 = k_std_eq_bool_1051e979_u(r_130, r_132);
t_134 = ((t_133) ^ (1u8));
if (t_134) != 0 {
t_135 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_136 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_137 = a1.f_0.f_0.clone();
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7();
t_140 = __nm_cat(t_138, &*{t_139});
r_141 = { let mut __t = t_135; let __v = t_140; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_141 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_142 = k_std_array_concat_2da9cacc_u(t_128, r_141);
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_144 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_143 = __f0;
r_144 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_146 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_145 = __f0;
r_146 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_148 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_147 = __f0.clone();
r_148 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_149 = ((r_146) & (r_148));
t_150 = ((r_144) & (t_149));
if (t_150) != 0 {
t_151 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_152 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_153 = a1.f_0.f_0.clone();
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28();
t_156 = __nm_cat(t_154, &*{t_155});
r_157 = { let mut __t = t_151; let __v = t_156; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_157 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_158 = k_std_array_concat_2da9cacc_u(t_142, r_157);
{ let __nm_s = a1.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_160 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_159 = __f0;
r_160 = v_159;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_162 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_161 = __f0;
r_162 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_163 = ((r_160) & (r_162));
if (t_163) != 0 {
t_164 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_165 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_166 = a1.f_0.f_0;
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4();
t_169 = __nm_cat(t_167, &*{t_168});
r_170 = { let mut __t = t_164; let __v = t_169; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_170 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_171 = k_std_array_concat_2da9cacc_u(t_158, r_170);
}
_ => {
__nm_trap();
}
}
}
return r_171;
}

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06__nm_init() -> Arc<String> {
return Arc::new(String::from(" is outside the range of an amount"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06() -> Arc<String> { __nm_konst(10214970950951384964u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06", k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7__nm_init() -> Arc<String> {
return Arc::new(String::from(": a cap per period needs its period, and a period its cap"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7() -> Arc<String> { __nm_konst(7799200344119036519u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7", k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown ledger unit "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef() -> Arc<String> { __nm_konst(13499409306322731682u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef", k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef() -> Arc<String> { __nm_konst(7544409534597481358u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef", k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611() -> Arc<String> { __nm_konst(2383443044523008255u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611", k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0__nm_init() -> Arc<String> {
return Arc::new(String::from(": a scope is at most "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0() -> Arc<String> { __nm_konst(9056332880715316418u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0", k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830__nm_init() -> Arc<String> {
return Arc::new(String::from(" is above the cap "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830() -> Arc<String> { __nm_konst(9146443709182724408u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830", k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c() -> Arc<String> { __nm_konst(12903551104322025865u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c", k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815() -> Arc<Vec<Arc<String>>> { __nm_konst(14569683324395049798u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815", k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f__nm_init() -> Arc<String> {
return Arc::new(String::from(": the floor "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f() -> Arc<String> { __nm_konst(14301356584349884102u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f", k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a limit of a unit names no scope"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d() -> Arc<String> { __nm_konst(13451586298790139510u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d", k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger limit of "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440() -> Arc<String> { __nm_konst(14632539965995963531u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440", k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4__nm_init() -> Arc<String> {
return Arc::new(String::from(": counts additions only, which needs a cap per period (WG-5598)"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4() -> Arc<String> { __nm_konst(11590377560979070698u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4", k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets no limit"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28() -> Arc<String> { __nm_konst(13705162036145748956u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28", k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown ledger pool "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f() -> Arc<String> { __nm_konst(235794738688871202u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f", k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f__nm_init) }

pub fn k_strata_kernel_ledger_same_limit_6a2fc594_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstd_Option_fa0a2375, mut a3: Arc<String>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>);
let mut t_2: u8 = 0u8;
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_0 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_0, a1);
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { k_strata_types_LedgerOwner_eq_b29c5b6e(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>) };
t_2 = k_std_Option_eq_d797406e_u(t_1, a0.f_1, a2.clone());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0;
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_5 = k_strata_kernel_ledger_scope_text_dc8db58d(a0.f_6);
t_6 = __nm_seq(&*{t_5}, &*{a3});
t_7 = ((r_4) | (t_6));
t_8 = ((t_2) & (t_7));
return ((t_0) & (t_8));
}

pub fn k_strata_kernel_ledger_schema_change_needs_d698a0c7(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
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
let mut t_51: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_52: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_53: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_54: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_55: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_56: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_57: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_58: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_59: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_60: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_61: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_62: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_63: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_66: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_67: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_68: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_69: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: u8 = 0u8;
let mut v_84: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_85: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_86: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_87: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_88: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_89: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_90: Arc<String> = Arc::new(String::new());
let mut v_91: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_92: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_106: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_110: Arc<String> = Arc::new(String::new());
let mut v_111: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut v_113: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_114: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_115: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_116: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_117: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ledger_schema_change_needs_d698a0c7_k8507dc91();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.schema_change_needs");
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
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0;
{ let __nm_s = v_49.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_52 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_50 = __f0;
t_51 = k_strata_kernel_ledger_schema_change_needs_d698a0c7_k2c995b42();
r_52 = { let mut __t = t_1; let __v = t_51; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_52;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_53 = __f0;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_54 = __f0;
t_55 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C4(v_54)) };
t_56 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_55)) };
r_69 = { let mut __t = t_1; let __v = t_56; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_57 = __f0;
t_58 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C5(v_57)) };
t_59 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_58)) };
r_69 = { let mut __t = t_1; let __v = t_59; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_60 = __f0;
v_61 = __f1;
v_62 = __f2;
{ let __nm_s = v_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_68 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_63 = __f0;
t_64 = k_strata_kernel_ledger_scope_text_dc8db58d(v_62);
t_65 = k_strata_kernel_ledger_scope_value_6b18bec3(t_64);
t_66 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_63, v_60, t_65)) };
t_67 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_66)) };
r_68 = { let mut __t = t_1; let __v = t_67; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
r_117 = r_69;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_72 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_73 = __f0;
v_74 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_75 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_76 = __f0;
v_77 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_78 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_79 = __f0;
v_80 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_81 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_82 = __f0;
v_83 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_84 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_85 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_86 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_87 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_88 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_89 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_90 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_91 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_92 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_93 = __f0;
v_94 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_95 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_96 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_97 = __f0;
v_98 = __f1;
v_99 = __f2;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_100 = __f0;
v_101 = __f1;
v_102 = __f2;
v_103 = __f3;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_104 = __f0;
v_105 = __f1;
v_106 = __f2;
v_107 = __f3;
v_108 = __f4;
v_109 = __f5;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_110 = __f0;
v_111 = __f1;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_112 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_113 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_114 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_115 = __f0;
r_117 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_116 = __f0;
r_117 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_117;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_ledger_schema_change_needs_d698a0c7_k2c995b42__nm_init() -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
t_0 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_0)) };
}

pub fn k_strata_kernel_ledger_schema_change_needs_d698a0c7_k2c995b42() -> Tstrata_types_StateNeed { __nm_konst(12770469940012645111u64, "k_strata_kernel_ledger_schema_change_needs_d698a0c7_k2c995b42", k_strata_kernel_ledger_schema_change_needs_d698a0c7_k2c995b42__nm_init) }

fn k_strata_kernel_ledger_schema_change_needs_d698a0c7_k8507dc91__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_ledger_schema_change_needs_d698a0c7_k8507dc91() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(6972624022330436689u64, "k_strata_kernel_ledger_schema_change_needs_d698a0c7_k8507dc91", k_strata_kernel_ledger_schema_change_needs_d698a0c7_k8507dc91__nm_init) }

pub fn k_strata_kernel_ledger_scope_text_dc8db58d(mut a0: Tstd_Option_19a690c6) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0;
r_1 = v_0.f_0;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3() -> Arc<String> { __nm_konst(5805321802052988745u64, "k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3", k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3__nm_init) }

pub fn k_strata_kernel_ledger_scope_value_6b18bec3(mut a0: Arc<String>) -> Tstrata_types_LedgerScope {
return Tstrata_types_LedgerScope { f_0: a0 };
}

pub fn k_strata_kernel_ledger_tidy_0aa49ba2(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_TenantSchema {
let mut v_0: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
{ let __nm_s = a0.f_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_std_map_size_8631b0f4(v_0.f_0);
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
t_4 = k_std_map_size_25989d45(v_0.f_1);
t_5 = Big::S(0i64);
t_6 = __nm_beq(t_4, t_5);
t_7 = __nm_bofu(((({v_0.f_2}.len() as u64)) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
t_10 = ((t_6) & (t_9));
r_11 = ((t_3) & (t_10));
}
_ => {
__nm_trap();
}
}
}
if (r_11) != 0 {
r_12 = k_strata_kernel_ledger_tidy_0aa49ba2_k3f4729d8();
} else {
r_12 = a0.f_15;
}
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: r_12, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

fn k_strata_kernel_ledger_tidy_0aa49ba2_k3f4729d8__nm_init() -> Tstd_Option_65b8b3a0 {
return Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) };
}

pub fn k_strata_kernel_ledger_tidy_0aa49ba2_k3f4729d8() -> Tstd_Option_65b8b3a0 { __nm_konst(6896920311397139926u64, "k_strata_kernel_ledger_tidy_0aa49ba2_k3f4729d8", k_strata_kernel_ledger_tidy_0aa49ba2_k3f4729d8__nm_init) }

pub fn k_strata_kernel_object_meta_object_e137fa90_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_e536e12a {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_5: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_object_meta_object_e137fa90_u_kc717b55e();
t_3 = __nm_cat(t_2, &*{a1.f_0});
r_5 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_3)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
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
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_insert_45005843_u(t_0, a0.f_1, a1, a2);
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: t_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

pub fn k_strata_kernel_object_meta_removal_needs_b74e1e80_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_2: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_0 = k_strata_kernel_object_meta_removals_063464d0(a0);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.removal_needs");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_7 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_2.f_0)) };
t_1 = k_std_set_insert_cc1161f9_u(t_6, t_1, t_7);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_object_meta_removals_063464d0(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstd_Tuple2_168a05a7>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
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
let mut v_50: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: u8 = 0u8;
let mut t_65: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_70: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_71: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_72: Arc<String> = Arc::new(String::new());
let mut v_73: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_74: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_92: Arc<String> = Arc::new(String::new());
let mut v_93: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_96: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_97: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_98: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_99: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_object_meta_removals_063464d0_k9417c913();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.removals");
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
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_50 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_53 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_56 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_59 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_62 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
t_65 = Tstd_Tuple2_168a05a7 { f_0: v_63, f_1: v_64 };
r_99 = { let mut __t = t_1; let __v = t_65; __nm_push("strata.kernel.object_meta.removals", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0;
v_76 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_86 = __f0;
v_87 = __f1;
v_88 = __f2;
v_89 = __f3;
v_90 = __f4;
v_91 = __f5;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_94 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_95 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_96 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_97 = __f0;
r_99 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_98 = __f0;
r_99 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_99;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_object_meta_removals_063464d0_k9417c913__nm_init() -> Arc<Vec<Tstd_Tuple2_168a05a7>> {
return Arc::new(Vec::<Tstd_Tuple2_168a05a7>::new());
}

pub fn k_strata_kernel_object_meta_removals_063464d0_k9417c913() -> Arc<Vec<Tstd_Tuple2_168a05a7>> { __nm_konst(6987158305327350988u64, "k_strata_kernel_object_meta_removals_063464d0_k9417c913", k_strata_kernel_object_meta_removals_063464d0_k9417c913__nm_init) }

pub fn k_strata_kernel_operations_known_fb0f68d4_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Option_f8e46209, mut a2: Tstd_Map_7ba94ddd) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_9: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_10: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_51: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_9 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_3 = __f0;
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_3)) };
t_5 = k_strata_kernel_expr_attribute_c35d369f_u(t_4, v_2);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_6 = __f0;
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_6)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_7 = __f0;
r_8 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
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
r_51 = r_9;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_51 = k_std_map_get_ede6dc89_u(t_14, a2, v_13);
}
__nm_Tstrata_types_Expr::C4 => {
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C5 => {
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_15 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_16 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_17 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_18 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_24 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_25 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_26 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_31 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_32 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_33 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
v_37 = __f3;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_41 = __f0;
v_42 = __f1;
v_43 = __f2;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_44 = __f0;
v_45 = __f1;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_46 = __f0;
v_47 = __f1;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_50 = __f0;
r_51 = k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c();
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

fn k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c() -> Tstd_Option_c822ccc5 { __nm_konst(6760428653750244742u64, "k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c", k_strata_kernel_operations_known_fb0f68d4_u_k006b8d1c__nm_init) }

pub fn k_strata_kernel_operations_known_fields_d0e7bca0_u(mut a0: Tstd_Map_43abfc77, mut a1: Tstd_Option_f8e46209, mut a2: Tstd_Map_7ba94ddd) -> Tstd_Map_53439446 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_2: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_3: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_entries_72a575c4(a0);
t_1 = k_std_map_empty_4af37d18();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.operations.known_fields");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_strata_kernel_operations_known_fb0f68d4_u(t_3.f_1, a1.clone(), a2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_10 = t_2;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_10 = k_std_map_insert_a112722b_u(t_9, t_2, t_3.f_0, v_8);
}
_ => {
__nm_trap();
}
}
}
t_2 = r_10;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_operations_needs_ab004dea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantOperationId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
t_0 = k_strata_kernel_operations_needs_ab004dea_u_k6f4190f8();
return k_strata_kernel_operations_plan_e45a5da5_u(a0, t_0, a1, a2, a3);
}

fn k_strata_kernel_operations_needs_ab004dea_u_k6f4190f8__nm_init() -> Tstd_Option_6085bea9 {
return Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) };
}

pub fn k_strata_kernel_operations_needs_ab004dea_u_k6f4190f8() -> Tstd_Option_6085bea9 { __nm_konst(6861731925022906233u64, "k_strata_kernel_operations_needs_ab004dea_u_k6f4190f8", k_strata_kernel_operations_needs_ab004dea_u_k6f4190f8__nm_init) }

pub fn k_strata_kernel_operations_operation_of_668aa93b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantOperationId) -> Tstd_Option_113152d7 {
let mut v_0: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_2 = k_strata_kernel_operations_operation_of_668aa93b_u_ke919600d();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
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

pub fn k_strata_kernel_operations_plan_e45a5da5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_6085bea9, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstd_Map_7ba94ddd, mut a4: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_1: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_2: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut x_3: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_5: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_7: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: i64 = 0i64;
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: i64 = 0i64;
let mut v_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_15: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_17: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_21: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_22: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_24: Tstd_Tuple2_98faaeaa = Tstd_Tuple2_98faaeaa::__nm_zero();
let mut r_25: Tstd_Tuple2_98faaeaa = Tstd_Tuple2_98faaeaa::__nm_zero();
let mut x_26: Tstd_Tuple2_98faaeaa = Tstd_Tuple2_98faaeaa::__nm_zero();
let mut x_27: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_30: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_31: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_38: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_43: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_44: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_45: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_46: u8 = 0u8;
let mut v_47: i64 = 0i64;
let mut v_48: Arc<String> = Arc::new(String::new());
let mut v_49: i64 = 0i64;
let mut v_50: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_53: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_54: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_55: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_56: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_57: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_58: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_59: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_60: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_67: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_68: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_69: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_70: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_71: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_72: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_73: Arc<String> = Arc::new(String::new());
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_76: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_77: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_78: u8 = 0u8;
let mut v_79: i64 = 0i64;
let mut v_80: Arc<String> = Arc::new(String::new());
let mut v_81: i64 = 0i64;
let mut v_82: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_84: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_85: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_86: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_87: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_88: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_89: u64 = 0u64;
let mut t_90: u64 = 0u64;
let mut t_92: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_95: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_96: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_98: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_99: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_100: Arc<String> = Arc::new(String::new());
let mut v_101: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_102: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_103: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_107: Arc<String> = Arc::new(String::new());
let mut v_108: Arc<String> = Arc::new(String::new());
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_112: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut t_113: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut t_114: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_115: u64 = 0u64;
let mut t_116: u64 = 0u64;
let mut v_118: Arc<String> = Arc::new(String::new());
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_121: Arc<String> = Arc::new(String::new());
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_125: Arc<String> = Arc::new(String::new());
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_128: Arc<String> = Arc::new(String::new());
let mut v_129: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_130: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_131: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Arc<String> = Arc::new(String::new());
let mut v_134: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_135: u8 = 0u8;
let mut t_136: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut r_137: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_138: Arc<String> = Arc::new(String::new());
let mut v_139: Arc<String> = Arc::new(String::new());
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Arc<String> = Arc::new(String::new());
let mut v_142: Arc<String> = Arc::new(String::new());
let mut v_143: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_144: Arc<String> = Arc::new(String::new());
let mut v_145: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_146: Arc<String> = Arc::new(String::new());
let mut v_147: Arc<String> = Arc::new(String::new());
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Arc<String> = Arc::new(String::new());
let mut v_150: Arc<String> = Arc::new(String::new());
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Arc<String> = Arc::new(String::new());
let mut v_154: Arc<String> = Arc::new(String::new());
let mut v_155: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_156: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_157: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_158: Arc<String> = Arc::new(String::new());
let mut v_159: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_160: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_162: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_163: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut r_164: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_165: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut r_166: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_167: Arc<String> = Arc::new(String::new());
let mut v_168: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_169: Arc<String> = Arc::new(String::new());
let mut v_170: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_171: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_172: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_173: u64 = 0u64;
let mut t_174: u64 = 0u64;
let mut v_176: Arc<String> = Arc::new(String::new());
let mut v_177: Arc<String> = Arc::new(String::new());
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_181: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_182: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_183: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_184: u64 = 0u64;
let mut t_185: u64 = 0u64;
let mut v_187: Arc<String> = Arc::new(String::new());
let mut v_188: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_189: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_190: Arc<String> = Arc::new(String::new());
let mut v_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_193: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_194: Arc<String> = Arc::new(String::new());
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_197: Arc<String> = Arc::new(String::new());
let mut v_198: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_199: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_200: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_201: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_202: Arc<String> = Arc::new(String::new());
let mut v_203: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_204: Arc<String> = Arc::new(String::new());
let mut v_205: Arc<String> = Arc::new(String::new());
let mut v_206: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_207: Arc<String> = Arc::new(String::new());
let mut v_208: Arc<String> = Arc::new(String::new());
let mut v_209: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_210: Arc<String> = Arc::new(String::new());
let mut v_211: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_212: u8 = 0u8;
let mut r_213: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_214: Arc<String> = Arc::new(String::new());
let mut v_215: Arc<String> = Arc::new(String::new());
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_217: Arc<String> = Arc::new(String::new());
let mut v_218: Arc<String> = Arc::new(String::new());
let mut v_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_220: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_221: Arc<String> = Arc::new(String::new());
let mut v_222: Arc<String> = Arc::new(String::new());
let mut v_223: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_224: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_225: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_226: Arc<String> = Arc::new(String::new());
let mut v_227: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_228: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_229: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_230: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_231: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut r_232: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_233: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut t_234: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_235: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_236: u64 = 0u64;
let mut t_237: u64 = 0u64;
let mut r_239: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_240: Arc<String> = Arc::new(String::new());
let mut v_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_242: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_245: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_246: Arc<String> = Arc::new(String::new());
let mut v_247: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_248: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_249: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_250: Arc<String> = Arc::new(String::new());
let mut v_251: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_252: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_253: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_254: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_255: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_strata_kernel_operations_operation_of_668aa93b_u(a0.clone(), a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_255 = a4;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_1 = __f0;
x_2 = v_1.f_4;
x_3 = v_1.f_6;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
t_4 = k_strata_kernel_operations_plan_e45a5da5_u_k1949014d();
r_25 = Tstd_Tuple2_98faaeaa { f_0: a4, f_1: t_4 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_get_ede6dc89_u(t_6, a3.clone(), v_5.f_1);
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_16 = k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_8 = __f0;
{ let __nm_s = v_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_15 = k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_9 = __f0;
r_15 = k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_10 = __f0;
r_15 = k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_11 = __f0;
r_15 = k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_12 = __f0;
r_15 = k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_13 = __f0;
r_15 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_13)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_14 = __f0;
r_15 = k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57();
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
{ let __nm_s = r_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
t_17 = k_strata_kernel_operations_plan_e45a5da5_u_k1949014d();
r_24 = Tstd_Tuple2_98faaeaa { f_0: a4, f_1: t_17 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_20 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_5.f_0.clone(), v_18.clone())) };
t_21 = k_std_set_insert_cc1161f9_u(t_19, a4, t_20);
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_23 = k_strata_kernel_operations_plan_e45a5da5_u_k1949014d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_22 = __f0.clone();
r_23 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_22, v_5.f_0, v_18);
}
_ => {
__nm_trap();
}
}
}
r_24 = Tstd_Tuple2_98faaeaa { f_0: t_21, f_1: r_23 };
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
x_26 = r_25;
x_27 = x_26.f_0;
x_28 = x_26.f_1;
t_29 = k_strata_kernel_definitions_all_steps_a0492d2e(x_3.clone());
t_30 = x_27;
t_32 = 0u64;
t_33 = (t_29.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_29[__nm_ix(t_32)].clone();
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
t_38 = k_strata_kernel_operations_known_fields_d0e7bca0_u(v_37, x_28.clone(), a3.clone());
r_254 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_36, t_38);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
x_43 = k_strata_kernel_operations_known_fields_d0e7bca0_u(v_42, x_28.clone(), a3.clone());
t_44 = k_strata_kernel_operations_known_fb0f68d4_u(v_41, x_28.clone(), a3.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_72 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_40, x_43);
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_71 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_40, x_43);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_46 = __f0;
r_71 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_40, x_43);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_47 = __f0;
r_71 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_40, x_43);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_48 = __f0;
r_71 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_40, x_43);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_49 = __f0;
r_71 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_40, x_43);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_52 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_40.clone(), v_50.clone())) };
x_53 = k_std_set_insert_cc1161f9_u(t_51, t_30, t_52);
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_55 = k_strata_kernel_operations_plan_e45a5da5_u_k1949014d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_54 = __f0.clone();
r_55 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_54, v_40.clone(), v_50);
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_68 = x_43;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_57 = __f0;
t_58 = k_std_map_entries_53c3aff2(x_43);
t_59 = v_57.f_6;
t_61 = 0u64;
t_62 = (t_58.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = t_58[__nm_ix(t_61)].clone();
t_64 = k_strata_kernel_types_Value_is_null_1f043704(t_60.f_1.clone());
if (t_64) != 0 {
t_65 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_67 = k_std_map_remove_2e3a8cee_u(t_65, t_59, t_60.f_0);
} else {
t_66 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_67 = k_std_map_insert_a112722b_u(t_66, t_59, t_60.f_0, t_60.f_1);
}
t_59 = r_67;
t_61 = (t_61).wrapping_add(1u64);
}
r_68 = t_59;
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
r_71 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), x_53, v_40, x_69);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_70 = __f0;
r_71 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_30, v_40, x_43);
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_254 = r_72;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_73 = __f0;
v_74 = __f1;
v_75 = __f2;
t_76 = k_strata_kernel_operations_known_fb0f68d4_u(v_75, x_28.clone(), a3.clone());
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_99 = t_30;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_77 = __f0;
{ let __nm_s = v_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_98 = t_30;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_78 = __f0;
r_98 = t_30;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_79 = __f0;
r_98 = t_30;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_80 = __f0;
r_98 = t_30;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_81 = __f0;
r_98 = t_30;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_82 = __f0;
t_83 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_84 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_74.clone(), v_82.clone())) };
x_85 = k_std_set_insert_cc1161f9_u(t_83, t_30, t_84);
t_86 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(a0.clone(), v_74);
t_87 = x_85;
t_89 = 0u64;
t_90 = (t_86.len() as u64);
'l_L_91: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_89) >= (t_90)) as u8)) != 0 {
break 'l_L_91;
} else {
}
t_88 = t_86[__nm_ix(t_89)].clone();
t_92 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_93 = t_88.f_0.f_0;
t_94 = t_88.f_1.f_0;
t_95 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_82.clone())) };
t_96 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_93, t_94, t_95)) };
t_87 = k_std_set_insert_cc1161f9_u(t_92, t_87, t_96);
t_89 = (t_89).wrapping_add(1u64);
}
r_98 = t_87;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_97 = __f0;
r_98 = t_30;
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
r_254 = r_99;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_100 = __f0;
v_101 = __f1;
v_102 = __f2;
v_103 = __f3;
v_104 = __f4;
v_105 = __f5;
v_106 = __f6;
r_254 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), v_101, v_102, v_103, x_28.clone(), a3.clone(), t_30);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_107 = __f0;
v_108 = __f1;
v_109 = __f2;
v_110 = __f3;
t_111 = k_strata_kernel_definitions_all_steps_a0492d2e(x_3.clone());
t_112 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
t_113 = t_112;
t_115 = 0u64;
t_116 = (t_111.len() as u64);
'l_L_117: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_115) >= (t_116)) as u8)) != 0 {
break 'l_L_117;
} else {
}
t_114 = t_111[__nm_ix(t_115)].clone();
{ let __nm_s = t_113.clone();
match &*__nm_s.v {
__nm_Tstd_Option_44cd6790::C0 => {
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_118 = __f0;
v_119 = __f1;
v_120 = __f2;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_121 = __f0;
v_122 = __f1;
v_123 = __f2;
v_124 = __f3;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_128 = __f0;
v_129 = __f1;
v_130 = __f2;
v_131 = __f3;
v_132 = __f4;
v_133 = __f5;
v_134 = __f6;
t_135 = k_std_eq_str_3d2bf7a2_u(v_128, v_108.clone());
if (t_135) != 0 {
t_136 = Tstd_Tuple3_16466d56 { f_0: v_129, f_1: v_130, f_2: v_131 };
r_137 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C1(t_136)) };
} else {
r_137 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
r_162 = r_137;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_142 = __f0;
v_143 = __f1;
v_144 = __f2;
v_145 = __f3;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_146 = __f0;
v_147 = __f1;
v_148 = __f2;
v_149 = __f3;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
v_153 = __f3;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_154 = __f0;
v_155 = __f1;
v_156 = __f2;
v_157 = __f3;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_158 = __f0;
v_159 = __f1;
v_160 = __f2;
v_161 = __f3;
r_162 = k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b();
}
_ => {
__nm_trap();
}
}
}
r_164 = r_162;
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
v_163 = __f0.clone();
r_164 = t_113;
}
_ => {
__nm_trap();
}
}
}
t_113 = r_164;
t_115 = (t_115).wrapping_add(1u64);
}
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_44cd6790::C0 => {
r_166 = t_30;
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
v_165 = __f0;
r_166 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), v_165.f_0, v_165.f_1, v_165.f_2, x_28.clone(), a3.clone(), t_30);
}
_ => {
__nm_trap();
}
}
}
r_254 = r_166;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_167 = __f0;
v_168 = __f1;
v_169 = __f2;
v_170 = __f3;
t_171 = t_30;
t_173 = 0u64;
t_174 = (v_168.len() as u64);
'l_L_175: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_173) >= (t_174)) as u8)) != 0 {
break 'l_L_175;
} else {
}
t_172 = v_168[__nm_ix(t_173)].clone();
t_171 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), t_172.f_0, t_172.f_1, t_172.f_2, x_28.clone(), a3.clone(), t_171);
t_173 = (t_173).wrapping_add(1u64);
}
r_254 = t_171;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_176 = __f0;
v_177 = __f1;
v_178 = __f2;
v_179 = __f3;
t_180 = k_strata_kernel_definitions_all_steps_a0492d2e(x_3.clone());
t_181 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
t_182 = t_181;
t_184 = 0u64;
t_185 = (t_180.len() as u64);
'l_L_186: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_180[__nm_ix(t_184)].clone();
{ let __nm_s = t_182.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
{ let __nm_s = t_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_187 = __f0;
v_188 = __f1;
v_189 = __f2;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_190 = __f0;
v_191 = __f1;
v_192 = __f2;
v_193 = __f3;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_194 = __f0;
v_195 = __f1;
v_196 = __f2;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_197 = __f0;
v_198 = __f1;
v_199 = __f2;
v_200 = __f3;
v_201 = __f4;
v_202 = __f5;
v_203 = __f6;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_204 = __f0;
v_205 = __f1;
v_206 = __f2;
v_207 = __f3;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_208 = __f0;
v_209 = __f1;
v_210 = __f2;
v_211 = __f3;
t_212 = k_std_eq_str_3d2bf7a2_u(v_208, v_177.clone());
if (t_212) != 0 {
r_213 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C1(v_209)) };
} else {
r_213 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
r_230 = r_213;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_214 = __f0;
v_215 = __f1;
v_216 = __f2;
v_217 = __f3;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_218 = __f0;
v_219 = __f1;
v_220 = __f2;
v_221 = __f3;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_222 = __f0;
v_223 = __f1;
v_224 = __f2;
v_225 = __f3;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_226 = __f0;
v_227 = __f1;
v_228 = __f2;
v_229 = __f3;
r_230 = k_strata_kernel_operations_plan_e45a5da5_u_keea096bf();
}
_ => {
__nm_trap();
}
}
}
r_232 = r_230;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
v_231 = __f0.clone();
r_232 = t_182;
}
_ => {
__nm_trap();
}
}
}
t_182 = r_232;
t_184 = (t_184).wrapping_add(1u64);
}
{ let __nm_s = t_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3580dc77::C0 => {
r_239 = t_30;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
v_233 = __f0;
t_234 = t_30;
t_236 = 0u64;
t_237 = (v_233.len() as u64);
'l_L_238: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_236) >= (t_237)) as u8)) != 0 {
break 'l_L_238;
} else {
}
t_235 = v_233[__nm_ix(t_236)].clone();
t_234 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), t_235.f_0, t_235.f_1, t_235.f_2, x_28.clone(), a3.clone(), t_234);
t_236 = (t_236).wrapping_add(1u64);
}
r_239 = t_234;
}
_ => {
__nm_trap();
}
}
}
r_254 = r_239;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_240 = __f0;
v_241 = __f1;
v_242 = __f2;
v_243 = __f3;
t_244 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_245 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_241)) };
r_254 = k_std_set_insert_cc1161f9_u(t_244, t_30, t_245);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_246 = __f0;
v_247 = __f1;
v_248 = __f2;
v_249 = __f3;
r_254 = t_30;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_250 = __f0;
v_251 = __f1;
v_252 = __f2;
v_253 = __f3;
r_254 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_254;
t_32 = (t_32).wrapping_add(1u64);
}
r_255 = t_30;
}
_ => {
__nm_trap();
}
}
}
return r_255;
}

fn k_strata_kernel_operations_plan_e45a5da5_u_k1949014d__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_operations_plan_e45a5da5_u_k1949014d() -> Tstd_Option_f8e46209 { __nm_konst(10804178100098823213u64, "k_strata_kernel_operations_plan_e45a5da5_u_k1949014d", k_strata_kernel_operations_plan_e45a5da5_u_k1949014d__nm_init) }

fn k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b__nm_init() -> Tstd_Option_44cd6790 {
return Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}

pub fn k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b() -> Tstd_Option_44cd6790 { __nm_konst(12001938965635489220u64, "k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b", k_strata_kernel_operations_plan_e45a5da5_u_k3b14524b__nm_init) }

fn k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57() -> Tstd_Option_9c2dd50d { __nm_konst(5013221135187801591u64, "k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57", k_strata_kernel_operations_plan_e45a5da5_u_ke81f8b57__nm_init) }

fn k_strata_kernel_operations_plan_e45a5da5_u_keea096bf__nm_init() -> Tstd_Option_3580dc77 {
return Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}

pub fn k_strata_kernel_operations_plan_e45a5da5_u_keea096bf() -> Tstd_Option_3580dc77 { __nm_konst(17656879882863953689u64, "k_strata_kernel_operations_plan_e45a5da5_u_keea096bf", k_strata_kernel_operations_plan_e45a5da5_u_keea096bf__nm_init) }

pub fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u(mut a0: Tstd_Option_6085bea9, mut a1: Tstrata_types_TenantOperationPostingOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Tstd_Option_28e54c83, mut a4: Tstd_Option_f8e46209, mut a5: Tstd_Map_7ba94ddd, mut a6: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_2: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: u8 = 0u8;
let mut v_7: i64 = 0i64;
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_11: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_12: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_13: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_14: i64 = 0i64;
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_17: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_18: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_19: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut x_20: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_24: u8 = 0u8;
let mut v_25: i64 = 0i64;
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: i64 = 0i64;
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_34: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_39: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_40: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_41: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_42: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_43: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_44: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_45: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_46: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_47: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_47 = a6;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_19 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_1 = __f0;
t_2 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_1)) };
r_19 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_2)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_operations_known_fb0f68d4_u(v_3, a4.clone(), a5.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_18 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_17 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_6 = __f0;
r_17 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_7 = __f0;
r_17 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_model_PrincipalId_new_005520f9(v_8);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_10 = __f0;
t_11 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_10)) };
r_13 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_11)) };
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_12 = __f0;
r_13 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
_ => {
__nm_trap();
}
}
}
r_17 = r_13;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_14 = __f0;
r_17 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_15 = __f0;
r_17 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_16 = __f0;
r_17 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb();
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
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_32 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kb11129a1();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_operations_known_fb0f68d4_u(v_21, a4, a5);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_31 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_23 = __f0;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_30 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kb11129a1();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_24 = __f0;
r_30 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_25 = __f0;
r_30 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_26 = __f0;
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_26)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_27 = __f0;
r_30 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_28 = __f0;
r_30 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_29 = __f0;
r_30 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e();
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
x_33 = r_32;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_46 = a6;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_34 = __f0;
{ let __nm_s = x_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_45 = a6;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0;
t_36 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_ledger_account_id_baae09fe_u(v_0.f_0, v_34.clone(), a2.clone(), v_35.clone());
t_39 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_38)) };
t_40 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_39)) };
t_41 = k_std_set_insert_cc1161f9_u(t_37, a6, t_40);
t_42 = Tstrata_types_LedgerScope { f_0: v_35 };
t_43 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_34, a2, t_42)) };
t_44 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_43)) };
r_45 = k_std_set_insert_cc1161f9_u(t_36, t_41, t_44);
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
r_47 = r_46;
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kb11129a1__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::new()))) };
}

pub fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kb11129a1() -> Tstd_Option_ac72a09a { __nm_konst(10133621457832490125u64, "k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kb11129a1", k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kb11129a1__nm_init) }

fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e() -> Tstd_Option_ac72a09a { __nm_konst(10857158589036925663u64, "k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e", k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kc48e5c5e__nm_init) }

fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb() -> Tstd_Option_fa0a2375 { __nm_konst(15139257050911306231u64, "k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb", k_strata_kernel_operations_posting_needs_o_d287b6b3_u_kd848d4fb__nm_init) }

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

pub fn k_strata_kernel_retention_needs_28aea3e9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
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
let mut t_56: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_57: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_64: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_72: Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>);
let mut t_73: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut t_77: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_78: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_81: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_82: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_83: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_84: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_85: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_86: u64 = 0u64;
let mut v_87: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_88: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_89: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_91: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
v_33 = __f3;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
v_41 = __f4;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
v_45 = __f3;
v_46 = __f4;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
t_56 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
t_58 = t_57;
t_60 = 0u64;
t_61 = (v_55.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = v_55[__nm_ix(t_60)].clone();
t_63 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
t_64 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_54.clone(), t_59.clone())) };
t_65 = { let mut __t = t_63; let __v = t_64; __nm_push("strata.kernel.retention.needs", &mut __t, __v); __t };
t_66 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(a0.clone(), v_54.clone());
t_72 = { let __c0 = t_59; (Arc::new(move |_a0: Tstd_Tuple3_1c1ab26c| -> Tstrata_types_StateNeed { k_strata_kernel_retention_needs_28aea3e9_u_l_67(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed>) };
t_73 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_74 = 0u64;
t_75 = (t_66.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.retention.needs");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
{ let __v = (&*(t_72.clone()))(t_66[__nm_ix(t_74)].clone()); __nm_push("strata.kernel.retention.needs", &mut t_73, __v); }
t_74 = (t_74).wrapping_add(1u64);
}
t_77 = k_std_array_concat_9cd32787_u(t_65, t_73);
t_58 = k_std_array_concat_9cd32787_u(t_58, t_77);
t_60 = (t_60).wrapping_add(1u64);
}
t_78 = k_std_set_of_array_e6506419_u(t_56, t_58);
r_91 = k_std_set_elements_51b64cf8(t_78);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_79 = __f0;
v_80 = __f1;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_81 = __f0;
v_82 = __f1;
v_83 = __f2;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
v_87 = __f3;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
r_91 = k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d();
}
_ => {
__nm_trap();
}
}
}
return r_91;
}

fn k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(12529595347556286777u64, "k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d", k_strata_kernel_retention_needs_28aea3e9_u_kdcbb4c3d__nm_init) }

pub fn k_strata_kernel_retention_needs_28aea3e9_u_l_67(mut cp_70: Tstrata_types_RecordId, mut a0: Tstd_Tuple3_1c1ab26c) -> Tstrata_types_StateNeed {
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_71: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_68 = a0.f_0.f_0;
t_69 = a0.f_1.f_0;
t_71 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(cp_70)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_68, t_69, t_71)) };
}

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

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_9c2dd50d, mut a3: u32) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_4: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_5: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_6: Arc<Vec<Tstd_Tuple2_6f32a235>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstd_Tuple2_6f32a235>> = Arc::new(Vec::new());
let mut x_8: Big = Big::default();
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_RecordId> = (Arc::new(|_p0: Tstd_Tuple2_6f32a235| -> Tstrata_types_RecordId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_RecordId>);
let mut x_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: Big = Big::default();
let mut r_20: Big = Big::default();
let mut x_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Arc<Vec<Tstd_Tuple2_6f32a235>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_Record> = (Arc::new(|_p0: Tstd_Tuple2_6f32a235| -> Tstrata_types_Record { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_Record>);
let mut t_28: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.clone(), a2.clone(), a3)) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.f_7;
t_4 = k_std_map_get_c0f25c9a_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_6 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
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
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Tstd_Tuple2_6f32a235| -> Tstrata_types_RecordId { k_std_fst_01c26bc0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_RecordId>) };
x_12 = k_std_array_bsearch_b88beb36_u(t_10, t_11, x_7.clone(), v_9);
t_13 = Big::S(0i64);
t_14 = __nm_ble(t_13, x_12.clone());
if (t_14) != 0 {
t_15 = Big::S(1i64);
r_19 = __nm_badd(x_12, t_15);
} else {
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
__nm_fail("strata.kernel.rules.Lookup.page_of", &*{Arc::new(String::from("array: out of bounds"))});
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
t_32 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_33 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_32)) };
}
return r_33;
}

fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0__nm_init() -> Arc<Vec<Tstd_Tuple2_6f32a235>> {
return Arc::new(Vec::<Tstd_Tuple2_6f32a235>::new());
}

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0() -> Arc<Vec<Tstd_Tuple2_6f32a235>> { __nm_konst(8177384414063303101u64, "k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0", k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0__nm_init) }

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

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_TeamDef>> {
let mut v_0: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_1 = k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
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

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093() -> Arc<Vec<Tstrata_types_TeamDef>> { __nm_konst(1561432449222619101u64, "k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093", k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093__nm_init) }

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

pub fn k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstd_Tuple3_1c1ab26c>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_14: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut r_17: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut r_18: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.schema.TenantSchema.referrers");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_8 = t_2;
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.schema.TenantSchema.referrers");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_types_FieldType_ref_target_01044950(t_9.f_2.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_18 = t_8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_14 = __f0;
t_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_14.f_0, a1.clone());
if (t_15) != 0 {
t_16 = Tstd_Tuple3_1c1ab26c { f_0: t_3.clone(), f_1: t_9, f_2: v_14.f_2 };
r_17 = { let mut __t = t_8; let __v = t_16; __nm_push("strata.kernel.schema.TenantSchema.referrers", &mut __t, __v); __t };
} else {
r_17 = t_8;
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_18;
t_10 = (t_10).wrapping_add(1u64);
}
t_2 = t_8;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52__nm_init() -> Arc<Vec<Tstd_Tuple3_1c1ab26c>> {
return Arc::new(Vec::<Tstd_Tuple3_1c1ab26c>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52() -> Arc<Vec<Tstd_Tuple3_1c1ab26c>> { __nm_konst(5553778876016166927u64, "k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52", k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_TenantSchema {
let mut v_0: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut r_1: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut x_2: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_8: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut x_9: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut x_14: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d6ed177d::C0 => {
r_1 = k_std_map_empty_91e5b045();
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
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
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_8 = k_std_map_remove_d64c36e7_u(t_6, x_2, a1);
} else {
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

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<String> {
return k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b();
}

fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b__nm_init() -> Arc<String> {
return Arc::new(String::from("segments-define"));
}

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b() -> Arc<String> { __nm_konst(1834742089638710807u64, "k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b", k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b__nm_init) }

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8();
}

fn k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-define"));
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8() -> Arc<String> { __nm_konst(4271731950880858706u64, "k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8", k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8__nm_init) }

pub fn k_strata_kernel_settings_apply_define_dee309ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingDef) -> Tstd_Tuple2_9bbf397c {
let mut x_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_2: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_3: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_5: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_6: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut x_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
x_0 = a1.f_0.clone();
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_2 = k_std_map_empty_a2c469c7();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0;
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_5 = k_std_map_insert_7019178c_u(t_4, x_3, x_0.clone(), a1);
x_6 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C1(x_5)) };
t_7 = k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e();
x_8 = __nm_cat(t_7, &*{x_0.f_0});
t_9 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: x_6, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
return Tstd_Tuple2_9bbf397c { f_0: x_8, f_1: t_9 };
}

fn k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e__nm_init() -> Arc<String> {
return Arc::new(String::from("define setting "));
}

pub fn k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e() -> Arc<String> { __nm_konst(13006533473630838524u64, "k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e", k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e__nm_init) }

pub fn k_strata_kernel_settings_apply_remove_481ecef8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_2: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_6: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: u8 = 0u8;
let mut r_10: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut x_11: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut x_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut r_17: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut x_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_1 = k_std_map_empty_a2c469c7();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_4 = k_std_map_has_cfe66c13_u(t_3, x_2.clone(), a1.clone());
t_5 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_6 = k_std_map_remove_4cd6658a_u(t_5, x_2, a1.clone());
t_7 = Big::S(0i64);
t_8 = k_std_map_size_335da5fe(x_6.clone());
x_9 = __nm_blt(t_7, t_8);
if (x_9) != 0 {
r_10 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C1(x_6)) };
} else {
r_10 = k_strata_kernel_settings_apply_remove_481ecef8_u_k38a221a7();
}
x_11 = r_10;
x_12 = a1.f_0;
if (x_4) != 0 {
t_13 = k_strata_kernel_settings_apply_remove_481ecef8_u_kd4f627cd();
t_14 = __nm_cat(t_13, &*{x_12});
r_17 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_14)) };
} else {
t_15 = k_strata_kernel_settings_apply_remove_481ecef8_u_k3a4386c1();
t_16 = __nm_cat(t_15, &*{x_12});
r_17 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_16)) };
}
x_18 = r_17;
t_19 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: x_11, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
return Tstd_Tuple2_19b4253f { f_0: x_18, f_1: t_19 };
}

fn k_strata_kernel_settings_apply_remove_481ecef8_u_k38a221a7__nm_init() -> Tstd_Option_d569fa66 {
return Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) };
}

pub fn k_strata_kernel_settings_apply_remove_481ecef8_u_k38a221a7() -> Tstd_Option_d569fa66 { __nm_konst(101267319715604921u64, "k_strata_kernel_settings_apply_remove_481ecef8_u_k38a221a7", k_strata_kernel_settings_apply_remove_481ecef8_u_k38a221a7__nm_init) }

fn k_strata_kernel_settings_apply_remove_481ecef8_u_k3a4386c1__nm_init() -> Arc<String> {
return Arc::new(String::from("no setting "));
}

pub fn k_strata_kernel_settings_apply_remove_481ecef8_u_k3a4386c1() -> Arc<String> { __nm_konst(533597602889919932u64, "k_strata_kernel_settings_apply_remove_481ecef8_u_k3a4386c1", k_strata_kernel_settings_apply_remove_481ecef8_u_k3a4386c1__nm_init) }

fn k_strata_kernel_settings_apply_remove_481ecef8_u_kd4f627cd__nm_init() -> Arc<String> {
return Arc::new(String::from("remove setting "));
}

pub fn k_strata_kernel_settings_apply_remove_481ecef8_u_kd4f627cd() -> Arc<String> { __nm_konst(7465718339328538039u64, "k_strata_kernel_settings_apply_remove_481ecef8_u_kd4f627cd", k_strata_kernel_settings_apply_remove_481ecef8_u_kd4f627cd__nm_init) }

pub fn k_strata_kernel_summary_Acc_of_e3839de6(mut a0: Tstrata_types_SummaryGroup) -> Tstrata_kernel_summary_Acc {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_5: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut x_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut r_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut r_38: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut r_39: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut r_40: Tstd_Tuple3_91cd3e37 = Tstd_Tuple3_91cd3e37::__nm_zero();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut r_45: Big = Big::default();
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut r_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut r_52: i128 = 0i128;
let mut x_53: i128 = 0i128;
let mut t_54: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_55: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_56: Tstrata_types_SummaryCount = Tstrata_types_SummaryCount::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_61: i128 = 0i128;
let mut x_62: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_63: i128 = 0i128;
let mut t_64: i128 = 0i128;
t_0 = k_std_str_bytes_33c0a508(a0.f_3);
t_1 = Big::S(0i64);
t_2 = Big::S(0i64);
t_3 = Big::S(0i64);
t_4 = Tstd_Tuple3_91cd3e37 { f_0: t_1, f_1: t_2, f_2: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.Acc.of");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_0[__nm_ix(t_7)].clone();
x_10 = __nm_bofu(((t_6) as u128));
t_11 = Big::S(48i64);
x_12 = __nm_bsub(x_10.clone(), t_11);
t_13 = Big::S(3i64);
t_14 = __nm_beq(t_5.f_2.clone(), t_13);
if (t_14) != 0 {
t_15 = Big::S(3i64);
r_40 = Tstd_Tuple3_91cd3e37 { f_0: t_5.f_0, f_1: t_5.f_1, f_2: t_15 };
} else {
t_16 = Big::S(48i64);
t_17 = __nm_ble(t_16, x_10.clone());
t_18 = Big::S(57i64);
t_19 = __nm_ble(x_10.clone(), t_18);
t_20 = ((t_17) & (t_19));
if (t_20) != 0 {
t_21 = Big::S(10i64);
t_22 = __nm_bmul(t_5.f_0, t_21);
t_23 = __nm_badd(t_22, x_12);
t_24 = Big::S(2i64);
r_39 = Tstd_Tuple3_91cd3e37 { f_0: t_23, f_1: t_5.f_1, f_2: t_24 };
} else {
t_25 = Big::S(0i64);
t_26 = __nm_beq(t_5.f_2, t_25);
t_27 = Big::S(43i64);
t_28 = __nm_beq(x_10.clone(), t_27);
t_29 = Big::S(45i64);
t_30 = __nm_beq(x_10.clone(), t_29);
t_31 = ((t_28) | (t_30));
t_32 = ((t_26) & (t_31));
if (t_32) != 0 {
t_33 = Big::S(45i64);
t_34 = __nm_beq(x_10, t_33);
if (t_34) != 0 {
r_35 = Big::S(1i64);
} else {
r_35 = t_5.f_1;
}
t_36 = Big::S(1i64);
r_38 = Tstd_Tuple3_91cd3e37 { f_0: t_5.f_0, f_1: r_35, f_2: t_36 };
} else {
t_37 = Big::S(3i64);
r_38 = Tstd_Tuple3_91cd3e37 { f_0: t_5.f_0, f_1: t_5.f_1, f_2: t_37 };
}
r_39 = r_38;
}
r_40 = r_39;
}
t_5 = r_40;
t_7 = (t_7).wrapping_add(1u64);
}
t_41 = Big::S(2i64);
t_42 = __nm_beq(t_5.f_2, t_41);
t_43 = Big::S(1i64);
t_44 = __nm_beq(t_5.f_1.clone(), t_43);
if (t_44) != 0 {
r_45 = k_strata_kernel_summary_Acc_of_e3839de6_k7b41ff4d();
} else {
r_45 = k_strata_kernel_summary_Acc_of_e3839de6_kec20c6a4();
}
t_46 = __nm_ble(t_5.f_0.clone(), r_45);
t_47 = ((t_42) & (t_46));
if (t_47) != 0 {
t_48 = Big::S(1i64);
t_49 = __nm_beq(t_5.f_1, t_48);
if (t_49) != 0 {
r_50 = __nm_bneg(t_5.f_0);
} else {
r_50 = t_5.f_0;
}
if (((__nm_blt(r_50.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), r_50.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.of", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_52 = ((__nm_btos(r_50)) as i128);
} else {
t_51 = Big::S(0i64);
if (((__nm_blt(t_51.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_51.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.of", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_52 = ((__nm_btos(t_51)) as i128);
}
x_53 = r_52;
t_54 = k_std_map_empty_7a2b7f79();
t_55 = t_54;
t_57 = 0u64;
t_58 = (a0.f_4.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.summary.Acc.of");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = a0.f_4[__nm_ix(t_57)].clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_61 = ((t_56.f_1) as i128);
t_55 = k_std_map_insert_a1f5ebd0_u(t_60, t_55, t_56.f_0, t_61);
t_57 = (t_57).wrapping_add(1u64);
}
x_62 = t_55;
t_63 = ((a0.f_1) as i128);
t_64 = ((a0.f_2) as i128);
return Tstrata_kernel_summary_Acc { f_0: t_63, f_1: t_64, f_2: x_53, f_3: x_62 };
}

fn k_strata_kernel_summary_Acc_of_e3839de6_k7b41ff4d__nm_init() -> Big {
return __nm_blit("170141183460469231731687303715884105728");
}

pub fn k_strata_kernel_summary_Acc_of_e3839de6_k7b41ff4d() -> Big { __nm_konst(13099475790991284259u64, "k_strata_kernel_summary_Acc_of_e3839de6_k7b41ff4d", k_strata_kernel_summary_Acc_of_e3839de6_k7b41ff4d__nm_init) }

fn k_strata_kernel_summary_Acc_of_e3839de6_kec20c6a4__nm_init() -> Big {
return __nm_blit("170141183460469231731687303715884105727");
}

pub fn k_strata_kernel_summary_Acc_of_e3839de6_kec20c6a4() -> Big { __nm_konst(17918196749751661193u64, "k_strata_kernel_summary_Acc_of_e3839de6_kec20c6a4", k_strata_kernel_summary_Acc_of_e3839de6_kec20c6a4__nm_init) }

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
r_8 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
} else {
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_3a4410c1_u(t_2, a2, a1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_265ff280::C0 => {
r_7 = k_strata_kernel_summary_admitted_626bdf3f_u_k5b5078c1();
}
__nm_Tstd_Option_265ff280::C1(__f0) => {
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

pub fn k_strata_kernel_summary_answer_94a35133_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_AggregateRequest, mut a2: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_7: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_8: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_9: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut r_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut x_17: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_21: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_22: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_24: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_25: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_32: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_33: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_34: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_35: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_36: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_37: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_38: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_39: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_39 = k_strata_kernel_summary_answer_94a35133_u_k7fa90955();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_0 = __f0;
x_1 = v_0.f_5.clone();
x_2 = a2.f_1;
x_3 = k_strata_kernel_summary_served_key_98acb0bd_u(x_1.clone(), a1);
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_38 = k_strata_kernel_summary_answer_94a35133_u_k7fa90955();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_summary_declared_36903441(x_1.clone());
t_7 = k_std_map_get_fde456ee_u(t_5, t_6, v_4.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_37 = k_strata_kernel_summary_answer_94a35133_u_k7fa90955();
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_8 = __f0;
x_9 = v_8.f_2.clone();
t_10 = k_strata_kernel_summary_in_audience_17598c2d_u(v_0.clone(), x_9, x_2);
t_11 = ((t_10) ^ (1u8));
t_12 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_1.clone(), v_8.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_13 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_14 = __f0;
r_15 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_16 = ((t_11) | (r_15));
if (t_16) != 0 {
r_36 = k_strata_kernel_summary_answer_94a35133_u_k7fa90955();
} else {
x_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_4.clone())) };
t_18 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, x_17.clone());
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
t_20 = k_strata_kernel_rules_insufficient_f1fa08ec(x_17);
t_21 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_20)) };
r_35 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_21)) };
} else {
{ let __nm_s = v_0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_34 = k_strata_kernel_summary_answer_94a35133_u_k7fa90955();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_38819e79_u(t_23, v_22, v_4);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_33 = k_strata_kernel_summary_answer_94a35133_u_k7fa90955();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_25 = __f0;
t_26 = ((v_25.f_1.clone()) ^ (1u8));
t_27 = x_1.f_0.f_0.clone();
t_28 = v_25.f_0.f_0.clone();
t_29 = (((t_27) < (t_28)) as u8);
t_30 = ((t_26) | (t_29));
if (t_30) != 0 {
r_32 = k_strata_kernel_summary_answer_94a35133_u_k7fa90955();
} else {
t_31 = k_strata_kernel_summary_result_of_5ae99368_u(x_1, v_8, v_25, v_0.f_2);
r_32 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_31)) };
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
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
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
return r_39;
}

fn k_strata_kernel_summary_answer_94a35133_u_k7fa90955__nm_init() -> Tstd_Option_a43afa2c {
return Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}

pub fn k_strata_kernel_summary_answer_94a35133_u_k7fa90955() -> Tstd_Option_a43afa2c { __nm_konst(16490755587689930592u64, "k_strata_kernel_summary_answer_94a35133_u_k7fa90955", k_strata_kernel_summary_answer_94a35133_u_k7fa90955__nm_init) }

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u(mut a0: Tstrata_types_TimeBucket, mut a1: i64) -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut v_3: i64 = 0i64;
let mut r_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut x_14: Big = Big::default();
let mut x_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut x_17: i64 = 0i64;
let mut x_18: Big = Big::default();
let mut v_19: u32 = 0u32;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut r_22: Big = Big::default();
let mut x_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut x_30: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut r_31: i64 = 0i64;
let mut x_32: i64 = 0i64;
let mut x_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut x_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut x_44: Big = Big::default();
t_0 = Big::S(1440i64);
t_1 = __nm_bneg(t_0);
t_2 = Big::S(1440i64);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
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
x_18 = __nm_bofs(((x_17) as i128));
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_22 = Big::S(0i64);
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c() -> Big { __nm_konst(11730057974536793129u64, "k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c", k_strata_kernel_summary_bucket_start_55f19d9c_u_kc55cd89c__nm_init) }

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
t_24 = (x_22).wrapping_add((3u64 as i64));
if ((((((((x_22) ^ (t_24))) & ((((3u64 as i64)) ^ (t_24))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.civil_from_days", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
r_26 = t_24;
} else {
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
let mut t_0: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_2: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_3: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_8: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_9: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_10: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut v_14: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut r_20: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut r_21: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
t_0 = k_std_map_entries_0d6dd72b(a0.f_8);
t_1 = k_std_map_empty_5253eb1d();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.summary.declared");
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
v_8 = __f0;
t_9 = t_2;
t_11 = 0u64;
t_12 = (v_8.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.summary.declared");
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

pub fn k_strata_kernel_summary_eligibility_aee1c6dd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_7: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_8: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_9: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_47: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_51: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_55: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_61: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_68: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut r_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_75: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_76: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut r_84: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut r_85: Tstrata_types_Result_8ab5c1dc = Tstrata_types_Result_8ab5c1dc::__nm_zero();
let mut v_86: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_89: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut v_94: u8 = 0u8;
let mut t_95: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_97: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_98: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_99: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: u8 = 0u8;
let mut t_103: u8 = 0u8;
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut r_108: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_109: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_110: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_111: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_112: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_113: Arc<String> = Arc::new(String::new());
let mut r_114: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_115: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_116: u8 = 0u8;
let mut t_117: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_118: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_121: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_122: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_124: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_126: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_127: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_128: u8 = 0u8;
let mut t_129: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_130: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_131: u8 = 0u8;
let mut t_132: u8 = 0u8;
let mut t_133: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_136: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_137: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_140: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_141: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_142: u64 = 0u64;
let mut t_143: u64 = 0u64;
let mut v_145: u8 = 0u8;
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_147: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_148: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_149: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut r_154: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_155: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_156: Arc<String> = Arc::new(String::new());
let mut r_157: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut x_158: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_159: u8 = 0u8;
let mut t_160: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: u8 = 0u8;
let mut t_164: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_166: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_167: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_168: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_169: u64 = 0u64;
let mut t_170: u64 = 0u64;
let mut v_172: u8 = 0u8;
let mut t_173: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_174: u8 = 0u8;
let mut t_175: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_176: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_178: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_179: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_180: u8 = 0u8;
let mut x_181: u8 = 0u8;
let mut t_182: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_183: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_184: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut t_185: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_186: u64 = 0u64;
let mut t_187: u64 = 0u64;
let mut v_189: u8 = 0u8;
let mut t_190: u8 = 0u8;
let mut t_191: u8 = 0u8;
let mut v_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_193: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_194: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut t_197: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_198: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_199: u8 = 0u8;
let mut t_200: u8 = 0u8;
let mut t_201: u8 = 0u8;
let mut t_202: u8 = 0u8;
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut r_212: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut r_213: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_214: Arc<String> = Arc::new(String::new());
let mut r_215: Tstrata_types_Result_f41683d1 = Tstrata_types_Result_f41683d1::__nm_zero();
let mut v_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_223: Arc<String> = Arc::new(String::new());
let mut r_224: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_225: Arc<String> = Arc::new(String::new());
let mut r_226: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_227: Arc<String> = Arc::new(String::new());
let mut r_228: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_229: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_230: Arc<String> = Arc::new(String::new());
let mut r_231: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_232: Arc<String> = Arc::new(String::new());
let mut r_233: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_234: Arc<String> = Arc::new(String::new());
let mut r_235: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_236: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_237: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_238: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a1.f_0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k555dfc9e();
t_4 = a1.f_0.f_1;
t_5 = __nm_cat(t_3, &*{t_4.f_0});
r_238 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0;
x_7 = v_6.f_2;
t_8 = a1.f_1.f_1.clone();
t_9 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k87c70a01();
t_10 = k_strata_types_AggregateKind_eq_34acd6cf_u(t_8, t_9);
if (t_10) != 0 {
r_237 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kddbd3c96();
} else {
t_11 = a1.f_0.f_3.clone();
t_12 = k_std_set_size_09cafd70(t_11);
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k7e238cf9();
t_17 = a1.f_0.f_0;
t_18 = __nm_cat(t_16, &*{t_17.f_0});
t_19 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kcf946128();
t_20 = __nm_cat(t_18, &*{t_19});
r_236 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_20)) };
} else {
t_21 = a1.f_0.f_2.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = a1.f_1.f_2.clone();
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_26 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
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
t_32 = a1.f_1.f_4.clone();
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_35 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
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
t_37 = a1.f_0.f_7.clone();
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_45 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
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
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_summary_non_local_28e81b01(v_48.clone());
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = a1.f_1.f_2.clone();
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_54 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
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
t_60 = a1.f_1.f_4.clone();
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_63 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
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
t_65 = a1.f_0.f_7.clone();
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_73 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k9d4da1f3();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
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
v_77 = __f0;
t_78 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k0e5dc7f3();
t_79 = a1.f_0.f_0.clone();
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
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
v_86 = __f0;
t_87 = k_std_set_elements_d9bfcab4(v_86);
t_88 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_89 = t_88;
t_91 = 0u64;
t_92 = (t_87.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = t_87[__nm_ix(t_91)].clone();
{ let __nm_s = t_89.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_94 = __f0.clone();
t_95 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_90.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_96 = __f0;
t_97 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_98 = k_std_map_get_57f6cd71_u(t_97, x_7.clone(), v_96);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_110 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_99 = __f0;
{ let __nm_s = v_99.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_109 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_100 = __f0;
t_101 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k77b30842();
t_102 = k_strata_types_Expr_eq_d8adcf0d_u(v_100, t_101);
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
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
v_111 = __f0;
r_112 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_113 = __f0.clone();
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
v_116 = __f0.clone();
t_117 = a1.f_1.f_3.clone();
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_120 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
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
t_133 = a1.f_1.f_2;
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_136 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k207dfadf();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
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
if ((((t_142) >= (t_143)) as u8)) != 0 {
break 'l_L_144;
} else {
}
t_141 = t_138[__nm_ix(t_142)].clone();
{ let __nm_s = t_140.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_145 = __f0.clone();
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_147 = k_std_map_get_57f6cd71_u(t_146, x_7.clone(), t_141.clone());
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_155 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_148 = __f0;
{ let __nm_s = v_148.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_154 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_149 = __f0;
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
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_156 = __f0.clone();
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
v_159 = __f0.clone();
t_160 = a1.f_2.f_0.clone();
t_161 = k_std_set_size_906a4d9b(t_160);
t_162 = Big::S(0i64);
t_163 = __nm_beq(t_161, t_162);
if (t_163) != 0 {
r_229 = k_strata_kernel_summary_eligibility_aee1c6dd_u_k02a33454();
} else {
t_164 = a1.f_2.f_0;
t_165 = k_std_set_elements_7ed4fff1(t_164);
t_166 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kc60bb9e8();
t_167 = t_166;
t_169 = 0u64;
t_170 = (t_165.len() as u64);
'l_L_171: loop {
__nm_tick("strata.kernel.summary.eligibility");
if ((((t_169) >= (t_170)) as u8)) != 0 {
break 'l_L_171;
} else {
}
t_168 = t_165[__nm_ix(t_169)].clone();
{ let __nm_s = t_167.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_172 = __f0.clone();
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
if ((((t_186) >= (t_187)) as u8)) != 0 {
break 'l_L_188;
} else {
}
t_185 = t_182[__nm_ix(t_186)].clone();
{ let __nm_s = t_184.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
v_189 = __f0.clone();
t_190 = k_strata_types_RoleId_eq_72a603d0_u(t_185.f_1, t_168.clone());
t_191 = ((t_190) ^ (1u8));
{ let __nm_s = t_185.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_192 = __f0;
t_193 = a1.f_0.f_1.clone();
r_195 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_192, t_193);
}
__nm_Tstrata_types_Resource::C1 => {
r_195 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_195 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_195 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_194 = __f0;
r_195 = 0u8;
}
_ => {
__nm_trap();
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
{ let __nm_s = t_185.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_212 = k_strata_kernel_summary_eligibility_aee1c6dd_u_kf7ef4371();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_203 = __f0;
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
v_214 = __f0.clone();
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
v_216 = __f0;
t_217 = ((v_216) ^ (1u8));
if (t_217) != 0 {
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
v_227 = __f0.clone();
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
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_230 = __f0.clone();
r_231 = x_158;
}
_ => {
__nm_trap();
}
}
}
r_233 = r_231;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_232 = __f0.clone();
r_233 = x_115;
}
_ => {
__nm_trap();
}
}
}
r_235 = r_233;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
v_234 = __f0;
r_235 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_234)) };
}
_ => {
__nm_trap();
}
}
}
r_236 = r_235;
}
r_237 = r_236;
}
r_238 = r_237;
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
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_11: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_2 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_6, cp_3, v_5);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_48 = k_std_set_insert_9d1a40e7_u(t_10, cp_3, v_8);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_11 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C4 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C5 => {
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_12 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_13 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_14 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_15 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_22 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_23 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_28 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_29 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_30 = __f0;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_48 = cp_3;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_47 = __f0;
r_48 = cp_3;
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_2: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_3: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_4: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_5: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u32 = 0u32;
let mut t_8: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_9: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_10: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_13: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut x_14: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_15: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>);
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_18: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Option_28e54c83| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>);
let mut t_19: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>);
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_21: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>);
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldType| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>);
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Tuple2_51a06575| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>);
let mut t_24: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_51a06575>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>);
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_27: Arc<Vec<Tstd_Tuple2_51a06575>> = Arc::new(Vec::new());
let mut t_28: Tstd_Tuple4_c8c9642c = Tstd_Tuple4_c8c9642c::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("attempt to divide by zero"))});
r_9 = r_1;
} else {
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
__nm_fail("strata.kernel.summary.floor_div", &*{Arc::new(String::from("attempt to divide with overflow"))});
r_8 = r_7;
}
r_9 = r_8;
}
return r_9;
}

pub fn k_strata_kernel_summary_group_keys_9c9ebc17_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_AggregateDef, mut a2: Tstd_Map_a09e0c29) -> Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> {
let mut t_0: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut x_3: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_4: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
let mut t_5: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_10: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_13: u8 = 0u8;
let mut t_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_15: i64 = 0i64;
let mut t_16: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_19: i64 = 0i64;
let mut t_20: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_TimeBucket = Tstrata_types_TimeBucket::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_25: i64 = 0i64;
let mut t_26: i64 = 0i64;
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_30: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut v_33: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_37: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_39: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut x_40: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut r_44: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_45: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut t_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut r_63: Tstd_Tuple2_4c82d59a = Tstd_Tuple2_4c82d59a::__nm_zero();
t_0 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k59838735();
t_1 = { let mut __t = t_0; let __v = a1.f_3; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_2 = { let mut __t = t_1; let __v = a1.f_4; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k405fab33();
t_4 = x_3;
t_6 = 0u64;
t_7 = (x_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.summary.group_keys");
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
v_9 = __f0;
x_10 = k_strata_kernel_summary_admitted_626bdf3f_u(a0.clone(), v_9, a2.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_46 = k_strata_kernel_summary_group_keys_9c9ebc17_u_k6e2a0a93();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_11 = __f0;
{ let __nm_s = v_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_12 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_12; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_14; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_16; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_18; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2b846bf::C0 => {
t_20 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_30 = { let mut __t = t_20; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstd_Option_d2b846bf::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Big::S(0i64);
t_23 = __nm_beq(t_4.f_0.clone(), t_22);
if (t_23) != 0 {
t_24 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
t_25 = k_strata_kernel_summary_keyed_time_500fbdd5(v_19);
t_26 = k_strata_kernel_summary_bucket_start_55f19d9c_u(v_21, t_25);
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_26)) };
r_29 = { let mut __t = t_24; let __v = t_27; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
} else {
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
__nm_Tstrata_types_Value::C5(__f0) => {
v_31 = __f0.clone();
t_32 = k_strata_kernel_summary_group_keys_9c9ebc17_u_kc615583d();
r_45 = { let mut __t = t_32; let __v = v_11; __nm_push("strata.kernel.summary.group_keys", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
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
t_48 = k_strata_kernel_summary_group_keys_9c9ebc17_u_ka488b8f9();
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_4.f_1.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.summary.group_keys");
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
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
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
let mut t_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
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
let mut t_35: u8 = 0u8;
t_35 = k_strata_kernel_types_Value_is_null_1f043704(a0);
return ((t_35) ^ (1u8));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SummaryDecl, mut a2: Tstrata_types_Principal) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_1: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_3: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_8: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_9: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a2);
x_1 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_3 = k_std_set_has_4580e789_u(t_2, x_0.clone(), x_1);
t_7 = { let __c0 = x_0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_8 = k_std_set_elements_7ed4fff1(a1.f_0);
t_9 = k_std_array_any_223d1bcd_u(t_7, t_8);
return ((t_3) | (t_9));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_u_l_4(mut cp_6: Tstd_Set_a4e5261e, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
return k_std_set_has_4580e789_u(t_5, cp_6, a0);
}

pub fn k_strata_kernel_summary_key_fbce29db_u(mut a0: Arc<String>, mut a1: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_summary_non_local_28e81b01(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut t_49: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Option_ac72a09a>>);
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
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
let mut v_47: Arc<String> = Arc::new(String::new());
let mut r_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = cp_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_3 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_k90483994();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_k6213920d();
}
__nm_Tstrata_types_Expr::C4 => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k80c2a4cf();
}
__nm_Tstrata_types_Expr::C5 => {
r_46 = k_strata_kernel_summary_non_local_28e81b01_k45754173();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_10 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kfed505d9();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_11 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_12 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_13 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_19 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_20 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_21 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_26 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_27 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_28 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
r_46 = k_strata_kernel_summary_non_local_28e81b01_k90483994();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_45 = __f0;
r_46 = k_strata_kernel_summary_non_local_28e81b01_kef1a59f0();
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
let mut t_0: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>);
let mut t_6: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_98e48396 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396>);
let mut t_18: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut x_22: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_98e48396| -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>>);
let mut x_31: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut r_36: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_39: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut t_40: Tstd_Tuple2_98e48396 = Tstd_Tuple2_98e48396::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut v_44: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_46: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_47: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut v_48: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: u8 = 0u8;
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_55: u8 = 0u8;
let mut r_56: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_57: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
let mut t_64: u8 = 0u8;
let mut r_65: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_66: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_types_ValueMap>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_AggregateGroup = Tstrata_types_AggregateGroup::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut x_74: Tstrata_types_Result_df077c9f = Tstrata_types_Result_df077c9f::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: u8 = 0u8;
let mut t_79: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Big = Big::default();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Big = Big::default();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_99: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_100: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_101: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_102: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_103: Tstd_Option_0035ef32 = Tstd_Option_0035ef32::__nm_zero();
let mut v_104: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut r_105: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_106: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_107: Tstrata_types_AggregateResult = Tstrata_types_AggregateResult::__nm_zero();
let mut r_108: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut v_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
t_0 = a1.f_1.f_3.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_2 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_1 = __f0;
r_2 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_5 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> u8 { k_strata_kernel_summary_result_of_5ae99368_u_l_4(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>) };
t_6 = k_std_map_values_bf56fe93(a2.f_2);
x_7 = k_std_array_filter_453d3912_u(t_5, t_6);
t_17 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_98e48396 { k_strata_kernel_summary_result_of_5ae99368_u_l_8(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396>) };
t_18 = Arc::new(Vec::<Tstd_Tuple2_98e48396>::new());
t_19 = 0u64;
t_20 = (x_7.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
{ let __v = (&*(t_17.clone()))(x_7[__nm_ix(t_19)].clone()); __nm_push("strata.kernel.summary.result_of", &mut t_18, __v); }
t_19 = (t_19).wrapping_add(1u64);
}
x_22 = t_18;
t_30 = { (Arc::new(move |_a0: Tstd_Tuple2_98e48396| -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> { k_strata_kernel_summary_result_of_5ae99368_u_l_23(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>>) };
x_31 = k_std_array_sort_4a718dd9_u(t_30, x_22);
t_32 = __nm_bofu((((x_31.len() as u64)) as u128));
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
t_35 = ((x_3) & (t_34));
if (t_35) != 0 {
r_36 = k_strata_kernel_summary_result_of_5ae99368_u_kb1631565();
} else {
r_36 = x_31;
}
x_37 = r_36;
t_38 = k_strata_kernel_summary_result_of_5ae99368_u_kf50ac676();
t_39 = t_38;
t_41 = 0u64;
t_42 = (x_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_37[__nm_ix(t_41)].clone();
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_44 = __f0;
t_45 = a1.f_1.f_1.clone();
t_46 = k_strata_kernel_summary_Acc_of_e3839de6(t_40.f_1);
t_47 = k_strata_kernel_summary_value_of_923bfef4_u(t_45, t_46);
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ca7b3d99::C0(__f0) => {
v_48 = __f0;
t_49 = Big::S(0i64);
t_50 = __nm_bofu((((t_40.f_0.len() as u64)) as u128));
t_51 = __nm_blt(t_49, t_50);
if (t_51) != 0 {
t_52 = Big::S(0i64);
t_53 = __nm_bofu((((t_40.f_0.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.summary.result_of", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_54 = t_40.f_0[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
t_55 = (((t_54.f_0) == (0u8)) as u8);
if (t_55) != 0 {
r_56 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_54.f_1)) };
} else {
r_56 = k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1();
}
r_57 = r_56;
} else {
r_57 = k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1();
}
t_58 = Big::S(1i64);
t_59 = __nm_bofu((((t_40.f_0.len() as u64)) as u128));
t_60 = __nm_blt(t_58, t_59);
if (t_60) != 0 {
t_61 = Big::S(1i64);
t_62 = __nm_bofu((((t_40.f_0.len() as u64)) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (__nm_ble(t_62, t_61.clone())))) != 0 {
__nm_fail("strata.kernel.summary.result_of", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_63 = {t_40.f_0}[__nm_ix(((__nm_btos(t_61)) as u64))].clone();
t_64 = (((t_63.f_0) == (0u8)) as u8);
if (t_64) != 0 {
r_65 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_63.f_1)) };
} else {
r_65 = k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1();
}
r_66 = r_65;
} else {
r_66 = k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1();
}
t_67 = k_strata_kernel_summary_result_of_5ae99368_u_k96a2c564();
t_68 = Tstrata_types_AggregateGroup { f_0: r_57, f_1: r_66, f_2: v_48, f_3: t_67 };
t_69 = { let mut __t = v_44; let __v = t_68; __nm_push("strata.kernel.summary.result_of", &mut __t, __v); __t };
r_71 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_69)) };
}
__nm_Tstrata_types_Result_ca7b3d99::C1(__f0) => {
v_70 = __f0;
r_71 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_72 = __f0;
r_73 = Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
t_39 = r_73;
t_41 = (t_41).wrapping_add(1u64);
}
x_74 = t_39;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df077c9f::C0(__f0) => {
v_75 = __f0;
t_76 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_77 = __nm_bofu((((v_75.len() as u64)) as u128));
t_78 = __nm_blt(t_76, t_77);
if (t_78) != 0 {
t_79 = k_strata_kernel_summary_result_of_5ae99368_u_k4550dbe6();
t_80 = k_strata_kernel_aggregates_GROUP_BOUND_EXC_27e2c6b5(0u8);
t_81 = k_strata_kernel_summary_result_of_5ae99368_u_ke0c7d991();
t_82 = a1.f_1.f_0;
t_83 = __nm_cat(t_81, &*{t_82.f_0});
t_84 = k_strata_kernel_summary_result_of_5ae99368_u_k140efdd8();
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = a1.f_0.f_0;
t_87 = __nm_cat(t_85, &*{t_86.f_0});
t_88 = k_strata_kernel_summary_result_of_5ae99368_u_kf3b95ae1();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = __nm_bofu(((({v_75}.len() as u64)) as u128));
t_91 = __nm_bdec(t_90);
t_92 = __nm_cat(t_89, &*{t_91});
t_93 = k_strata_kernel_summary_result_of_5ae99368_u_k72df64e1();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(0u8);
t_96 = __nm_bdec(t_95);
t_97 = __nm_cat(t_94, &*{t_96});
t_98 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_79, t_80, t_97);
r_108 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_98)) };
} else {
t_99 = a1.f_0.f_0.clone();
t_100 = a1.f_1.f_0.clone();
t_101 = a1.f_0.f_0;
t_102 = a1.f_1.f_0;
t_103 = k_strata_kernel_aggregates_dependencies_15d4c558_u(a0.clone(), t_101, t_102);
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0035ef32::C0 => {
r_105 = k_std_set_empty_a40026b3();
}
__nm_Tstd_Option_0035ef32::C1(__f0) => {
v_104 = __f0;
r_105 = v_104;
}
_ => {
__nm_trap();
}
}
}
t_106 = k_strata_kernel_summary_result_of_5ae99368_u_k45cf82a9();
t_107 = Tstrata_types_AggregateResult { f_0: t_99, f_1: t_100, f_2: v_75, f_3: 0u32, f_4: r_105, f_5: a3, f_6: a0.f_0, f_7: t_106 };
r_108 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C0(t_107)) };
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_df077c9f::C1(__f0) => {
v_109 = __f0;
r_110 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
return r_110;
}

fn k_strata_kernel_summary_result_of_5ae99368_u_k140efdd8__nm_init() -> Arc<String> {
return Arc::new(String::from(" of query "));
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_k140efdd8() -> Arc<String> { __nm_konst(13891374252045028742u64, "k_strata_kernel_summary_result_of_5ae99368_u_k140efdd8", k_strata_kernel_summary_result_of_5ae99368_u_k140efdd8__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_k4550dbe6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_k4550dbe6() -> Tstrata_types_ErrorKind { __nm_konst(2425222059503549313u64, "k_strata_kernel_summary_result_of_5ae99368_u_k4550dbe6", k_strata_kernel_summary_result_of_5ae99368_u_k4550dbe6__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_k45cf82a9__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_k45cf82a9() -> Tstd_Option_eb5e3c8e { __nm_konst(10885513606736308492u64, "k_strata_kernel_summary_result_of_5ae99368_u_k45cf82a9", k_strata_kernel_summary_result_of_5ae99368_u_k45cf82a9__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1() -> Tstd_Option_c822ccc5 { __nm_konst(641432773383743751u64, "k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1", k_strata_kernel_summary_result_of_5ae99368_u_k5f572aa1__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_k72df64e1__nm_init() -> Arc<String> {
return Arc::new(String::from(" groups, more than the maximum of "));
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_k72df64e1() -> Arc<String> { __nm_konst(10577625759413129028u64, "k_strata_kernel_summary_result_of_5ae99368_u_k72df64e1", k_strata_kernel_summary_result_of_5ae99368_u_k72df64e1__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_k96a2c564__nm_init() -> Arc<Vec<Tstrata_types_ValueMap>> {
return Arc::new(Vec::<Tstrata_types_ValueMap>::new());
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_k96a2c564() -> Arc<Vec<Tstrata_types_ValueMap>> { __nm_konst(5373022530478109116u64, "k_strata_kernel_summary_result_of_5ae99368_u_k96a2c564", k_strata_kernel_summary_result_of_5ae99368_u_k96a2c564__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_kb1631565__nm_init() -> Arc<Vec<Tstd_Tuple2_98e48396>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_98e48396>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_5: Tstd_Tuple2_98e48396 = Tstd_Tuple2_98e48396::__nm_zero();
t_0 = Arc::new(Vec::<Tstd_Tuple2_98e48396>::new());
t_1 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_2 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_3 = Arc::new(Vec::<Tstrata_types_SummaryCount>::new());
t_4 = Tstrata_types_SummaryGroup { f_0: t_2, f_1: (0u64 as i64), f_2: (0u64 as i64), f_3: Arc::new(String::from("0")), f_4: t_3 };
t_5 = Tstd_Tuple2_98e48396 { f_0: t_1, f_1: t_4 };
return { let mut __t = t_0; let __v = t_5; __nm_push("strata.kernel.summary.result_of", &mut __t, __v); __t };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_kb1631565() -> Arc<Vec<Tstd_Tuple2_98e48396>> { __nm_konst(13959994653084067741u64, "k_strata_kernel_summary_result_of_5ae99368_u_kb1631565", k_strata_kernel_summary_result_of_5ae99368_u_kb1631565__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_kb7f8b3bc__nm_init() -> Tstd_Tuple2_07de8b64 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstd_Tuple2_07de8b64 { f_0: 1u8, f_1: t_0 };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_kb7f8b3bc() -> Tstd_Tuple2_07de8b64 { __nm_konst(18414554632310924485u64, "k_strata_kernel_summary_result_of_5ae99368_u_kb7f8b3bc", k_strata_kernel_summary_result_of_5ae99368_u_kb7f8b3bc__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_ke0c7d991__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate "));
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_ke0c7d991() -> Arc<String> { __nm_konst(10004690872720646513u64, "k_strata_kernel_summary_result_of_5ae99368_u_ke0c7d991", k_strata_kernel_summary_result_of_5ae99368_u_ke0c7d991__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_kf3b95ae1__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_kf3b95ae1() -> Arc<String> { __nm_konst(4776798464486418428u64, "k_strata_kernel_summary_result_of_5ae99368_u_kf3b95ae1", k_strata_kernel_summary_result_of_5ae99368_u_kf3b95ae1__nm_init) }

fn k_strata_kernel_summary_result_of_5ae99368_u_kf50ac676__nm_init() -> Tstrata_types_Result_df077c9f {
let mut t_0: Arc<Vec<Tstrata_types_AggregateGroup>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_AggregateGroup>::new());
return Tstrata_types_Result_df077c9f { v: Arc::new(__nm_Tstrata_types_Result_df077c9f::C0(t_0)) };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_kf50ac676() -> Tstrata_types_Result_df077c9f { __nm_konst(1585585243941815297u64, "k_strata_kernel_summary_result_of_5ae99368_u_kf50ac676", k_strata_kernel_summary_result_of_5ae99368_u_kf50ac676__nm_init) }

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_23(mut a0: Tstd_Tuple2_98e48396) -> Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_98e48396| -> Tstd_Ordering { k_strata_kernel_summary_result_of_5ae99368_u_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_98e48396) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_24(mut cp_25: Tstd_Tuple2_98e48396, mut a0: Tstd_Tuple2_98e48396) -> Tstd_Ordering {
let mut t_26: Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>> = (Arc::new(|_p0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>>);
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_07de8b64| -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Arc<dyn Fn(Tstd_Tuple2_07de8b64) -> Tstd_Ordering>>);
t_26 = { (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Tstd_Ordering> { k_std_cmp_u8_a8bc51a4(_a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering>>) };
t_27 = k_std_Tuple2_cmp_0fb8e521(t_26);
t_28 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_29 = (&*(t_27))(t_28);
return k_std_cmp_array_408a4842_u(t_29, cp_25.f_0, a0.f_0);
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_4(mut a0: Tstrata_types_SummaryGroup) -> u8 {
return ((((0u64 as i64)) < (a0.f_1)) as u8);
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_8(mut a0: Tstrata_types_SummaryGroup) -> Tstd_Tuple2_98e48396 {
let mut t_12: Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>);
let mut t_13: Arc<Vec<Tstd_Tuple2_07de8b64>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Tuple2_07de8b64 { k_strata_kernel_summary_result_of_5ae99368_u_l_9(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Tuple2_07de8b64>) };
t_13 = Arc::new(Vec::<Tstd_Tuple2_07de8b64>::new());
t_14 = 0u64;
t_15 = (a0.f_0.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.summary.result_of");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(a0.f_0[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.summary.result_of", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
return Tstd_Tuple2_98e48396 { f_0: t_13, f_1: a0 };
}

pub fn k_strata_kernel_summary_result_of_5ae99368_u_l_9(mut a0: Tstrata_types_Value) -> Tstd_Tuple2_07de8b64 {
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Tuple2_07de8b64 = Tstd_Tuple2_07de8b64::__nm_zero();
t_10 = k_strata_kernel_types_Value_is_null_1f043704(a0.clone());
if (t_10) != 0 {
r_11 = k_strata_kernel_summary_result_of_5ae99368_u_kb7f8b3bc();
} else {
r_11 = Tstd_Tuple2_07de8b64 { f_0: 0u8, f_1: a0 };
}
return r_11;
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_3: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_9: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_12: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_13: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: Arc<String> = Arc::new(String::new());
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut x_22: u8 = 0u8;
let mut t_23: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_24: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_25: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_26: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_strata_kernel_summary_declared_36903441(a1.clone());
t_1 = k_std_map_entries_0733fae9(t_0);
t_2 = a2;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.summary.schema_change_needs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(t_3.f_0.clone())) };
x_9 = k_std_set_insert_cc1161f9_u(t_7, t_2, t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_12 = k_std_map_get_fde456ee_u(t_10, t_11, t_3.f_0);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(a0.clone(), v_13.clone());
t_15 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(a1.clone(), t_3.f_1.clone());
t_16 = __nm_seq(&*{t_14}, &*{t_15});
t_17 = k_strata_kernel_summary_eligibility_aee1c6dd_u(a0.clone(), v_13);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_18 = __f0;
r_20 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_19 = __f0;
r_20 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_21 = ((t_16) & (r_20));
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
if (x_22) != 0 {
r_26 = x_9;
} else {
t_23 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_24 = t_3.f_1.f_0;
t_25 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_24.f_1)) };
r_26 = k_std_set_insert_cc1161f9_u(t_23, x_9, t_25);
}
t_2 = r_26;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_5: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_6: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_13: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_14: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_15: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut v_16: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8, a1.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_31 = k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_30 = k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_summary_served_key_98acb0bd_u_kc709aa08();
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.served_key");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_10 = k_strata_types_AggregateId_eq_ff20ac64_u(t_6.f_0.clone(), a1.f_1.clone());
if (t_10) != 0 {
r_11 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_6)) };
} else {
r_11 = k_strata_kernel_summary_served_key_98acb0bd_u_kc709aa08();
}
r_13 = r_11;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_12 = __f0.clone();
r_13 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_13;
t_7 = (t_7).wrapping_add(1u64);
}
x_14 = t_5;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
r_29 = k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_15 = __f0;
{ let __nm_s = v_15.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_28 = k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_16 = __f0;
t_17 = k_std_map_size_233cef1c(a1.f_2);
t_18 = Big::S(0i64);
t_19 = __nm_beq(t_17, t_18);
t_20 = k_std_map_size_eae46d86(a1.f_3);
t_21 = Big::S(0i64);
t_22 = __nm_beq(t_20, t_21);
t_23 = ((t_19) & (t_22));
if (t_23) != 0 {
t_24 = a1.f_0.f_0;
t_25 = a1.f_1.f_0;
t_26 = k_strata_kernel_summary_key_fbce29db_u(t_24, t_25);
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_26)) };
} else {
r_27 = k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608();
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
r_30 = r_29;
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
return r_31;
}

fn k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608() -> Tstd_Option_ac72a09a { __nm_konst(5836701860165742617u64, "k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608", k_strata_kernel_summary_served_key_98acb0bd_u_k3c442608__nm_init) }

fn k_strata_kernel_summary_served_key_98acb0bd_u_kc709aa08__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_u_kc709aa08() -> Tstd_Option_414b82b7 { __nm_konst(2690492854846802918u64, "k_strata_kernel_summary_served_key_98acb0bd_u_kc709aa08", k_strata_kernel_summary_served_key_98acb0bd_u_kc709aa08__nm_init) }

pub fn k_strata_kernel_summary_types_of_0fb3112a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstrata_types_AggregateDef) -> Tstd_Map_a09e0c29 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut x_6: Arc<Vec<Tstd_Option_e67dac91>> = Arc::new(Vec::new());
let mut t_7: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_8: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_18: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut r_19: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut r_20: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.f_1);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = k_std_map_empty_7d07b3a5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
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
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_2.f_2.clone(), v_13.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_18 = t_8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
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

pub fn k_strata_kernel_summary_value_of_923bfef4_u(mut a0: Tstrata_types_AggregateKind, mut a1: Tstrata_kernel_summary_Acc) -> Tstrata_types_Result_ca7b3d99 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: i64 = 0i64;
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_13: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_24: i64 = 0i64;
let mut t_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_26: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_27: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut t_28: Big = Big::default();
let mut t_29: i128 = 0i128;
let mut t_30: u8 = 0u8;
let mut t_31: i128 = 0i128;
let mut x_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_42: i64 = 0i64;
let mut t_43: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_44: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_45: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut r_46: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut x_47: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: u8 = 0u8;
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_54: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_55: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut x_56: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_65: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_66: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
let mut r_67: Tstrata_types_Result_ca7b3d99 = Tstrata_types_Result_ca7b3d99::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
x_0 = __nm_bofs(((a1.f_0) as i128));
t_1 = k_strata_kernel_summary_value_of_923bfef4_u_k8266292c();
t_2 = __nm_blt(x_0.clone(), t_1);
t_3 = Big::S(9223372036854775807i64);
t_4 = __nm_blt(t_3, x_0.clone());
t_5 = ((t_2) | (t_4));
if (t_5) != 0 {
t_6 = k_strata_kernel_summary_value_of_923bfef4_u_kd85e3228();
t_7 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_8 = k_strata_kernel_summary_value_of_923bfef4_u_k49d79d22();
t_9 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_6, t_7, t_8);
r_13 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_9)) };
} else {
if (((__nm_blt(x_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_0.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_10 = ((__nm_btos(x_0)) as i64);
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_10)) };
t_12 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_11)) };
r_13 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_12)) };
}
r_67 = r_13;
}
__nm_Tstrata_types_AggregateKind::C1 => {
x_14 = __nm_bofs(((a1.f_2) as i128));
t_15 = k_strata_kernel_summary_value_of_923bfef4_u_k8266292c();
t_16 = __nm_blt(x_14.clone(), t_15);
t_17 = Big::S(9223372036854775807i64);
t_18 = __nm_blt(t_17, x_14.clone());
t_19 = ((t_16) | (t_18));
if (t_19) != 0 {
t_20 = k_strata_kernel_summary_value_of_923bfef4_u_kd85e3228();
t_21 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_22 = k_strata_kernel_summary_value_of_923bfef4_u_kb49984c0();
t_23 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_20, t_21, t_22);
r_27 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_23)) };
} else {
if (((__nm_blt(x_14.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_14.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_24 = ((__nm_btos(x_14)) as i64);
t_25 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_24)) };
t_26 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_25)) };
r_27 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_26)) };
}
r_67 = r_27;
}
__nm_Tstrata_types_AggregateKind::C2 => {
t_28 = Big::S(0i64);
if (((__nm_blt(t_28.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_28.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_29 = ((__nm_btos(t_28)) as i128);
t_30 = (((a1.f_1.clone()) == (t_29)) as u8);
if (t_30) != 0 {
r_46 = k_strata_kernel_summary_value_of_923bfef4_u_k694c2502();
} else {
if ((((a1.f_1.clone()) == ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((a1.f_2.clone()) == ((170141183460469231731687303715884105728u128 as i128))) as u8)) & ((((a1.f_1.clone()) == ((340282366920938463463374607431768211455u128 as i128))) as u8)))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_31 = ((a1.f_2) / (a1.f_1));
x_32 = __nm_bofs(((t_31) as i128));
t_33 = k_strata_kernel_summary_value_of_923bfef4_u_k8266292c();
t_34 = __nm_blt(x_32.clone(), t_33);
t_35 = Big::S(9223372036854775807i64);
t_36 = __nm_blt(t_35, x_32.clone());
t_37 = ((t_34) | (t_36));
if (t_37) != 0 {
t_38 = k_strata_kernel_summary_value_of_923bfef4_u_kd85e3228();
t_39 = k_strata_kernel_aggregates_SUM_OVERFLOW_24c413fd(0u8);
t_40 = k_strata_kernel_summary_value_of_923bfef4_u_kecfc790f();
t_41 = k_strata_kernel_aggregates_refusal_864b78ef_u(t_38, t_39, t_40);
r_45 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C1(t_41)) };
} else {
if (((__nm_blt(x_32.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_32.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_42 = ((__nm_btos(x_32)) as i64);
t_43 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_42)) };
t_44 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_43)) };
r_45 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_44)) };
}
r_46 = r_45;
}
r_67 = r_46;
}
__nm_Tstrata_types_AggregateKind::C3 => {
x_47 = k_std_map_keys_1fd3cafd(a1.f_3);
t_48 = __nm_bofu((((x_47.len() as u64)) as u128));
t_49 = Big::S(0i64);
t_50 = __nm_beq(t_48, t_49);
if (t_50) != 0 {
r_55 = k_strata_kernel_summary_value_of_923bfef4_u_k694c2502();
} else {
t_51 = Big::S(0i64);
t_52 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (__nm_ble(t_52, t_51.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_53 = {x_47}[__nm_ix(((__nm_btos(t_51)) as u64))].clone();
t_54 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_53)) };
r_55 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_54)) };
}
r_67 = r_55;
}
__nm_Tstrata_types_AggregateKind::C4 => {
x_56 = k_std_map_keys_1fd3cafd(a1.f_3);
t_57 = __nm_bofu((((x_56.len() as u64)) as u128));
t_58 = Big::S(0i64);
t_59 = __nm_beq(t_57, t_58);
if (t_59) != 0 {
r_66 = k_strata_kernel_summary_value_of_923bfef4_u_k694c2502();
} else {
t_60 = __nm_bofu((((x_56.len() as u64)) as u128));
t_61 = Big::S(1i64);
t_62 = __nm_bsub(t_60, t_61);
t_63 = __nm_bofu((((x_56.len() as u64)) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.kernel.summary.value_of", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_64 = {x_56}[__nm_ix(((__nm_btos(t_62)) as u64))].clone();
t_65 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_64)) };
r_66 = Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_65)) };
}
r_67 = r_66;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_67 = k_strata_kernel_summary_value_of_923bfef4_u_k694c2502();
}
_ => {
__nm_trap();
}
}
}
return r_67;
}

fn k_strata_kernel_summary_value_of_923bfef4_u_k49d79d22__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("a count")), &*{Arc::new(String::from(" does not fit the type of its field"))});
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u_k49d79d22() -> Arc<String> { __nm_konst(3083230809617913417u64, "k_strata_kernel_summary_value_of_923bfef4_u_k49d79d22", k_strata_kernel_summary_value_of_923bfef4_u_k49d79d22__nm_init) }

fn k_strata_kernel_summary_value_of_923bfef4_u_k694c2502__nm_init() -> Tstrata_types_Result_ca7b3d99 {
let mut t_0: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
return Tstrata_types_Result_ca7b3d99 { v: Arc::new(__nm_Tstrata_types_Result_ca7b3d99::C0(t_0)) };
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u_k694c2502() -> Tstrata_types_Result_ca7b3d99 { __nm_konst(430828349633796123u64, "k_strata_kernel_summary_value_of_923bfef4_u_k694c2502", k_strata_kernel_summary_value_of_923bfef4_u_k694c2502__nm_init) }

fn k_strata_kernel_summary_value_of_923bfef4_u_k8266292c__nm_init() -> Big {
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u_k8266292c() -> Big { __nm_konst(1356169008910782489u64, "k_strata_kernel_summary_value_of_923bfef4_u_k8266292c", k_strata_kernel_summary_value_of_923bfef4_u_k8266292c__nm_init) }

fn k_strata_kernel_summary_value_of_923bfef4_u_kb49984c0__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("a sum")), &*{Arc::new(String::from(" does not fit the type of its field"))});
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u_kb49984c0() -> Arc<String> { __nm_konst(3726244521072570027u64, "k_strata_kernel_summary_value_of_923bfef4_u_kb49984c0", k_strata_kernel_summary_value_of_923bfef4_u_kb49984c0__nm_init) }

fn k_strata_kernel_summary_value_of_923bfef4_u_kd85e3228__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u_kd85e3228() -> Tstrata_types_ErrorKind { __nm_konst(11988481980572703757u64, "k_strata_kernel_summary_value_of_923bfef4_u_kd85e3228", k_strata_kernel_summary_value_of_923bfef4_u_kd85e3228__nm_init) }

fn k_strata_kernel_summary_value_of_923bfef4_u_kecfc790f__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("an average")), &*{Arc::new(String::from(" does not fit the type of its field"))});
}

pub fn k_strata_kernel_summary_value_of_923bfef4_u_kecfc790f() -> Arc<String> { __nm_konst(10888967664807992018u64, "k_strata_kernel_summary_value_of_923bfef4_u_kecfc790f", k_strata_kernel_summary_value_of_923bfef4_u_kecfc790f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b__nm_init() -> Arc<String> {
return Arc::new(String::from("retype field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b() -> Arc<String> { __nm_konst(15778955837556273001u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b", k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b__nm_init) }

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

fn k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41__nm_init() -> Arc<String> {
return Arc::new(String::from(" along "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41() -> Arc<String> { __nm_konst(5582334576177042874u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41", k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f() -> Tstd_Option_eb5e3c8e { __nm_konst(7786168966237674590u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f", k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3__nm_init() -> Tstd_Option_ebc7eed1 {
return Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3() -> Tstd_Option_ebc7eed1 { __nm_konst(4333390233001936894u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3", k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae__nm_init() -> Arc<String> {
return Arc::new(String::from("define workflow "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae() -> Arc<String> { __nm_konst(5223780544236245199u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae", k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae__nm_init) }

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

fn k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7__nm_init() -> Arc<String> {
return Arc::new(String::from("move field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7() -> Arc<String> { __nm_konst(13737336692425792752u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7", k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5__nm_init() -> Tstd_Option_c9be13ba {
return Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5() -> Tstd_Option_c9be13ba { __nm_konst(18277211580210233079u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5", k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f() -> Tstd_Option_e247e6e2 { __nm_konst(13904454038938685408u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f", k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8__nm_init() -> Arc<String> {
return Arc::new(String::from("remove operation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8() -> Arc<String> { __nm_konst(1605939236293033284u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8", k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce__nm_init() -> Arc<String> {
return Arc::new(String::from("define query "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce() -> Arc<String> { __nm_konst(2987682903684287913u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce", k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce__nm_init) }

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

fn k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14__nm_init() -> Arc<String> {
return Arc::new(String::from("define view "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14() -> Arc<String> { __nm_konst(15309258600926626180u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14", k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14__nm_init) }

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

fn k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1__nm_init() -> Arc<String> {
return Arc::new(String::from("define policy "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1() -> Arc<String> { __nm_konst(5425497517278050615u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1", k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea__nm_init() -> Arc<String> {
return Arc::new(String::from("define operation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea() -> Arc<String> { __nm_konst(12925434570626730591u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea", k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference"));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98() -> Arc<String> { __nm_konst(17971860623258720556u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98", k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98__nm_init) }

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

pub fn k_strata_kernel_transition_field_needs_1e1a2bd2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_434a496e, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_53439446) -> Tstd_Set_434a496e {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_5: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_17: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_18: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_19: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_20: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_22: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_23: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_29: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_30: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_31: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_32: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_34: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_35: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_40: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_41: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut v_45: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_53: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut r_54: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut r_55: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_56: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_58: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_59: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_60: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_60 = a1;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_2 = __f0;
t_3 = k_std_map_entries_53c3aff2(a3.clone());
t_4 = a1;
t_6 = 0u64;
t_7 = (t_3.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_3[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_57f6cd71_u(t_9, v_2.f_2.clone(), t_5.f_0.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_31 = t_4;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_11 = __f0;
t_12 = k_strata_kernel_types_Value_is_null_1f043704(t_5.f_1.clone());
t_13 = ((t_12) ^ (1u8));
t_14 = ((v_11.f_4) & (t_13));
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_16 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a2.clone(), t_5.f_0, t_5.f_1.clone())) };
r_17 = k_std_set_insert_cc1161f9_u(t_15, t_4, t_16);
} else {
r_17 = t_4;
}
x_18 = r_17;
t_19 = k_strata_kernel_types_FieldType_ref_target_01044950(v_11.f_2);
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_29 = x_18;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_types_refs_in_8ba8161a(t_5.f_1);
t_22 = x_18;
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_28 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_20.f_0.clone(), t_23)) };
t_22 = k_std_set_insert_cc1161f9_u(t_27, t_22, t_28);
t_24 = (t_24).wrapping_add(1u64);
}
r_29 = t_22;
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
r_31 = x_30;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_31;
t_6 = (t_6).wrapping_add(1u64);
}
x_32 = t_4;
t_33 = k_strata_kernel_definitions_uniques_78652d1e(v_2);
t_34 = x_32;
t_36 = 0u64;
t_37 = (t_33.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_33[__nm_ix(t_36)].clone();
t_39 = k_strata_kernel_transition_field_needs_1e1a2bd2_u_kf4a7887e();
t_40 = t_39;
t_42 = 0u64;
t_43 = (t_35.f_1.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_35.f_1[__nm_ix(t_42)].clone();
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_55 = k_strata_kernel_transition_field_needs_1e1a2bd2_u_k43ca55a7();
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_47 = k_std_map_get_3d9cea3a_u(t_46, a3.clone(), t_41.clone());
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_54 = k_strata_kernel_transition_field_needs_1e1a2bd2_u_k43ca55a7();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_48 = __f0;
t_49 = k_strata_kernel_types_Value_is_null_1f043704(v_48.clone());
t_50 = ((t_49) ^ (1u8));
if (t_50) != 0 {
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = k_std_map_insert_a112722b_u(t_51, v_45, t_41, v_48);
r_53 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_52)) };
} else {
r_53 = k_strata_kernel_transition_field_needs_1e1a2bd2_u_k43ca55a7();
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
t_40 = r_55;
t_42 = (t_42).wrapping_add(1u64);
}
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_59 = t_34;
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_56 = __f0;
t_57 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_58 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C4(a2.clone(), v_56)) };
r_59 = k_std_set_insert_cc1161f9_u(t_57, t_34, t_58);
}
_ => {
__nm_trap();
}
}
}
t_34 = r_59;
t_36 = (t_36).wrapping_add(1u64);
}
r_60 = t_34;
}
_ => {
__nm_trap();
}
}
}
return r_60;
}

fn k_strata_kernel_transition_field_needs_1e1a2bd2_u_k43ca55a7__nm_init() -> Tstd_Option_d7450b5e {
return Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
}

pub fn k_strata_kernel_transition_field_needs_1e1a2bd2_u_k43ca55a7() -> Tstd_Option_d7450b5e { __nm_konst(15667060566855743164u64, "k_strata_kernel_transition_field_needs_1e1a2bd2_u_k43ca55a7", k_strata_kernel_transition_field_needs_1e1a2bd2_u_k43ca55a7__nm_init) }

fn k_strata_kernel_transition_field_needs_1e1a2bd2_u_kf4a7887e__nm_init() -> Tstd_Option_d7450b5e {
let mut t_0: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_empty_4af37d18();
return Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_0)) };
}

pub fn k_strata_kernel_transition_field_needs_1e1a2bd2_u_kf4a7887e() -> Tstd_Option_d7450b5e { __nm_konst(2110533099263892007u64, "k_strata_kernel_transition_field_needs_1e1a2bd2_u_kf4a7887e", k_strata_kernel_transition_field_needs_1e1a2bd2_u_kf4a7887e__nm_init) }

fn k_strata_kernel_transition_needs_dd0853ce_u_k71a28610__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_transition_needs_dd0853ce_u_k71a28610() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(6743568124122175849u64, "k_strata_kernel_transition_needs_dd0853ce_u_k71a28610", k_strata_kernel_transition_needs_dd0853ce_u_k71a28610__nm_init) }

