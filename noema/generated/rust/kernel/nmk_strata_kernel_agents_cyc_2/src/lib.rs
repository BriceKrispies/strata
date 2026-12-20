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
pub struct Tstd_Map_b4bd2290 {
pub f_0: Arc<Vec<Tstd_Tuple2_b38f3760>>,
}

impl Tstd_Map_b4bd2290 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } }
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
pub struct Tstd_Set_af8caed9 {
pub f_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Set_af8caed9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple2_b38f3760 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstrata_kernel_dependencies_Reads,
}

impl Tstd_Tuple2_b38f3760 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b38f3760 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) } }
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
pub enum __nm_Tstrata_kernel_rewrite_Read {
C0(Tstd_Tuple2_8f02d251),
C1(Tstd_Tuple2_8f02d251, Tstd_Tuple2_8f02d251),
}
#[derive(Clone)]
pub struct Tstrata_kernel_rewrite_Read { pub v: Arc<__nm_Tstrata_kernel_rewrite_Read> }

impl Tstrata_kernel_rewrite_Read {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") } })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rewrite_Sub {
pub f_0: Tstrata_types_SchemaChange,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstrata_kernel_rewrite_Sub {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rewrite_Sub { f_0: Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Arc::<str>::from(""))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_af8d8444 {
C0(Arc<Vec<Tstrata_kernel_dependencies_DependentId>>),
C1(Arc<str>),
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
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_bbbc54a1 { pub v: Arc<__nm_Tstrata_types_Result_bbbc54a1> }

impl Tstrata_types_Result_bbbc54a1 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(Tstd_Tuple2_4e5103a2 { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } })) } }
}

pub fn k_std_array_all_30c02516_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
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

pub fn k_std_array_bsearch_e8d11e15_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_e5d2a040_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_eee6da52_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_0eec188a_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_0eec188a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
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

pub fn k_std_array_bsearch_go_e5d2a040_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_b38f3760| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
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

pub fn k_std_array_concat_91950606_u(mut a0: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a1: Arc<Vec<Tstd_Tuple2_b38f3760>>) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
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

pub fn k_std_array_concat_ad94fd56_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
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

pub fn k_std_array_filter_c2822460_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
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

pub fn k_std_array_insert_at_1ccbc98a_u(mut a0: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a1: Big, mut a2: Tstd_Tuple2_b38f3760) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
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
return k_std_array_concat_91950606_u(t_3, t_7);
}

pub fn k_std_array_insert_at_39ed1940_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Big, mut a2: Tstrata_kernel_dependencies_DependentId) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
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
return k_std_array_concat_ad94fd56_u(t_3, t_7);
}

pub fn k_std_array_remove_at_6c2a93c6_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Big) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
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
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_ad94fd56_u(t_2, t_10);
}

pub fn k_std_fst_d6543679(mut a0: Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0.clone();
}

fn k_std_map_empty_cf5e5422__nm_init() -> Tstd_Map_b4bd2290 {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_b38f3760>::new());
return Tstd_Map_b4bd2290 { f_0: t_0 };
}

pub fn k_std_map_empty_cf5e5422() -> Tstd_Map_b4bd2290 {
thread_local! { static __NM_C: Tstd_Map_b4bd2290 = k_std_map_empty_cf5e5422__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_1e9d8282(mut a0: Tstd_Map_b4bd2290) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_38f59e90_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Option_4c40ffcd {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_6: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_7: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
x_0 = k_std_map_search_eeaf3ef7_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_1e9d8282(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_4c40ffcd { v: Arc::new(__nm_Tstd_Option_4c40ffcd::C1(t_6)) };
} else {
r_7 = Tstd_Option_4c40ffcd { v: Arc::new(__nm_Tstd_Option_4c40ffcd::C0) };
}
return r_7;
}

pub fn k_std_map_insert_f647b98f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstrata_kernel_dependencies_Reads) -> Tstd_Map_b4bd2290 {
let mut x_0: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_1e9d8282(a1.clone());
x_1 = k_std_map_search_eeaf3ef7_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_b38f3760 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_b38f3760 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_1ccbc98a_u(x_0, t_8, t_9);
}
return Tstd_Map_b4bd2290 { f_0: r_10 };
}

pub fn k_std_map_search_eeaf3ef7_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_b38f3760| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_b38f3760| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_d6543679(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_1e9d8282(a1);
return k_std_array_bsearch_e8d11e15_u(a0, t_0, t_1, a2);
}

pub fn k_std_set_elements_1e0e2f82(mut a0: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return a0.f_0.clone();
}

fn k_std_set_empty_d71be67b__nm_init() -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
return Tstd_Set_af8caed9 { f_0: t_0 };
}

pub fn k_std_set_empty_d71be67b() -> Tstd_Set_af8caed9 {
thread_local! { static __NM_C: Tstd_Set_af8caed9 = k_std_set_empty_d71be67b__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_set_has_e18df56a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_2: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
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
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_insert_a9d5ad60_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = k_std_set_elements_1e0e2f82(a1.clone());
x_3 = k_std_array_bsearch_eee6da52_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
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

pub fn k_std_set_remove_878118dc_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Set_af8caed9 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_8: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_remove_878118dc_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = k_std_set_elements_1e0e2f82(a1.clone());
x_3 = k_std_array_bsearch_eee6da52_u(a0, t_1, t_2, a2);
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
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
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_1e0e2f82(a0);
return __nm_bofu((((t_0.len() as u64)) as u128));
}

pub fn k_strata_kernel_capabilities_apply_define_3e7651a4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityDef) -> Tstd_Tuple2_9bbf397c {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut r_2: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_3: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_6: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_7: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_11: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_12: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_13: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_14: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_15: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_16: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_17: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_18: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_19: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_20: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_21: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_22: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_23: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_24: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_25: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_26: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_27: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_28: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_29: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_30: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_31: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_32: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_33: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_34: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_35: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_2 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_5 = a1.f_0.clone();
x_6 = k_std_map_insert_5775c0c6_u(t_4, x_3, t_5, a1.clone());
t_7 = a1.f_0.clone();
x_8 = t_7.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("define capability ")), &*(x_8));
t_10 = a0.f_0.clone();
t_11 = a0.f_1.clone();
t_12 = a0.f_2.clone();
t_13 = a0.f_3.clone();
t_14 = a0.f_4.clone();
t_15 = a0.f_5.clone();
t_16 = a0.f_6.clone();
t_17 = a0.f_7.clone();
t_18 = a0.f_8.clone();
t_19 = a0.f_9.clone();
t_20 = a0.f_10.clone();
t_21 = a0.f_11.clone();
t_22 = a0.f_12.clone();
t_23 = a0.f_13.clone();
t_24 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C1(x_6)) };
t_25 = a0.f_15.clone();
t_26 = a0.f_16.clone();
t_27 = a0.f_17.clone();
t_28 = a0.f_18.clone();
t_29 = a0.f_19.clone();
t_30 = a0.f_20.clone();
t_31 = a0.f_21.clone();
t_32 = a0.f_22.clone();
t_33 = a0.f_23.clone();
t_34 = a0.f_24.clone();
t_35 = Tstrata_types_TenantSchema { f_0: t_10, f_1: t_11, f_2: t_12, f_3: t_13, f_4: t_14, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18, f_9: t_19, f_10: t_20, f_11: t_21, f_12: t_22, f_13: t_23, f_14: t_24, f_15: t_25, f_16: t_26, f_17: t_27, f_18: t_28, f_19: t_29, f_20: t_30, f_21: t_31, f_22: t_32, f_23: t_33, f_24: t_34 };
return Tstd_Tuple2_9bbf397c { f_0: t_9, f_1: t_35 };
}

pub fn k_strata_kernel_capabilities_apply_remove_3d6bf36a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_CapabilityName) -> Tstd_Tuple2_19b4253f {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut r_2: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_3: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut x_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>);
let mut x_7: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut x_13: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut x_19: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_20: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_21: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_22: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_23: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_24: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_25: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_26: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_27: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_28: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_29: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_30: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_31: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_32: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_33: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_34: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_35: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_36: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_37: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_38: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_39: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_40: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_41: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_42: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_43: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_44: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_2 = k_std_map_empty_c595c352();
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
x_5 = k_std_map_has_0c120a9d_u(t_4, x_3.clone(), a1.clone());
t_6 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_a066a0de_u(t_6, x_3, a1.clone());
t_8 = k_std_map_size_130262b0(x_7.clone());
t_9 = Big::S(0i64);
x_10 = __nm_beq(t_8, t_9);
t_11 = ((x_10) ^ (1u8));
if (t_11) != 0 {
r_12 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C1(x_7)) };
} else {
r_12 = Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) };
}
x_13 = r_12;
if (x_5) != 0 {
t_14 = a1.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("remove capability ")), &*(t_14));
r_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_15)) };
} else {
t_16 = a1.f_0.clone();
t_17 = __nm_cat(&*(Arc::<str>::from("no capability ")), &*(t_16));
r_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
}
x_19 = r_18;
t_20 = a0.f_0.clone();
t_21 = a0.f_1.clone();
t_22 = a0.f_2.clone();
t_23 = a0.f_3.clone();
t_24 = a0.f_4.clone();
t_25 = a0.f_5.clone();
t_26 = a0.f_6.clone();
t_27 = a0.f_7.clone();
t_28 = a0.f_8.clone();
t_29 = a0.f_9.clone();
t_30 = a0.f_10.clone();
t_31 = a0.f_11.clone();
t_32 = a0.f_12.clone();
t_33 = a0.f_13.clone();
t_34 = a0.f_15.clone();
t_35 = a0.f_16.clone();
t_36 = a0.f_17.clone();
t_37 = a0.f_18.clone();
t_38 = a0.f_19.clone();
t_39 = a0.f_20.clone();
t_40 = a0.f_21.clone();
t_41 = a0.f_22.clone();
t_42 = a0.f_23.clone();
t_43 = a0.f_24.clone();
t_44 = Tstrata_types_TenantSchema { f_0: t_20, f_1: t_21, f_2: t_22, f_3: t_23, f_4: t_24, f_5: t_25, f_6: t_26, f_7: t_27, f_8: t_28, f_9: t_29, f_10: t_30, f_11: t_31, f_12: t_32, f_13: t_33, f_14: x_13, f_15: t_34, f_16: t_35, f_17: t_36, f_18: t_37, f_19: t_38, f_20: t_39, f_21: t_40, f_22: t_41, f_23: t_42, f_24: t_43 };
return Tstd_Tuple2_19b4253f { f_0: x_19, f_1: t_44 };
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad(mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_DependencyGraph {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_3: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_9: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_10: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_14: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_15: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_16: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_18: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_19: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_20: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_23: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_24: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_25: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_27: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_33: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_34: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_35: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_36: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_39: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_40: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_41: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_46: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_48: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_50: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_51: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut t_55: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_56: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_57: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_58: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_59: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_63: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_64: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_65: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_66: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_67: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_70: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_73: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_74: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_75: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_76: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_80: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_81: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_82: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_83: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_86: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_90: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_91: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_92: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_93: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_98: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_99: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_102: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_103: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_104: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_105: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_109: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_110: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_111: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_112: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_113: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_115: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_116: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_118: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_119: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_120: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_121: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_122: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_125: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_126: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_127: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_128: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_129: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_131: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_132: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_136: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_137: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_138: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_139: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_141: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_142: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_143: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_144: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_145: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_147: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_148: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_149: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_150: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_151: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_152: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_153: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_154: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_156: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_157: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_158: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_159: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_160: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_161: u64 = 0u64;
let mut t_162: u64 = 0u64;
let mut t_164: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_166: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_167: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_168: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_169: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_170: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_171: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_173: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_174: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_175: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_176: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_177: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_178: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_179: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_180: u64 = 0u64;
let mut t_181: u64 = 0u64;
let mut t_183: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_185: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_186: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_187: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_188: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_189: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_190: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_191: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_193: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_194: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_195: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_196: u64 = 0u64;
let mut t_197: u64 = 0u64;
let mut t_199: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_200: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_201: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_202: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_203: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_204: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_205: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_206: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_207: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_208: u64 = 0u64;
let mut t_209: u64 = 0u64;
let mut t_211: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_212: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_213: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_214: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_215: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_216: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_218: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_219: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_220: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_221: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_222: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_223: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_225: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_226: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_227: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_228: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_229: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_230: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_231: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_232: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_235: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_236: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_237: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_238: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_239: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_241: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_242: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_244: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_245: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_246: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_247: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_248: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_249: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_250: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_251: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_252: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_253: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_254: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_255: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_256: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_257: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_258: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_259: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_260: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_261: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_262: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_263: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_264: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_265: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_266: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_267: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_268: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_269: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_270: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_271: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_272: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_273: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_274: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_275: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_276: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_277: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_278: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_279: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_280: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_281: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_282: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_283: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_284: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_285: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_286: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_287: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_288: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_289: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_290: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_291: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_292: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_293: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_294: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_295: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_296: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_297: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_298: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_299: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_300: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_301: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_302: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_303: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_304: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_305: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_306: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_307: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_308: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_309: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_310: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_311: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_312: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_313: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_314: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_315: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_316: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_317: u64 = 0u64;
let mut t_318: u64 = 0u64;
let mut t_320: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_321: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_322: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_323: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_324: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_325: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_326: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_327: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_328: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_329: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_330: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_331: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_332: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_333: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_334: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_335: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_336: u64 = 0u64;
let mut t_337: u64 = 0u64;
let mut t_339: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_340: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_341: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_342: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_343: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_344: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_345: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_346: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_347: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_348: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_349: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_350: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_351: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_352: u64 = 0u64;
let mut t_353: u64 = 0u64;
let mut t_355: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_356: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_357: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_358: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_359: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_360: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_361: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_362: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_363: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_364: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_365: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_366: u64 = 0u64;
let mut t_367: u64 = 0u64;
let mut t_369: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_370: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_371: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_372: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_373: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_374: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_375: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_376: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_377: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_378: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_379: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_380: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_381: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_382: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_383: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_384: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_385: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_386: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_387: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_388: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_389: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_390: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_391: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut v_392: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_393: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_394: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_395: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_396: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_397: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_398: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_399: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_400: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_401: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_402: u64 = 0u64;
let mut t_403: u64 = 0u64;
let mut t_405: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_406: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_407: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_408: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_409: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_410: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_411: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_412: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_413: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_414: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_415: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_416: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_417: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_418: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_419: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_420: u64 = 0u64;
let mut t_421: u64 = 0u64;
let mut t_423: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_424: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_425: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_426: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_427: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_428: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_429: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_430: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_431: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_432: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_433: u64 = 0u64;
let mut t_434: u64 = 0u64;
let mut t_436: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_437: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_438: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_439: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_440: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_441: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_442: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_443: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_444: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_445: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_446: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_447: u64 = 0u64;
let mut t_448: u64 = 0u64;
let mut t_450: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_451: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_452: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_453: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_454: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_455: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_456: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_457: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_458: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_459: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_460: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_461: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_462: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_463: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_464: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_465: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_466: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_467: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_468: u64 = 0u64;
let mut t_469: u64 = 0u64;
let mut t_471: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_472: Arc<str> = Arc::<str>::from("");
let mut x_473: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_474: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_475: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_476: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_477: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_478: u64 = 0u64;
let mut t_479: u64 = 0u64;
let mut t_481: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_482: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_483: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_484: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_485: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_486: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_487: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_488: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_489: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_490: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_491: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_492: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_493: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_494: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_495: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_496: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_497: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_498: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_499: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_500: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_501: u64 = 0u64;
let mut t_502: u64 = 0u64;
let mut t_504: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_505: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_506: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_507: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_508: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_509: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_510: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_511: u64 = 0u64;
let mut t_512: u64 = 0u64;
let mut t_514: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_515: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_516: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_517: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_518: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
let mut t_519: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_520: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_521: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_522: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_523: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_524: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_525: u64 = 0u64;
let mut t_526: u64 = 0u64;
let mut t_528: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_529: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_530: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_531: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_532: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_533: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_534: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_535: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_536: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_537: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_538: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_539: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_540: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_541: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_542: u64 = 0u64;
let mut t_543: u64 = 0u64;
let mut t_545: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_546: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_547: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_548: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_549: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_550: u64 = 0u64;
let mut t_551: u64 = 0u64;
let mut t_553: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_554: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_555: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_556: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_557: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_558: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_559: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_560: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_561: u64 = 0u64;
let mut t_562: u64 = 0u64;
let mut t_564: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_565: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_566: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_567: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_568: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_569: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_570: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_571: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_572: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_573: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_574: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_575: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_576: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_577: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_578: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_579: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_580: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_581: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_582: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_583: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_584: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_585: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_586: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_587: Arc<str> = Arc::<str>::from("");
let mut v_588: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_589: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_590: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_591: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_592: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_593: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_594: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_595: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_596: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_597: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_598: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_599: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_600: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_601: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_602: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_603: Arc<str> = Arc::<str>::from("");
let mut v_604: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_605: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_606: Arc<str> = Arc::<str>::from("");
let mut t_607: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_608: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_609: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_610: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_611: u64 = 0u64;
let mut t_612: u64 = 0u64;
let mut t_614: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_615: u8 = 0u8;
let mut t_619: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>);
let mut t_620: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_621: u8 = 0u8;
let mut t_622: u8 = 0u8;
let mut t_623: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_624: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_625: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_626: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_627: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_628: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_629: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_630: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_631: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_632: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_633: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_634: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_635: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_636: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_637: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_638: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_639: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_640: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_641: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_642: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_643: u64 = 0u64;
let mut t_644: u64 = 0u64;
let mut t_646: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_647: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_648: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_649: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_650: Arc<Vec<Tstrata_types_AutomationStepDef>> = Arc::new(Vec::new());
let mut t_651: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_652: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_653: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_654: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_655: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_656: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_657: u64 = 0u64;
let mut t_658: u64 = 0u64;
let mut t_660: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_661: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_662: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_663: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_664: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_665: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_666: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_667: u64 = 0u64;
let mut t_668: u64 = 0u64;
let mut t_670: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_671: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_672: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_673: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_674: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_675: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_676: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_677: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_678: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_679: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_680: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_681: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_682: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_683: u64 = 0u64;
let mut t_684: u64 = 0u64;
let mut t_686: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_687: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_688: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_689: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_690: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_691: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_692: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_693: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_694: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_695: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_696: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_697: Arc<str> = Arc::<str>::from("");
let mut v_698: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_699: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_700: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_701: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_702: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_703: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_704: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_705: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_706: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_707: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_708: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_709: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_710: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_711: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_712: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_713: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_714: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_715: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_716: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_717: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_718: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_719: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_720: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_721: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_722: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_723: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_724: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_725: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_726: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_727: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_728: u32 = 0u32;
let mut v_729: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_730: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_731: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_732: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_733: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_734: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_735: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_736: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_737: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut v_738: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_739: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_740: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_741: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_742: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = k_std_map_empty_cf5e5422();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_6.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_9 = k_std_set_empty_a40026b3();
t_10 = k_std_set_empty_3e935d9a();
t_11 = k_std_set_empty_d71be67b();
r_18 = Tstrata_kernel_dependencies_Reads { f_0: t_9, f_1: t_10, f_2: t_11 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_std_set_empty_a40026b3();
t_14 = k_std_set_empty_3e935d9a();
t_15 = k_std_set_empty_d71be67b();
t_16 = Tstrata_kernel_dependencies_Reads { f_0: t_13, f_1: t_14, f_2: t_15 };
t_17 = t_4.f_0.clone();
r_18 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_16, t_17, v_12);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = t_4.f_7.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_23 = x_19;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_21 = __f0.clone();
t_22 = t_4.f_0.clone();
r_23 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_19, t_22, v_21);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = t_4.f_9.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_33 = x_24;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_26 = __f0.clone();
t_27 = x_24;
t_29 = 0u64;
t_30 = (v_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = v_26[__nm_ix(t_29)].clone();
t_32 = t_4.f_0.clone();
t_27 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_27, t_32, t_28);
t_29 = (t_29).wrapping_add(1u64);
}
r_33 = t_27;
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = t_4.f_5.clone();
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_39 = x_34;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_36 = __f0.clone();
t_37 = t_4.f_0.clone();
t_38 = v_36.f_0.clone();
r_39 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_34, t_37, t_38);
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = x_40.f_1.clone();
t_42 = k_std_set_size_5167944a(t_41);
t_43 = Big::S(0i64);
t_44 = __nm_beq(t_42, t_43);
if (t_44) != 0 {
t_45 = k_strata_kernel_definitions_uniques_78652d1e(t_4.clone());
t_46 = t_4.f_3.clone();
t_47 = k_std_map_values_8ee93d36(t_46);
t_48 = t_4.f_2.clone();
t_49 = k_std_map_values_e3472a93(t_48);
t_50 = t_3;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
t_55 = t_51.f_9.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_56 = t_51.f_6.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_57 = t_51.f_2.clone();
t_58 = k_strata_kernel_types_FieldType_ref_target_01044950(t_57);
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_70 = t_50;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_59 = __f0.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_61 = t_4.f_0.clone();
t_62 = t_51.f_0.clone();
t_63 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_61, t_62)) };
t_64 = k_std_set_empty_a40026b3();
t_65 = k_std_set_empty_3e935d9a();
t_66 = k_std_set_empty_d71be67b();
t_67 = Tstrata_kernel_dependencies_Reads { f_0: t_64, f_1: t_65, f_2: t_66 };
t_68 = v_59.f_0.clone();
t_69 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_67, t_68);
r_70 = k_std_map_insert_f647b98f_u(t_60, t_50, t_63, t_69);
}
_ => {
__nm_trap();
}
}
}
r_99 = r_70;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_71 = __f0.clone();
t_72 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_73 = t_51.f_2.clone();
t_74 = k_strata_kernel_types_FieldType_ref_target_01044950(t_73);
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_86 = t_50;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_75 = __f0.clone();
t_76 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_77 = t_4.f_0.clone();
t_78 = t_51.f_0.clone();
t_79 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_77, t_78)) };
t_80 = k_std_set_empty_a40026b3();
t_81 = k_std_set_empty_3e935d9a();
t_82 = k_std_set_empty_d71be67b();
t_83 = Tstrata_kernel_dependencies_Reads { f_0: t_80, f_1: t_81, f_2: t_82 };
t_84 = v_75.f_0.clone();
t_85 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_83, t_84);
r_86 = k_std_map_insert_f647b98f_u(t_76, t_50, t_79, t_85);
}
_ => {
__nm_trap();
}
}
}
t_87 = t_4.f_0.clone();
t_88 = t_51.f_0.clone();
t_89 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_87, t_88)) };
t_90 = k_std_set_empty_a40026b3();
t_91 = k_std_set_empty_3e935d9a();
t_92 = k_std_set_empty_d71be67b();
t_93 = Tstrata_kernel_dependencies_Reads { f_0: t_90, f_1: t_91, f_2: t_92 };
t_94 = t_4.f_0.clone();
t_95 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_93, t_94);
t_96 = t_4.f_0.clone();
t_97 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_96)) };
t_98 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_95, a0.clone(), t_97, v_71);
r_99 = k_std_map_insert_f647b98f_u(t_72, r_86, t_89, t_98);
}
_ => {
__nm_trap();
}
}
}
r_158 = r_99;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_100 = __f0.clone();
t_101 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_102 = t_51.f_6.clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_103 = t_51.f_2.clone();
t_104 = k_strata_kernel_types_FieldType_ref_target_01044950(t_103);
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_116 = t_50;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_105 = __f0.clone();
t_106 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_107 = t_4.f_0.clone();
t_108 = t_51.f_0.clone();
t_109 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_107, t_108)) };
t_110 = k_std_set_empty_a40026b3();
t_111 = k_std_set_empty_3e935d9a();
t_112 = k_std_set_empty_d71be67b();
t_113 = Tstrata_kernel_dependencies_Reads { f_0: t_110, f_1: t_111, f_2: t_112 };
t_114 = v_105.f_0.clone();
t_115 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_113, t_114);
r_116 = k_std_map_insert_f647b98f_u(t_106, t_50, t_109, t_115);
}
_ => {
__nm_trap();
}
}
}
r_145 = r_116;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_117 = __f0.clone();
t_118 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_119 = t_51.f_2.clone();
t_120 = k_strata_kernel_types_FieldType_ref_target_01044950(t_119);
{ let __nm_s = t_120;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_132 = t_50;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_121 = __f0.clone();
t_122 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_123 = t_4.f_0.clone();
t_124 = t_51.f_0.clone();
t_125 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_123, t_124)) };
t_126 = k_std_set_empty_a40026b3();
t_127 = k_std_set_empty_3e935d9a();
t_128 = k_std_set_empty_d71be67b();
t_129 = Tstrata_kernel_dependencies_Reads { f_0: t_126, f_1: t_127, f_2: t_128 };
t_130 = v_121.f_0.clone();
t_131 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_129, t_130);
r_132 = k_std_map_insert_f647b98f_u(t_122, t_50, t_125, t_131);
}
_ => {
__nm_trap();
}
}
}
t_133 = t_4.f_0.clone();
t_134 = t_51.f_0.clone();
t_135 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_133, t_134)) };
t_136 = k_std_set_empty_a40026b3();
t_137 = k_std_set_empty_3e935d9a();
t_138 = k_std_set_empty_d71be67b();
t_139 = Tstrata_kernel_dependencies_Reads { f_0: t_136, f_1: t_137, f_2: t_138 };
t_140 = t_4.f_0.clone();
t_141 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_139, t_140);
t_142 = t_4.f_0.clone();
t_143 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_142)) };
t_144 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_141, a0.clone(), t_143, v_117);
r_145 = k_std_map_insert_f647b98f_u(t_118, r_132, t_135, t_144);
}
_ => {
__nm_trap();
}
}
}
t_146 = t_4.f_0.clone();
t_147 = t_51.f_0.clone();
t_148 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_146, t_147)) };
t_149 = k_std_set_empty_a40026b3();
t_150 = k_std_set_empty_3e935d9a();
t_151 = k_std_set_empty_d71be67b();
t_152 = Tstrata_kernel_dependencies_Reads { f_0: t_149, f_1: t_150, f_2: t_151 };
t_153 = t_4.f_0.clone();
t_154 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_152, t_153);
t_155 = t_4.f_0.clone();
t_156 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_155)) };
t_157 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_154, a0.clone(), t_156, v_100);
r_158 = k_std_map_insert_f647b98f_u(t_101, r_145, t_148, t_157);
}
_ => {
__nm_trap();
}
}
}
t_50 = r_158;
t_52 = (t_52).wrapping_add(1u64);
}
t_159 = t_50;
t_161 = 0u64;
t_162 = (t_47.len() as u64);
'l_L_163: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_161) >= (t_162)) as u8)) != 0 {
break 'l_L_163;
} else {
}
t_160 = t_47[__nm_ix(t_161)].clone();
t_164 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_165 = t_4.f_0.clone();
t_166 = t_160.f_0.clone();
t_167 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_165, t_166)) };
t_168 = k_std_set_empty_a40026b3();
t_169 = k_std_set_empty_3e935d9a();
t_170 = k_std_set_empty_d71be67b();
t_171 = Tstrata_kernel_dependencies_Reads { f_0: t_168, f_1: t_169, f_2: t_170 };
t_172 = t_4.f_0.clone();
t_173 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_171, t_172);
t_174 = t_4.f_0.clone();
t_175 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_174)) };
t_176 = t_160.f_1.clone();
t_177 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_173, a0.clone(), t_175, t_176);
t_159 = k_std_map_insert_f647b98f_u(t_164, t_159, t_167, t_177);
t_161 = (t_161).wrapping_add(1u64);
}
t_178 = t_159;
t_180 = 0u64;
t_181 = (t_45.len() as u64);
'l_L_182: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_180) >= (t_181)) as u8)) != 0 {
break 'l_L_182;
} else {
}
t_179 = t_45[__nm_ix(t_180)].clone();
t_183 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_184 = t_4.f_0.clone();
t_185 = t_179.f_0.clone();
t_186 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_184, t_185)) };
t_187 = t_179.f_1.clone();
t_188 = k_std_set_empty_a40026b3();
t_189 = k_std_set_empty_3e935d9a();
t_190 = k_std_set_empty_d71be67b();
t_191 = Tstrata_kernel_dependencies_Reads { f_0: t_188, f_1: t_189, f_2: t_190 };
t_192 = t_4.f_0.clone();
t_193 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_191, t_192);
t_194 = t_193;
t_196 = 0u64;
t_197 = (t_187.len() as u64);
'l_L_198: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_196) >= (t_197)) as u8)) != 0 {
break 'l_L_198;
} else {
}
t_195 = t_187[__nm_ix(t_196)].clone();
t_199 = t_4.f_0.clone();
t_194 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_194, t_199, t_195);
t_196 = (t_196).wrapping_add(1u64);
}
t_178 = k_std_map_insert_f647b98f_u(t_183, t_178, t_186, t_194);
t_180 = (t_180).wrapping_add(1u64);
}
r_360 = t_178;
} else {
t_200 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_201 = k_strata_kernel_definitions_uniques_78652d1e(t_4.clone());
t_202 = t_4.f_3.clone();
t_203 = k_std_map_values_8ee93d36(t_202);
t_204 = t_4.f_2.clone();
t_205 = k_std_map_values_e3472a93(t_204);
t_206 = t_3;
t_208 = 0u64;
t_209 = (t_205.len() as u64);
'l_L_210: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_208) >= (t_209)) as u8)) != 0 {
break 'l_L_210;
} else {
}
t_207 = t_205[__nm_ix(t_208)].clone();
t_211 = t_207.f_9.clone();
{ let __nm_s = t_211;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_212 = t_207.f_6.clone();
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_213 = t_207.f_2.clone();
t_214 = k_strata_kernel_types_FieldType_ref_target_01044950(t_213);
{ let __nm_s = t_214;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_226 = t_206;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_215 = __f0.clone();
t_216 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_217 = t_4.f_0.clone();
t_218 = t_207.f_0.clone();
t_219 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_217, t_218)) };
t_220 = k_std_set_empty_a40026b3();
t_221 = k_std_set_empty_3e935d9a();
t_222 = k_std_set_empty_d71be67b();
t_223 = Tstrata_kernel_dependencies_Reads { f_0: t_220, f_1: t_221, f_2: t_222 };
t_224 = v_215.f_0.clone();
t_225 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_223, t_224);
r_226 = k_std_map_insert_f647b98f_u(t_216, t_206, t_219, t_225);
}
_ => {
__nm_trap();
}
}
}
r_255 = r_226;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_227 = __f0.clone();
t_228 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_229 = t_207.f_2.clone();
t_230 = k_strata_kernel_types_FieldType_ref_target_01044950(t_229);
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_242 = t_206;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_231 = __f0.clone();
t_232 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_233 = t_4.f_0.clone();
t_234 = t_207.f_0.clone();
t_235 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_233, t_234)) };
t_236 = k_std_set_empty_a40026b3();
t_237 = k_std_set_empty_3e935d9a();
t_238 = k_std_set_empty_d71be67b();
t_239 = Tstrata_kernel_dependencies_Reads { f_0: t_236, f_1: t_237, f_2: t_238 };
t_240 = v_231.f_0.clone();
t_241 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_239, t_240);
r_242 = k_std_map_insert_f647b98f_u(t_232, t_206, t_235, t_241);
}
_ => {
__nm_trap();
}
}
}
t_243 = t_4.f_0.clone();
t_244 = t_207.f_0.clone();
t_245 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_243, t_244)) };
t_246 = k_std_set_empty_a40026b3();
t_247 = k_std_set_empty_3e935d9a();
t_248 = k_std_set_empty_d71be67b();
t_249 = Tstrata_kernel_dependencies_Reads { f_0: t_246, f_1: t_247, f_2: t_248 };
t_250 = t_4.f_0.clone();
t_251 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_249, t_250);
t_252 = t_4.f_0.clone();
t_253 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_252)) };
t_254 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_251, a0.clone(), t_253, v_227);
r_255 = k_std_map_insert_f647b98f_u(t_228, r_242, t_245, t_254);
}
_ => {
__nm_trap();
}
}
}
r_314 = r_255;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_256 = __f0.clone();
t_257 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_258 = t_207.f_6.clone();
{ let __nm_s = t_258;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_259 = t_207.f_2.clone();
t_260 = k_strata_kernel_types_FieldType_ref_target_01044950(t_259);
{ let __nm_s = t_260;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_272 = t_206;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_261 = __f0.clone();
t_262 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_263 = t_4.f_0.clone();
t_264 = t_207.f_0.clone();
t_265 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_263, t_264)) };
t_266 = k_std_set_empty_a40026b3();
t_267 = k_std_set_empty_3e935d9a();
t_268 = k_std_set_empty_d71be67b();
t_269 = Tstrata_kernel_dependencies_Reads { f_0: t_266, f_1: t_267, f_2: t_268 };
t_270 = v_261.f_0.clone();
t_271 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_269, t_270);
r_272 = k_std_map_insert_f647b98f_u(t_262, t_206, t_265, t_271);
}
_ => {
__nm_trap();
}
}
}
r_301 = r_272;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_273 = __f0.clone();
t_274 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_275 = t_207.f_2.clone();
t_276 = k_strata_kernel_types_FieldType_ref_target_01044950(t_275);
{ let __nm_s = t_276;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_288 = t_206;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_277 = __f0.clone();
t_278 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_279 = t_4.f_0.clone();
t_280 = t_207.f_0.clone();
t_281 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_279, t_280)) };
t_282 = k_std_set_empty_a40026b3();
t_283 = k_std_set_empty_3e935d9a();
t_284 = k_std_set_empty_d71be67b();
t_285 = Tstrata_kernel_dependencies_Reads { f_0: t_282, f_1: t_283, f_2: t_284 };
t_286 = v_277.f_0.clone();
t_287 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_285, t_286);
r_288 = k_std_map_insert_f647b98f_u(t_278, t_206, t_281, t_287);
}
_ => {
__nm_trap();
}
}
}
t_289 = t_4.f_0.clone();
t_290 = t_207.f_0.clone();
t_291 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_289, t_290)) };
t_292 = k_std_set_empty_a40026b3();
t_293 = k_std_set_empty_3e935d9a();
t_294 = k_std_set_empty_d71be67b();
t_295 = Tstrata_kernel_dependencies_Reads { f_0: t_292, f_1: t_293, f_2: t_294 };
t_296 = t_4.f_0.clone();
t_297 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_295, t_296);
t_298 = t_4.f_0.clone();
t_299 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_298)) };
t_300 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_297, a0.clone(), t_299, v_273);
r_301 = k_std_map_insert_f647b98f_u(t_274, r_288, t_291, t_300);
}
_ => {
__nm_trap();
}
}
}
t_302 = t_4.f_0.clone();
t_303 = t_207.f_0.clone();
t_304 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_302, t_303)) };
t_305 = k_std_set_empty_a40026b3();
t_306 = k_std_set_empty_3e935d9a();
t_307 = k_std_set_empty_d71be67b();
t_308 = Tstrata_kernel_dependencies_Reads { f_0: t_305, f_1: t_306, f_2: t_307 };
t_309 = t_4.f_0.clone();
t_310 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_308, t_309);
t_311 = t_4.f_0.clone();
t_312 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_311)) };
t_313 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_310, a0.clone(), t_312, v_256);
r_314 = k_std_map_insert_f647b98f_u(t_257, r_301, t_304, t_313);
}
_ => {
__nm_trap();
}
}
}
t_206 = r_314;
t_208 = (t_208).wrapping_add(1u64);
}
t_315 = t_206;
t_317 = 0u64;
t_318 = (t_203.len() as u64);
'l_L_319: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_317) >= (t_318)) as u8)) != 0 {
break 'l_L_319;
} else {
}
t_316 = t_203[__nm_ix(t_317)].clone();
t_320 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_321 = t_4.f_0.clone();
t_322 = t_316.f_0.clone();
t_323 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_321, t_322)) };
t_324 = k_std_set_empty_a40026b3();
t_325 = k_std_set_empty_3e935d9a();
t_326 = k_std_set_empty_d71be67b();
t_327 = Tstrata_kernel_dependencies_Reads { f_0: t_324, f_1: t_325, f_2: t_326 };
t_328 = t_4.f_0.clone();
t_329 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_327, t_328);
t_330 = t_4.f_0.clone();
t_331 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_330)) };
t_332 = t_316.f_1.clone();
t_333 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_329, a0.clone(), t_331, t_332);
t_315 = k_std_map_insert_f647b98f_u(t_320, t_315, t_323, t_333);
t_317 = (t_317).wrapping_add(1u64);
}
t_334 = t_315;
t_336 = 0u64;
t_337 = (t_201.len() as u64);
'l_L_338: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_336) >= (t_337)) as u8)) != 0 {
break 'l_L_338;
} else {
}
t_335 = t_201[__nm_ix(t_336)].clone();
t_339 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_340 = t_4.f_0.clone();
t_341 = t_335.f_0.clone();
t_342 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_340, t_341)) };
t_343 = t_335.f_1.clone();
t_344 = k_std_set_empty_a40026b3();
t_345 = k_std_set_empty_3e935d9a();
t_346 = k_std_set_empty_d71be67b();
t_347 = Tstrata_kernel_dependencies_Reads { f_0: t_344, f_1: t_345, f_2: t_346 };
t_348 = t_4.f_0.clone();
t_349 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_347, t_348);
t_350 = t_349;
t_352 = 0u64;
t_353 = (t_343.len() as u64);
'l_L_354: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_352) >= (t_353)) as u8)) != 0 {
break 'l_L_354;
} else {
}
t_351 = t_343[__nm_ix(t_352)].clone();
t_355 = t_4.f_0.clone();
t_350 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_350, t_355, t_351);
t_352 = (t_352).wrapping_add(1u64);
}
t_334 = k_std_map_insert_f647b98f_u(t_339, t_334, t_342, t_350);
t_336 = (t_336).wrapping_add(1u64);
}
t_356 = t_4.f_0.clone();
t_357 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_356)) };
t_358 = t_4.f_0.clone();
t_359 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(x_40, t_358);
r_360 = k_std_map_insert_f647b98f_u(t_200, t_334, t_357, t_359);
}
t_3 = r_360;
t_5 = (t_5).wrapping_add(1u64);
}
x_361 = t_3;
t_362 = a0.f_6.clone();
t_363 = k_std_map_values_8f64977d(t_362);
t_364 = x_361;
t_366 = 0u64;
t_367 = (t_363.len() as u64);
'l_L_368: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_366) >= (t_367)) as u8)) != 0 {
break 'l_L_368;
} else {
}
t_365 = t_363[__nm_ix(t_366)].clone();
t_369 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_370 = t_365.f_0.clone();
t_371 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_370)) };
t_372 = t_365.f_2.clone();
{ let __nm_s = t_372;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_373 = __f0.clone();
t_374 = k_std_set_empty_a40026b3();
t_375 = k_std_set_empty_3e935d9a();
t_376 = k_std_set_empty_d71be67b();
t_377 = Tstrata_kernel_dependencies_Reads { f_0: t_374, f_1: t_375, f_2: t_376 };
x_378 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_377, v_373.clone());
t_379 = t_365.f_4.clone();
{ let __nm_s = t_379;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_382 = x_378;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_380 = __f0.clone();
t_381 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_373)) };
r_382 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_378, a0.clone(), t_381, v_380);
}
_ => {
__nm_trap();
}
}
}
r_396 = r_382;
}
__nm_Tstrata_types_Resource::C1 => {
t_383 = k_std_set_empty_a40026b3();
t_384 = k_std_set_empty_3e935d9a();
t_385 = k_std_set_empty_d71be67b();
r_396 = Tstrata_kernel_dependencies_Reads { f_0: t_383, f_1: t_384, f_2: t_385 };
}
__nm_Tstrata_types_Resource::C2 => {
t_386 = k_std_set_empty_a40026b3();
t_387 = k_std_set_empty_3e935d9a();
t_388 = k_std_set_empty_d71be67b();
r_396 = Tstrata_kernel_dependencies_Reads { f_0: t_386, f_1: t_387, f_2: t_388 };
}
__nm_Tstrata_types_Resource::C3 => {
t_389 = k_std_set_empty_a40026b3();
t_390 = k_std_set_empty_3e935d9a();
t_391 = k_std_set_empty_d71be67b();
r_396 = Tstrata_kernel_dependencies_Reads { f_0: t_389, f_1: t_390, f_2: t_391 };
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_392 = __f0.clone();
t_393 = k_std_set_empty_a40026b3();
t_394 = k_std_set_empty_3e935d9a();
t_395 = k_std_set_empty_d71be67b();
r_396 = Tstrata_kernel_dependencies_Reads { f_0: t_393, f_1: t_394, f_2: t_395 };
}
_ => {
__nm_trap();
}
}
}
t_364 = k_std_map_insert_f647b98f_u(t_369, t_364, t_371, r_396);
t_366 = (t_366).wrapping_add(1u64);
}
x_397 = t_364;
t_398 = a0.f_7.clone();
t_399 = k_std_map_values_c92b1204(t_398);
t_400 = x_397;
t_402 = 0u64;
t_403 = (t_399.len() as u64);
'l_L_404: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_402) >= (t_403)) as u8)) != 0 {
break 'l_L_404;
} else {
}
t_401 = t_399[__nm_ix(t_402)].clone();
t_405 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_406 = t_401.f_0.clone();
t_407 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_406)) };
t_408 = k_std_set_empty_a40026b3();
t_409 = k_std_set_empty_3e935d9a();
t_410 = k_std_set_empty_d71be67b();
t_411 = Tstrata_kernel_dependencies_Reads { f_0: t_408, f_1: t_409, f_2: t_410 };
t_412 = t_401.f_1.clone();
t_413 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_411, t_412);
t_414 = t_401.f_1.clone();
t_415 = t_401.f_2.clone();
x_416 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_413, t_414, t_415);
t_417 = t_401.f_4.clone();
t_418 = x_416;
t_420 = 0u64;
t_421 = (t_417.len() as u64);
'l_L_422: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_420) >= (t_421)) as u8)) != 0 {
break 'l_L_422;
} else {
}
t_419 = t_417[__nm_ix(t_420)].clone();
t_423 = t_419.f_3.clone();
{ let __nm_s = t_423;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_427 = t_418;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_424 = __f0.clone();
t_425 = t_401.f_1.clone();
t_426 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_425)) };
r_427 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_418, a0.clone(), t_426, v_424);
}
_ => {
__nm_trap();
}
}
}
x_428 = r_427;
t_429 = t_419.f_4.clone();
t_430 = k_std_map_entries_72a575c4(t_429);
t_431 = x_428;
t_433 = 0u64;
t_434 = (t_430.len() as u64);
'l_L_435: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_433) >= (t_434)) as u8)) != 0 {
break 'l_L_435;
} else {
}
t_432 = t_430[__nm_ix(t_433)].clone();
t_436 = t_401.f_1.clone();
t_437 = t_432.f_0.clone();
t_438 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_431, t_436, t_437);
t_439 = t_401.f_1.clone();
t_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_439)) };
t_441 = t_432.f_1.clone();
t_431 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_438, a0.clone(), t_440, t_441);
t_433 = (t_433).wrapping_add(1u64);
}
t_418 = t_431;
t_420 = (t_420).wrapping_add(1u64);
}
t_400 = k_std_map_insert_f647b98f_u(t_405, t_400, t_407, t_418);
t_402 = (t_402).wrapping_add(1u64);
}
x_442 = t_400;
t_443 = a0.f_8.clone();
t_444 = k_std_map_values_2725ca6a(t_443);
t_445 = x_442;
t_447 = 0u64;
t_448 = (t_444.len() as u64);
'l_L_449: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_447) >= (t_448)) as u8)) != 0 {
break 'l_L_449;
} else {
}
t_446 = t_444[__nm_ix(t_447)].clone();
t_450 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_451 = t_446.f_0.clone();
t_452 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_451)) };
t_453 = k_std_set_empty_a40026b3();
t_454 = k_std_set_empty_3e935d9a();
t_455 = k_std_set_empty_d71be67b();
t_456 = Tstrata_kernel_dependencies_Reads { f_0: t_453, f_1: t_454, f_2: t_455 };
t_457 = t_446.f_1.clone();
x_458 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_456, t_457);
t_459 = t_446.f_2.clone();
{ let __nm_s = t_459;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_463 = x_458;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_460 = __f0.clone();
t_461 = t_446.f_1.clone();
t_462 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_461)) };
r_463 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_458, a0.clone(), t_462, v_460);
}
_ => {
__nm_trap();
}
}
}
x_464 = r_463;
t_465 = t_446.f_4.clone();
t_466 = x_464;
t_468 = 0u64;
t_469 = (t_465.len() as u64);
'l_L_470: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_468) >= (t_469)) as u8)) != 0 {
break 'l_L_470;
} else {
}
t_467 = t_465[__nm_ix(t_468)].clone();
t_471 = t_446.f_1.clone();
t_472 = t_467.f_0.clone();
t_466 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(t_466, t_471, t_472);
t_468 = (t_468).wrapping_add(1u64);
}
x_473 = t_466;
t_474 = t_446.f_6.clone();
{ let __nm_s = t_474;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_495 = x_473;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_475 = __f0.clone();
t_476 = x_473;
t_478 = 0u64;
t_479 = (v_475.len() as u64);
'l_L_480: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_478) >= (t_479)) as u8)) != 0 {
break 'l_L_480;
} else {
}
t_477 = v_475[__nm_ix(t_478)].clone();
t_481 = t_477.f_2.clone();
{ let __nm_s = t_481;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_484 = t_476;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_482 = __f0.clone();
t_483 = t_446.f_1.clone();
r_484 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_476, t_483, v_482);
}
_ => {
__nm_trap();
}
}
}
x_485 = r_484;
t_486 = t_477.f_3.clone();
{ let __nm_s = t_486;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_489 = x_485;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_487 = __f0.clone();
t_488 = t_446.f_1.clone();
r_489 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_485, t_488, v_487);
}
_ => {
__nm_trap();
}
}
}
x_490 = r_489;
t_491 = t_477.f_4.clone();
{ let __nm_s = t_491;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_494 = x_490;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_492 = __f0.clone();
t_493 = t_446.f_1.clone();
r_494 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_490, t_493, v_492);
}
_ => {
__nm_trap();
}
}
}
t_476 = r_494;
t_478 = (t_478).wrapping_add(1u64);
}
r_495 = t_476;
}
_ => {
__nm_trap();
}
}
}
x_496 = r_495;
t_497 = t_446.f_7.clone();
{ let __nm_s = t_497;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_505 = x_496;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_498 = __f0.clone();
t_499 = x_496;
t_501 = 0u64;
t_502 = (v_498.len() as u64);
'l_L_503: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_501) >= (t_502)) as u8)) != 0 {
break 'l_L_503;
} else {
}
t_500 = v_498[__nm_ix(t_501)].clone();
t_504 = t_446.f_1.clone();
t_499 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_499, t_504, t_500);
t_501 = (t_501).wrapping_add(1u64);
}
r_505 = t_499;
}
_ => {
__nm_trap();
}
}
}
t_445 = k_std_map_insert_f647b98f_u(t_450, t_445, t_452, r_505);
t_447 = (t_447).wrapping_add(1u64);
}
x_506 = t_445;
t_507 = a0.f_9.clone();
t_508 = k_std_map_values_24f5f66b(t_507);
t_509 = x_506;
t_511 = 0u64;
t_512 = (t_508.len() as u64);
'l_L_513: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_511) >= (t_512)) as u8)) != 0 {
break 'l_L_513;
} else {
}
t_510 = t_508[__nm_ix(t_511)].clone();
t_514 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_515 = t_510.f_0.clone();
t_516 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_515)) };
t_517 = t_510.f_3.clone();
t_518 = k_std_map_values_20b7eab2(t_517);
t_519 = k_std_set_empty_a40026b3();
t_520 = k_std_set_empty_3e935d9a();
t_521 = k_std_set_empty_d71be67b();
t_522 = Tstrata_kernel_dependencies_Reads { f_0: t_519, f_1: t_520, f_2: t_521 };
t_523 = t_522;
t_525 = 0u64;
t_526 = (t_518.len() as u64);
'l_L_527: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_525) >= (t_526)) as u8)) != 0 {
break 'l_L_527;
} else {
}
t_524 = t_518[__nm_ix(t_525)].clone();
t_528 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_529 = t_523.f_2.clone();
t_530 = t_524.f_0.clone();
t_531 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_530)) };
t_532 = k_std_set_insert_a9d5ad60_u(t_528, t_529, t_531);
x_533 = Tstrata_kernel_dependencies_Reads { f_2: t_532, ..t_523 };
t_534 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_535 = a0.f_8.clone();
t_536 = t_524.f_0.clone();
t_537 = k_std_map_get_44a7418e_u(t_534, t_535, t_536);
{ let __nm_s = t_537;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_554 = x_533;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_538 = __f0.clone();
t_539 = t_524.f_2.clone();
t_540 = x_533;
t_542 = 0u64;
t_543 = (t_539.len() as u64);
'l_L_544: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_542) >= (t_543)) as u8)) != 0 {
break 'l_L_544;
} else {
}
t_541 = t_539[__nm_ix(t_542)].clone();
t_545 = v_538.f_1.clone();
t_540 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_540, t_545, t_541);
t_542 = (t_542).wrapping_add(1u64);
}
x_546 = t_540;
t_547 = t_524.f_3.clone();
t_548 = x_546;
t_550 = 0u64;
t_551 = (t_547.len() as u64);
'l_L_552: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_550) >= (t_551)) as u8)) != 0 {
break 'l_L_552;
} else {
}
t_549 = t_547[__nm_ix(t_550)].clone();
t_553 = v_538.f_1.clone();
t_548 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_548, t_553, t_549);
t_550 = (t_550).wrapping_add(1u64);
}
r_554 = t_548;
}
_ => {
__nm_trap();
}
}
}
t_523 = r_554;
t_525 = (t_525).wrapping_add(1u64);
}
t_509 = k_std_map_insert_f647b98f_u(t_514, t_509, t_516, t_523);
t_511 = (t_511).wrapping_add(1u64);
}
x_555 = t_509;
t_556 = a0.f_10.clone();
{ let __nm_s = t_556;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_636 = x_555;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_557 = __f0.clone();
t_558 = k_std_map_values_bef05adb(v_557);
t_559 = x_555;
t_561 = 0u64;
t_562 = (t_558.len() as u64);
'l_L_563: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_561) >= (t_562)) as u8)) != 0 {
break 'l_L_563;
} else {
}
t_560 = t_558[__nm_ix(t_561)].clone();
t_564 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_565 = t_560.f_0.clone();
t_566 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_565)) };
t_567 = k_std_set_empty_a40026b3();
t_568 = k_std_set_empty_3e935d9a();
t_569 = k_std_set_empty_d71be67b();
t_570 = Tstrata_kernel_dependencies_Reads { f_0: t_567, f_1: t_568, f_2: t_569 };
t_571 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_572 = t_570.f_2.clone();
t_573 = t_560.f_3.clone();
t_574 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_573)) };
t_575 = k_std_set_insert_a9d5ad60_u(t_571, t_572, t_574);
x_576 = Tstrata_kernel_dependencies_Reads { f_2: t_575, ..t_570 };
t_577 = t_560.f_1.clone();
{ let __nm_s = t_577;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_578 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_578)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_579 = __f0.clone();
v_580 = __f1.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_579)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_581 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_581)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_582 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_583 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_584 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_585 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_586 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_587 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_588 = __f0.clone();
r_589 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
x_590 = r_589;
{ let __nm_s = x_590;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_635 = x_576;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_591 = __f0.clone();
x_592 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(x_576, v_591.clone());
t_593 = t_560.f_1.clone();
{ let __nm_s = t_593;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_594 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_595 = __f0.clone();
v_596 = __f1.clone();
r_605 = v_596;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_597 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_598 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_599 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_600 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_601 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_602 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_603 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_604 = __f0.clone();
r_605 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_605;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_629 = x_592;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_606 = __f0.clone();
t_607 = a0.f_7.clone();
t_608 = k_std_map_values_c92b1204(t_607);
t_609 = x_592;
t_611 = 0u64;
t_612 = (t_608.len() as u64);
'l_L_613: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_611) >= (t_612)) as u8)) != 0 {
break 'l_L_613;
} else {
}
t_610 = t_608[__nm_ix(t_611)].clone();
t_614 = t_610.f_1.clone();
t_615 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_614, v_591.clone());
t_619 = { let __c0 = v_606.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_kernel_dependencies_DependencyGra_2f45dfad_l_616(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
t_620 = t_610.f_4.clone();
t_621 = k_std_array_any_72c0b847_u(t_619, t_620);
t_622 = ((t_615) & (t_621));
if (t_622) != 0 {
t_623 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_624 = t_609.f_2.clone();
t_625 = t_610.f_0.clone();
t_626 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_625)) };
t_627 = k_std_set_insert_a9d5ad60_u(t_623, t_624, t_626);
r_628 = Tstrata_kernel_dependencies_Reads { f_2: t_627, ..t_609 };
} else {
r_628 = t_609;
}
t_609 = r_628;
t_611 = (t_611).wrapping_add(1u64);
}
r_629 = t_609;
}
_ => {
__nm_trap();
}
}
}
x_630 = r_629;
t_631 = t_560.f_2.clone();
{ let __nm_s = t_631;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_634 = x_630;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_632 = __f0.clone();
t_633 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_591)) };
r_634 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_630, a0.clone(), t_633, v_632);
}
_ => {
__nm_trap();
}
}
}
r_635 = r_634;
}
_ => {
__nm_trap();
}
}
}
t_559 = k_std_map_insert_f647b98f_u(t_564, t_559, t_566, r_635);
t_561 = (t_561).wrapping_add(1u64);
}
r_636 = t_559;
}
_ => {
__nm_trap();
}
}
}
x_637 = r_636;
t_638 = a0.f_11.clone();
{ let __nm_s = t_638;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_741 = x_637;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_639 = __f0.clone();
t_640 = k_std_map_values_e7ba4442(v_639);
t_641 = x_637;
t_643 = 0u64;
t_644 = (t_640.len() as u64);
'l_L_645: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_643) >= (t_644)) as u8)) != 0 {
break 'l_L_645;
} else {
}
t_642 = t_640[__nm_ix(t_643)].clone();
t_646 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_647 = t_642.f_0.clone();
t_648 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_647)) };
t_649 = t_642.f_5.clone();
t_650 = k_std_map_values_f9310c84(t_649);
t_651 = k_std_set_empty_a40026b3();
t_652 = k_std_set_empty_3e935d9a();
t_653 = k_std_set_empty_d71be67b();
t_654 = Tstrata_kernel_dependencies_Reads { f_0: t_651, f_1: t_652, f_2: t_653 };
t_655 = t_654;
t_657 = 0u64;
t_658 = (t_650.len() as u64);
'l_L_659: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_657) >= (t_658)) as u8)) != 0 {
break 'l_L_659;
} else {
}
t_656 = t_650[__nm_ix(t_657)].clone();
t_660 = t_656.f_0.clone();
{ let __nm_s = t_660;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_661 = __f0.clone();
v_662 = __f1.clone();
x_663 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_655, v_661.clone());
t_664 = k_std_map_entries_72a575c4(v_662);
t_665 = x_663;
t_667 = 0u64;
t_668 = (t_664.len() as u64);
'l_L_669: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_667) >= (t_668)) as u8)) != 0 {
break 'l_L_669;
} else {
}
t_666 = t_664[__nm_ix(t_667)].clone();
t_670 = t_666.f_0.clone();
t_671 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_665, v_661.clone(), t_670);
t_672 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_673 = t_666.f_1.clone();
t_665 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_671, a0.clone(), t_672, t_673);
t_667 = (t_667).wrapping_add(1u64);
}
r_740 = t_665;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_674 = __f0.clone();
v_675 = __f1.clone();
v_676 = __f2.clone();
x_677 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_655, v_674.clone());
t_678 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
x_679 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_677, a0.clone(), t_678, v_675);
t_680 = k_std_map_entries_72a575c4(v_676);
t_681 = x_679;
t_683 = 0u64;
t_684 = (t_680.len() as u64);
'l_L_685: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_683) >= (t_684)) as u8)) != 0 {
break 'l_L_685;
} else {
}
t_682 = t_680[__nm_ix(t_683)].clone();
t_686 = t_682.f_0.clone();
t_687 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_681, v_674.clone(), t_686);
t_688 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_689 = t_682.f_1.clone();
t_681 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_687, a0.clone(), t_688, t_689);
t_683 = (t_683).wrapping_add(1u64);
}
r_740 = t_681;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_690 = __f0.clone();
v_691 = __f1.clone();
x_692 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_655, v_690);
t_693 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
r_740 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_692, a0.clone(), t_693, v_691);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_694 = __f0.clone();
v_695 = __f1.clone();
v_696 = __f2.clone();
v_697 = __f3.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_698 = __f0.clone();
v_699 = __f1.clone();
v_700 = __f2.clone();
v_701 = __f3.clone();
v_702 = __f4.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_703 = __f0.clone();
v_704 = __f1.clone();
v_705 = __f2.clone();
v_706 = __f3.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_707 = __f0.clone();
v_708 = __f1.clone();
v_709 = __f2.clone();
v_710 = __f3.clone();
v_711 = __f4.clone();
v_712 = __f5.clone();
v_713 = __f6.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_714 = __f0.clone();
v_715 = __f1.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_716 = __f0.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_717 = __f0.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_718 = __f0.clone();
v_719 = __f1.clone();
v_720 = __f2.clone();
v_721 = __f3.clone();
v_722 = __f4.clone();
{ let __nm_s = v_719;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_726 = t_655;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_723 = __f0.clone();
t_724 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_655, v_723.clone());
t_725 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_723)) };
r_726 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_724, a0.clone(), t_725, v_718);
}
_ => {
__nm_trap();
}
}
}
r_740 = r_726;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_727 = __f0.clone();
v_728 = __f1.clone();
v_729 = __f2.clone();
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_730 = __f0.clone();
v_731 = __f1.clone();
v_732 = __f2.clone();
v_733 = __f3.clone();
t_734 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_735 = t_655.f_2.clone();
t_736 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_730)) };
t_737 = k_std_set_insert_a9d5ad60_u(t_734, t_735, t_736);
r_740 = Tstrata_kernel_dependencies_Reads { f_2: t_737, ..t_655 };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_740 = t_655;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_738 = __f0.clone();
v_739 = __f1.clone();
r_740 = t_655;
}
_ => {
__nm_trap();
}
}
}
t_655 = r_740;
t_657 = (t_657).wrapping_add(1u64);
}
t_641 = k_std_map_insert_f647b98f_u(t_646, t_641, t_648, t_655);
t_643 = (t_643).wrapping_add(1u64);
}
r_741 = t_641;
}
_ => {
__nm_trap();
}
}
}
x_742 = r_741;
return Tstrata_kernel_dependencies_DependencyGraph { f_0: x_742 };
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_l_616(mut cp_618: Arc<str>, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
let mut t_617: Arc<str> = Arc::<str>::from("");
t_617 = a0.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_617, cp_618);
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

pub fn k_strata_kernel_dependencies_DependentId_e_fda2d344_u(mut a0: Tstrata_kernel_dependencies_DependentId, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut v_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_1: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_2: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_3: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_5: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_17: Big = Big::default();
let mut x_18: Big = Big::default();
let mut v_19: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_22: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_24: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_36: Big = Big::default();
let mut x_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut v_39: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_40: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_41: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_42: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_43: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_44: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_45: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_57: u8 = 0u8;
let mut v_58: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_59: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_60: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_61: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_62: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_63: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_64: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_76: u8 = 0u8;
let mut v_77: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_78: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_79: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_80: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_81: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_82: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_83: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_95: u8 = 0u8;
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_97: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_98: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_99: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_100: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_101: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_102: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_111: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_113: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_114: u8 = 0u8;
let mut v_115: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_116: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_117: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_118: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_119: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_120: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_121: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_125: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_133: u8 = 0u8;
let mut v_134: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_135: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_136: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_137: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_138: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_139: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_140: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_146: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_152: u8 = 0u8;
let mut v_153: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_154: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_155: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_156: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_157: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_158: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_159: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_160: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_162: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_163: u8 = 0u8;
let mut r_164: u8 = 0u8;
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_167: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_168: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_171: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_172: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_174: u8 = 0u8;
let mut v_175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_176: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_177: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_178: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_179: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_180: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_181: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_182: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_183: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_184: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_185: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_186: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_187: u8 = 0u8;
let mut r_188: u8 = 0u8;
let mut v_189: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_190: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_192: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_193: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_194: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_196: u8 = 0u8;
let mut v_197: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_198: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_199: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_200: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_201: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_202: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_203: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_204: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_208: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_210: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_211: u8 = 0u8;
let mut r_212: u8 = 0u8;
let mut v_213: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_214: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_215: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_216: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_218: u8 = 0u8;
let mut v_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_221: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_222: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_223: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_224: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_225: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_226: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_227: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_228: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_229: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_230: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_232: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_235: u8 = 0u8;
let mut r_236: u8 = 0u8;
let mut v_237: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_238: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_239: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_240: u8 = 0u8;
let mut v_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_242: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_243: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_244: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_245: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_246: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_247: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_248: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_249: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_250: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_251: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_252: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_254: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_255: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_256: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_257: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_258: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_259: u8 = 0u8;
let mut r_260: u8 = 0u8;
let mut v_261: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_262: u8 = 0u8;
let mut v_263: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_264: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_265: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_266: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_267: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_268: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_269: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_270: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_271: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_272: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_273: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_274: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_275: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_279: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_280: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_281: u8 = 0u8;
let mut r_282: u8 = 0u8;
let mut r_283: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_0 = __f0.clone();
r_17 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_1 = __f0.clone();
r_17 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_2 = __f0.clone();
r_17 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_3 = __f0.clone();
r_17 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_4 = __f0.clone();
r_17 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_5 = __f0.clone();
r_17 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_17 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_17 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_17 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_17 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_17 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_16 = __f0.clone();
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
v_19 = __f0.clone();
r_36 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_20 = __f0.clone();
r_36 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_21 = __f0.clone();
r_36 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_22 = __f0.clone();
r_36 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_23 = __f0.clone();
r_36 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_24 = __f0.clone();
r_36 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_36 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_36 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_36 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_36 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_36 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_35 = __f0.clone();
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
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_39 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_40 = __f0.clone();
r_57 = k_strata_types_QueryId_eq_87ddd27b_u(v_39, v_40);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_41 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_42 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_43 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_44 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_45 = __f0.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_56 = __f0.clone();
r_57 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_57;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_58 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_59 = __f0.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_60 = __f0.clone();
r_76 = k_strata_types_PolicyId_eq_5f0816e1_u(v_58, v_60);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_61 = __f0.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_62 = __f0.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_63 = __f0.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_64 = __f0.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_75 = __f0.clone();
r_76 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_76;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_77 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_78 = __f0.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_79 = __f0.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_80 = __f0.clone();
r_95 = k_strata_types_WorkflowId_eq_48098d37_u(v_77, v_80);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_81 = __f0.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_82 = __f0.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_83 = __f0.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_94 = __f0.clone();
r_95 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_95;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_96 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_97 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_98 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_99 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_100 = __f0.clone();
r_114 = k_strata_types_TriggerId_eq_bd3e3219_u(v_96, v_100);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_101 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_102 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_113 = __f0.clone();
r_114 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_114;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_115 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_116 = __f0.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_117 = __f0.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_118 = __f0.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_119 = __f0.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_120 = __f0.clone();
r_133 = k_strata_types_WorkflowId_eq_48098d37_u(v_115, v_120);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_121 = __f0.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_132 = __f0.clone();
r_133 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_133;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_134 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_135 = __f0.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_136 = __f0.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_137 = __f0.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_138 = __f0.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_139 = __f0.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_140 = __f0.clone();
r_152 = k_strata_types_ViewId_eq_65b841fe_u(v_134, v_140);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_145 = __f0.clone();
v_146 = __f1.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_151 = __f0.clone();
r_152 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_152;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_155 = __f0.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_156 = __f0.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_157 = __f0.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_158 = __f0.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_159 = __f0.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_160 = __f0.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_161 = __f0.clone();
v_162 = __f1.clone();
t_163 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_153, v_161);
if (t_163) != 0 {
r_164 = k_strata_types_ConstraintId_eq_b198476f_u(v_154, v_162);
} else {
r_164 = 0u8;
}
r_174 = r_164;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_169 = __f0.clone();
v_170 = __f1.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_171 = __f0.clone();
v_172 = __f1.clone();
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_173 = __f0.clone();
r_174 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_174;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_175 = __f0.clone();
v_176 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_177 = __f0.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_178 = __f0.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_179 = __f0.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_180 = __f0.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_181 = __f0.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_182 = __f0.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_185 = __f0.clone();
v_186 = __f1.clone();
t_187 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_175, v_185);
if (t_187) != 0 {
r_188 = k_strata_types_ConstraintId_eq_b198476f_u(v_176, v_186);
} else {
r_188 = 0u8;
}
r_196 = r_188;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_189 = __f0.clone();
v_190 = __f1.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_191 = __f0.clone();
v_192 = __f1.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_193 = __f0.clone();
v_194 = __f1.clone();
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_195 = __f0.clone();
r_196 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_196;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_197 = __f0.clone();
v_198 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_199 = __f0.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_200 = __f0.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_201 = __f0.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_202 = __f0.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_203 = __f0.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_204 = __f0.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_205 = __f0.clone();
v_206 = __f1.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_209 = __f0.clone();
v_210 = __f1.clone();
t_211 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_197, v_209);
if (t_211) != 0 {
r_212 = k_strata_types_FieldId_eq_929a38f5_u(v_198, v_210);
} else {
r_212 = 0u8;
}
r_218 = r_212;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_213 = __f0.clone();
v_214 = __f1.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_215 = __f0.clone();
v_216 = __f1.clone();
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_217 = __f0.clone();
r_218 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_218;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_221 = __f0.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_222 = __f0.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_223 = __f0.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_224 = __f0.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_225 = __f0.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_226 = __f0.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_227 = __f0.clone();
v_228 = __f1.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_229 = __f0.clone();
v_230 = __f1.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_231 = __f0.clone();
v_232 = __f1.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_233 = __f0.clone();
v_234 = __f1.clone();
t_235 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_219, v_233);
if (t_235) != 0 {
r_236 = k_strata_types_FieldId_eq_929a38f5_u(v_220, v_234);
} else {
r_236 = 0u8;
}
r_240 = r_236;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_237 = __f0.clone();
v_238 = __f1.clone();
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_239 = __f0.clone();
r_240 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_240;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_241 = __f0.clone();
v_242 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_243 = __f0.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_244 = __f0.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_245 = __f0.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_246 = __f0.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_247 = __f0.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_248 = __f0.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_251 = __f0.clone();
v_252 = __f1.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_255 = __f0.clone();
v_256 = __f1.clone();
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_257 = __f0.clone();
v_258 = __f1.clone();
t_259 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_241, v_257);
if (t_259) != 0 {
r_260 = k_strata_types_FieldId_eq_929a38f5_u(v_242, v_258);
} else {
r_260 = 0u8;
}
r_262 = r_260;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_261 = __f0.clone();
r_262 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_262;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_263 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_264 = __f0.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_265 = __f0.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_266 = __f0.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_267 = __f0.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_268 = __f0.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_269 = __f0.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_270 = __f0.clone();
v_271 = __f1.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_272 = __f0.clone();
v_273 = __f1.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_274 = __f0.clone();
v_275 = __f1.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_276 = __f0.clone();
v_277 = __f1.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_278 = __f0.clone();
v_279 = __f1.clone();
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_280 = __f0.clone();
r_281 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_263, v_280);
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<str>) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_4: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_5: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_10: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: u32 = 0u32;
let mut t_14: u8 = 0u8;
let mut t_22: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_23: u8 = 0u8;
let mut t_24: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_29: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_32: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_33: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_34: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_35: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_36: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_37: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_38: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_39: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_40: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_41: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_42: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_43: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
t_0 = k_std_str_char_len_96e96389(a2.clone());
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = a0.f_1.clone();
t_5 = a0.f_2.clone();
r_43 = Tstrata_kernel_dependencies_Reads { f_0: t_3, f_1: t_4, f_2: t_5 };
} else {
t_6 = Big::S(64i64);
t_7 = k_std_str_char_len_96e96389(a2.clone());
t_8 = __nm_blt(t_6, t_7);
if (t_8) != 0 {
t_9 = a0.f_0.clone();
t_10 = a0.f_1.clone();
t_11 = a0.f_2.clone();
r_42 = Tstrata_kernel_dependencies_Reads { f_0: t_9, f_1: t_10, f_2: t_11 };
} else {
t_12 = Big::S(0i64);
t_13 = k_std_str_char_at_1cb2f1fd_u(a2.clone(), t_12);
t_14 = k_std_char_is_ascii_lower_bf9a6c9e(t_13);
if (t_14) != 0 {
t_22 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_dependencies_Reads_cell_1bac5a42_u_l_15(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_23 = k_std_str_all_chars_2cab6ee1_u(a2.clone(), t_22);
if (t_23) != 0 {
t_24 = a0.f_0.clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_Tuple2_cmp_04ec56b6(t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = (&*(t_26))(t_27);
t_29 = a0.f_1.clone();
t_30 = Tstrata_types_FieldId { f_0: a2 };
t_31 = Tstd_Tuple2_8f02d251 { f_0: a1, f_1: t_30 };
t_32 = k_std_set_insert_cf303724_u(t_28, t_29, t_31);
t_33 = a0.f_2.clone();
r_37 = Tstrata_kernel_dependencies_Reads { f_0: t_24, f_1: t_32, f_2: t_33 };
} else {
t_34 = a0.f_0.clone();
t_35 = a0.f_1.clone();
t_36 = a0.f_2.clone();
r_37 = Tstrata_kernel_dependencies_Reads { f_0: t_34, f_1: t_35, f_2: t_36 };
}
r_41 = r_37;
} else {
t_38 = a0.f_0.clone();
t_39 = a0.f_1.clone();
t_40 = a0.f_2.clone();
r_41 = Tstrata_kernel_dependencies_Reads { f_0: t_38, f_1: t_39, f_2: t_40 };
}
r_42 = r_41;
}
r_43 = r_42;
}
return r_43;
}

pub fn k_strata_kernel_dependencies_Reads_cell_1bac5a42_u_l_15(mut a0: u32) -> u8 {
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
t_16 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_16) != 0 {
r_21 = 1u8;
} else {
t_17 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_17) != 0 {
r_20 = 1u8;
} else {
t_18 = k_std_char_code_b1b749bb(a0);
t_19 = Big::S(95i64);
r_20 = __nm_beq(t_18, t_19);
}
r_21 = r_20;
}
return r_21;
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Option_e247e6e2, mut a3: Tstrata_types_Expr) -> Tstrata_kernel_dependencies_Reads {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut r_6: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_7: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_8: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_12: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u32 = 0u32;
let mut t_21: u8 = 0u8;
let mut t_29: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_35: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_38: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_39: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_40: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_41: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_42: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_43: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_44: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_46: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_47: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_48: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_49: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_50: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_52: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_53: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_54: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_55: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_60: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut v_65: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_66: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_74: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_77: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_86: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_94: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_95: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_96: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_101: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_102: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_109: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_115: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut tcp_a0: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut tcp_a1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a2: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut tcp_a3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_115 = a0;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_7 = a0;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_str_starts_with_27c40306_u(v_2.clone(), Arc::<str>::from("$"));
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
r_6 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(a0, v_3, v_2);
} else {
r_6 = a0;
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
r_115 = r_7;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_55 = a0;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_11 = __f0.clone();
x_12 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(a0, v_11.clone(), v_9.clone());
t_13 = k_std_str_char_len_96e96389(v_9.clone());
t_14 = Big::S(1i64);
t_15 = __nm_blt(t_13, t_14);
if (t_15) != 0 {
r_32 = 0u8;
} else {
t_16 = Big::S(64i64);
t_17 = k_std_str_char_len_96e96389(v_9.clone());
t_18 = __nm_blt(t_16, t_17);
if (t_18) != 0 {
r_31 = 0u8;
} else {
t_19 = Big::S(0i64);
t_20 = k_std_str_char_at_1cb2f1fd_u(v_9.clone(), t_19);
t_21 = k_std_char_is_ascii_lower_bf9a6c9e(t_20);
if (t_21) != 0 {
t_29 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_dependencies_Reads_expr_98896675_u_l_22(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_30 = k_std_str_all_chars_2cab6ee1_u(v_9.clone(), t_29);
} else {
r_30 = 0u8;
}
r_31 = r_30;
}
r_32 = r_31;
}
if (r_32) != 0 {
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = a1.f_1.clone();
t_35 = k_std_map_get_72d7be2b_u(t_33, t_34, v_11);
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_48 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_36 = __f0.clone();
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = v_36.f_2.clone();
t_39 = Tstrata_types_FieldId { f_0: v_9 };
t_40 = k_std_map_get_57f6cd71_u(t_37, t_38, t_39);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_47 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_41 = __f0.clone();
t_42 = v_41.f_2.clone();
t_43 = k_strata_kernel_types_FieldType_ref_target_01044950(t_42);
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_46 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_44 = __f0.clone();
t_45 = v_44.f_0.clone();
r_46 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_45)) };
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
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
} else {
r_49 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
x_50 = r_49;
{ let __nm_s = x_50;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_54 = x_12;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_51 = __f0.clone();
x_52 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(x_12, v_51.clone(), v_10);
x_53 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(x_52, v_51);
r_54 = x_53;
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
r_115 = r_55;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_56 = __f0.clone();
r_115 = a0;
}
__nm_Tstrata_types_Expr::C4 => {
r_115 = a0;
}
__nm_Tstrata_types_Expr::C5 => {
r_115 = a0;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_57 = __f0.clone();
r_115 = a0;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_58 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_58;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_59 = __f0.clone();
t_60 = a0;
t_62 = 0u64;
t_63 = (v_59.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = v_59[__nm_ix(t_62)].clone();
t_60 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_60, a1.clone(), a2.clone(), t_61);
t_62 = (t_62).wrapping_add(1u64);
}
r_115 = t_60;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_65 = __f0.clone();
t_66 = a0;
t_68 = 0u64;
t_69 = (v_65.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = v_65[__nm_ix(t_68)].clone();
t_66 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_66, a1.clone(), a2.clone(), t_67);
t_68 = (t_68).wrapping_add(1u64);
}
r_115 = t_66;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
v_73 = __f2.clone();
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
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
t_77 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_75);
tcp_a0 = t_77;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_76;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_78 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_78;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_79 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_79;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_80 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_80;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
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
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
t_86 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_84);
tcp_a0 = t_86;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_85;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_87 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_87;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_88 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_88;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_89 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_89;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
v_93 = __f3.clone();
t_94 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_90);
t_95 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_94, a1.clone(), a2.clone(), v_91);
t_96 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_95, a1.clone(), a2.clone(), v_92);
tcp_a0 = t_96;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_93;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
t_100 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_97);
t_101 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_100, a1.clone(), a2.clone(), v_98);
tcp_a0 = t_101;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_99;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_102 = __f0.clone();
v_103 = __f1.clone();
v_104 = __f2.clone();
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
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_108 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_106);
tcp_a0 = t_108;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_107;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_110;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
t_113 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_111);
tcp_a0 = t_113;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_112;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_114 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_114;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_115;
}
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_l_22(mut a0: u32) -> u8 {
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
t_23 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_23) != 0 {
r_28 = 1u8;
} else {
t_24 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_24) != 0 {
r_27 = 1u8;
} else {
t_25 = k_std_char_code_b1b749bb(a0);
t_26 = Big::S(95i64);
r_27 = __nm_beq(t_25, t_26);
}
r_28 = r_27;
}
return r_28;
}

pub fn k_strata_kernel_dependencies_Reads_field_dd2d210e_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_4: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_5: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_6: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_04ec56b6(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = a0.f_1.clone();
t_5 = Tstd_Tuple2_8f02d251 { f_0: a1, f_1: a2 };
t_6 = k_std_set_insert_cf303724_u(t_3, t_4, t_5);
return Tstrata_kernel_dependencies_Reads { f_1: t_6, ..a0 };
}

pub fn k_strata_kernel_dependencies_Reads_object_41c520bc_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_2: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_0.clone();
t_2 = k_std_set_insert_05310601_u(t_0, t_1, a1);
return Tstrata_kernel_dependencies_Reads { f_0: t_2, ..a0 };
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_38: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_39: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_59: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_79: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_83: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_109: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_113: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_117: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut x_126: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_127: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_129: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_130: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut t_131: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_132: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_133: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_134: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_136: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_137: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut r_141: Arc<str> = Arc::<str>::from("");
let mut x_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_144: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut x_145: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_146: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_148: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_149: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_150: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_151: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_152: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_153: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_155: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_156: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut r_160: Arc<str> = Arc::<str>::from("");
let mut x_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_164: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut x_165: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_166: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_167: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_168: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_175: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_176: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_177: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>);
let mut x_178: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_179: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_180: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_181: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_182: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_183: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_184: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut v_186: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_187: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut r_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_191: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_192: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_193: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: u8 = 0u8;
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut r_203: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_204: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_205: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_206: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_207: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_208: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_209: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut x_210: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_214: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_215: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_216: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut x_217: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_221: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_222: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_223: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_224: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_225: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_226: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_227: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut x_228: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_229: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_230: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut x_231: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_235: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_236: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_237: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut x_238: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_242: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_243: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_244: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_245: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_246: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_247: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_248: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_249: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_250: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_251: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_252: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_253: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_260: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_261: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_262: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_263: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_264: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_265: Big = Big::default();
let mut t_266: Big = Big::default();
let mut t_267: u8 = 0u8;
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_271: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_275: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_276: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_277: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_281: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_282: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_283: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_284: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_288: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_292: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_293: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_301: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_302: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_306: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_310: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_311: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_315: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_319: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_320: u8 = 0u8;
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_324: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_328: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_332: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_336: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_340: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Arc<str> = Arc::<str>::from("");
let mut t_343: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_344: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_352: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_356: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_360: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_361: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_365: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_369: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_373: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_374: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_375: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut t_377: Arc<str> = Arc::<str>::from("");
let mut t_378: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_379: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_381: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_382: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_383: Arc<str> = Arc::<str>::from("");
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut t_385: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_388: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_389: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_390: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_391: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_392: Arc<str> = Arc::<str>::from("");
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_395: Arc<str> = Arc::<str>::from("");
let mut v_396: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_404: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_408: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_412: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_413: Arc<str> = Arc::<str>::from("");
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_416: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_420: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_2));
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_8 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_7));
t_9 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_8)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_9, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
t_16 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_17 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_16));
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_22 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_21));
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_22)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_27 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_26));
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_27)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_32 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_31));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_36 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_35));
t_37 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_36)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_37, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_41 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_40));
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_41)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_45 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_44));
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_45)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_47 = __f0.clone();
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_49 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_48));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_52));
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_53)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_57 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_56));
t_58 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_57)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_58, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_61 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_60));
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_61)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_65 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_64));
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_65)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_67 = __f0.clone();
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_69 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_68));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_72));
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_73)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_77 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_76));
t_78 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_77)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_78, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_81 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_80));
t_82 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_81)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_82, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_85 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_84));
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_85)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_89 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_88));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_92));
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_93)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_95 = __f0.clone();
t_96 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_97 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_96));
t_98 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_97)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_98, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
t_101 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_102 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_101));
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_102)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
t_106 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_107 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_106));
t_108 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_107)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_108, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_111 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_110));
t_112 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_111)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_112, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_113 = __f0.clone();
t_114 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_115 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_114));
t_116 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_115)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_116, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_119 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_118));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_123 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_122));
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_123)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_125 = __f0.clone();
x_126 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_127 = v_125.f_0.clone();
t_128 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_129 = x_126.f_0.clone();
x_130 = k_std_map_get_45faa19e_u(t_128, t_129, x_127.clone());
t_131 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_132 = x_126.f_0.clone();
x_133 = k_std_map_insert_8c89215b_u(t_131, t_132, x_127.clone(), v_125);
t_134 = x_126.f_1.clone();
t_135 = x_126.f_2.clone();
t_136 = Tstrata_types_LedgerDeclarations { f_0: x_133, f_1: t_134, f_2: t_135 };
x_137 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_136);
{ let __nm_s = x_130;
match &*__nm_s.v {
__nm_Tstd_Option_b2aeaf5b::C0 => {
t_138 = x_127.f_0.clone();
r_141 = __nm_cat(&*(Arc::<str>::from("declare ledger unit ")), &*(t_138));
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
v_139 = __f0.clone();
t_140 = x_127.f_0.clone();
r_141 = __nm_cat(&*(Arc::<str>::from("redeclare ledger unit ")), &*(t_140));
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
t_143 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(x_142)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_143, f_1: x_137 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_144 = __f0.clone();
x_145 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_146 = v_144.f_0.clone();
t_147 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_148 = x_145.f_1.clone();
x_149 = k_std_map_get_9b4ae5b4_u(t_147, t_148, x_146.clone());
t_150 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_151 = x_145.f_1.clone();
x_152 = k_std_map_insert_5d476e96_u(t_150, t_151, x_146.clone(), v_144);
t_153 = x_145.f_0.clone();
t_154 = x_145.f_2.clone();
t_155 = Tstrata_types_LedgerDeclarations { f_0: t_153, f_1: x_152, f_2: t_154 };
x_156 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_155);
{ let __nm_s = x_149;
match &*__nm_s.v {
__nm_Tstd_Option_3b4505b3::C0 => {
t_157 = x_146.f_0.clone();
r_160 = __nm_cat(&*(Arc::<str>::from("declare ledger pool ")), &*(t_157));
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_158 = __f0.clone();
t_159 = x_146.f_0.clone();
r_160 = __nm_cat(&*(Arc::<str>::from("redeclare ledger pool ")), &*(t_159));
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(x_161)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: x_156 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
t_164 = v_163.f_1.clone();
{ let __nm_s = t_164;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
x_165 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_166 = x_165.f_2.clone();
t_167 = v_163.f_6.clone();
x_168 = k_strata_kernel_ledger_scope_text_dc8db58d(t_167);
t_174 = { let __c0 = v_163.f_0.clone(); let __c1 = v_163.f_1.clone(); let __c2 = x_168; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_change_83412a87_u_l_169(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_175 = k_std_array_filter_8eab7c17_u(t_174, x_166);
x_176 = { let mut __t = x_175; let __v = v_163.clone(); __nm_push("strata.kernel.ledger.apply_change", &mut __t, __v); __t };
t_177 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
x_178 = k_std_array_sort_3cd471a2_u(t_177, x_176);
t_179 = x_165.f_0.clone();
t_180 = x_165.f_1.clone();
x_181 = Tstrata_types_LedgerDeclarations { f_0: t_179, f_1: t_180, f_2: x_178 };
x_182 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, x_181);
t_183 = v_163.f_1.clone();
{ let __nm_s = t_183;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_184 = v_163.f_0.clone();
t_185 = t_184.f_0.clone();
r_189 = __nm_cat(&*(Arc::<str>::from("set the limits of ledger unit ")), &*(t_185));
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_186 = __f0.clone();
t_187 = v_163.f_0.clone();
t_188 = t_187.f_0.clone();
r_189 = __nm_cat(&*(Arc::<str>::from("set the limits of one account of ledger unit ")), &*(t_188));
}
_ => {
__nm_trap();
}
}
}
t_190 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(r_189)) };
r_204 = Tstd_Tuple2_19b4253f { f_0: t_190, f_1: x_182 };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_191 = __f0.clone();
t_192 = Arc::new(Vec::<Arc<str>>::new());
x_193 = k_strata_kernel_ledger_limit_problems_6737f82c_u(a0.clone(), v_163.clone(), t_192);
t_194 = Big::S(0i64);
t_195 = __nm_bofu((((x_193.len() as u64)) as u128));
t_196 = __nm_blt(t_194, t_195);
if (t_196) != 0 {
t_197 = Big::S(0i64);
t_198 = __nm_bofu((((x_193.len() as u64)) as u128));
if (((__nm_blt(t_197.clone(), Big::S(0i64))) | (__nm_ble(t_198, t_197.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.apply_change", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_199 = x_193[__nm_ix(((__nm_btos(t_197)) as u64))].clone();
r_203 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_199)) };
} else {
t_200 = v_163.f_0.clone();
t_201 = t_200.f_0.clone();
t_202 = __nm_cat(&*(Arc::<str>::from("set the limits of one account of ledger unit ")), &*(t_201));
r_203 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_202)) };
}
r_204 = Tstd_Tuple2_19b4253f { f_0: r_203, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_420 = r_204;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_205 = __f0.clone();
{ let __nm_s = v_205;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_206 = __f0.clone();
x_207 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_208 = x_207.f_0.clone();
t_209 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
x_210 = k_std_map_get_45faa19e_u(t_209, x_208.clone(), v_206.clone());
{ let __nm_s = x_210;
match &*__nm_s.v {
__nm_Tstd_Option_b2aeaf5b::C0 => {
t_211 = v_206.f_0.clone();
t_212 = __nm_cat(&*(Arc::<str>::from("no ledger unit ")), &*(t_211));
t_213 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_212)) };
t_214 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, x_207);
r_226 = Tstd_Tuple2_19b4253f { f_0: t_213, f_1: t_214 };
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
v_215 = __f0.clone();
t_216 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
x_217 = k_std_map_remove_6044d2df_u(t_216, x_208, v_206.clone());
t_218 = v_206.f_0.clone();
t_219 = __nm_cat(&*(Arc::<str>::from("remove ledger unit ")), &*(t_218));
t_220 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_219)) };
t_221 = x_207.f_1.clone();
t_222 = x_207.f_2.clone();
t_223 = Tstrata_types_LedgerDeclarations { f_0: x_217, f_1: t_221, f_2: t_222 };
t_224 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_223);
t_225 = k_strata_kernel_ledger_tidy_0aa49ba2(t_224);
r_226 = Tstd_Tuple2_19b4253f { f_0: t_220, f_1: t_225 };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_226;
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_227 = __f0.clone();
x_228 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_229 = x_228.f_1.clone();
t_230 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
x_231 = k_std_map_get_9b4ae5b4_u(t_230, x_229.clone(), v_227.clone());
{ let __nm_s = x_231;
match &*__nm_s.v {
__nm_Tstd_Option_3b4505b3::C0 => {
t_232 = v_227.f_0.clone();
t_233 = __nm_cat(&*(Arc::<str>::from("no ledger pool ")), &*(t_232));
t_234 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_233)) };
t_235 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, x_228);
r_247 = Tstd_Tuple2_19b4253f { f_0: t_234, f_1: t_235 };
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_236 = __f0.clone();
t_237 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
x_238 = k_std_map_remove_5a2e0fe2_u(t_237, x_229, v_227.clone());
t_239 = v_227.f_0.clone();
t_240 = __nm_cat(&*(Arc::<str>::from("remove ledger pool ")), &*(t_239));
t_241 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_240)) };
t_242 = x_228.f_0.clone();
t_243 = x_228.f_2.clone();
t_244 = Tstrata_types_LedgerDeclarations { f_0: t_242, f_1: x_238, f_2: t_243 };
t_245 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_244);
t_246 = k_strata_kernel_ledger_tidy_0aa49ba2(t_245);
r_247 = Tstd_Tuple2_19b4253f { f_0: t_241, f_1: t_246 };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_247;
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_248 = __f0.clone();
v_249 = __f1.clone();
v_250 = __f2.clone();
{ let __nm_s = v_249.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
x_251 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_252 = x_251.f_2.clone();
x_253 = k_strata_kernel_ledger_scope_text_dc8db58d(v_250);
t_259 = { let __c0 = v_248.clone(); let __c1 = v_249; let __c2 = x_253; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_change_83412a87_u_l_254(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_260 = k_std_array_filter_8eab7c17_u(t_259, x_252.clone());
t_261 = x_251.f_0.clone();
t_262 = x_251.f_1.clone();
t_263 = Tstrata_types_LedgerDeclarations { f_0: t_261, f_1: t_262, f_2: x_260.clone() };
x_264 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_263);
t_265 = __nm_bofu((((x_260.len() as u64)) as u128));
t_266 = __nm_bofu((((x_252.len() as u64)) as u128));
t_267 = __nm_beq(t_265, t_266);
if (t_267) != 0 {
t_268 = v_248.f_0.clone();
t_269 = __nm_cat(&*(Arc::<str>::from("no such limit of ledger unit ")), &*(t_268));
t_270 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_269)) };
t_271 = k_strata_kernel_ledger_tidy_0aa49ba2(x_264);
r_276 = Tstd_Tuple2_19b4253f { f_0: t_270, f_1: t_271 };
} else {
t_272 = v_248.f_0.clone();
t_273 = __nm_cat(&*(Arc::<str>::from("remove a limit of ledger unit ")), &*(t_272));
t_274 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_273)) };
t_275 = k_strata_kernel_ledger_tidy_0aa49ba2(x_264);
r_276 = Tstd_Tuple2_19b4253f { f_0: t_274, f_1: t_275 };
}
r_281 = r_276;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_277 = __f0.clone();
t_278 = v_248.f_0.clone();
t_279 = __nm_cat(&*(Arc::<str>::from("remove a limit of one account of ledger unit ")), &*(t_278));
t_280 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_279)) };
r_281 = Tstd_Tuple2_19b4253f { f_0: t_280, f_1: a0 };
}
_ => {
__nm_trap();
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
r_420 = r_282;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_283 = __f0.clone();
v_284 = __f1.clone();
t_285 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_286 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_285));
t_287 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_286)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_287, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_288 = __f0.clone();
t_289 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_290 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_289));
t_291 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_290)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_291, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_292 = __f0.clone();
v_293 = __f1.clone();
t_294 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_295 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_294));
t_296 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_295)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_296, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_297 = __f0.clone();
t_298 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_299 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_298));
t_300 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_299)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_300, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_301 = __f0.clone();
v_302 = __f1.clone();
t_303 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_304 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_303));
t_305 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_304)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_305, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_306 = __f0.clone();
t_307 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_308 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_307));
t_309 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_308)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_309, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_310 = __f0.clone();
v_311 = __f1.clone();
t_312 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_313 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_312));
t_314 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_313)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_314, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_315 = __f0.clone();
t_316 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_317 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_316));
t_318 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_317)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_318, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_319 = __f0.clone();
v_320 = __f1.clone();
t_321 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_322 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_321));
t_323 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_322)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_323, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_324 = __f0.clone();
t_325 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_326 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_325));
t_327 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_326)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_327, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_328 = __f0.clone();
t_329 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_330 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_329));
t_331 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_330)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_331, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_332 = __f0.clone();
t_333 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_334 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_333));
t_335 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_334)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_335, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_336 = __f0.clone();
t_337 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_338 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_337));
t_339 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_338)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_339, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_340 = __f0.clone();
t_341 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_342 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_341));
t_343 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_342)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_343, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_344 = __f0.clone();
t_345 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_346 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_345));
t_347 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_346)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_347, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_348 = __f0.clone();
t_349 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_350 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_349));
t_351 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_350)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_351, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_352 = __f0.clone();
t_353 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_354 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_353));
t_355 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_354)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_355, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_356 = __f0.clone();
t_357 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_358 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_357));
t_359 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_358)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_359, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_360 = __f0.clone();
v_361 = __f1.clone();
t_362 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_363 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_362));
t_364 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_363)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_364, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_365 = __f0.clone();
t_366 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_367 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_366));
t_368 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_367)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_368, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_369 = __f0.clone();
t_370 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_371 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_370));
t_372 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_371)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_372, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_373 = __f0.clone();
v_374 = __f1.clone();
v_375 = __f2.clone();
t_376 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_377 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_376));
t_378 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_377)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_378, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_379 = __f0.clone();
v_380 = __f1.clone();
v_381 = __f2.clone();
v_382 = __f3.clone();
t_383 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_384 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_383));
t_385 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_384)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_385, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_386 = __f0.clone();
v_387 = __f1.clone();
v_388 = __f2.clone();
v_389 = __f3.clone();
v_390 = __f4.clone();
v_391 = __f5.clone();
t_392 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_393 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_392));
t_394 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_393)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_394, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_395 = __f0.clone();
v_396 = __f1.clone();
t_397 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_398 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_397));
t_399 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_398)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_399, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_400 = __f0.clone();
t_401 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_402 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_401));
t_403 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_402)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_403, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_404 = __f0.clone();
t_405 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_406 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_405));
t_407 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_406)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_407, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_408 = __f0.clone();
t_409 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_410 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_409));
t_411 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_410)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_411, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_412 = __f0.clone();
t_413 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_414 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_413));
t_415 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_414)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_415, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_416 = __f0.clone();
t_417 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_418 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_417));
t_419 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_418)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_419, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_420;
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_l_169(mut cp_170: Tstrata_types_LedgerUnit, mut cp_171: Tstd_Option_fa0a2375, mut cp_172: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_173: u8 = 0u8;
t_173 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_170, cp_171, cp_172);
return ((t_173) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_l_254(mut cp_255: Tstrata_types_LedgerUnit, mut cp_256: Tstd_Option_fa0a2375, mut cp_257: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_258: u8 = 0u8;
t_258 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_255, cp_256, cp_257);
return ((t_258) ^ (1u8));
}

pub fn k_strata_kernel_ledger_declarations_mut_fb42078c(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_LedgerDeclarations {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_2: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut r_5: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = k_std_map_empty_51f5c724();
t_2 = k_std_map_empty_80467b7b();
t_3 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
r_5 = Tstrata_types_LedgerDeclarations { f_0: t_1, f_1: t_2, f_2: t_3 };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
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

pub fn k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerDeclarations) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
t_0 = Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C1(a1)) };
return Tstrata_types_TenantSchema { f_15: t_0, ..a0 };
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerLimit, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_27: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_41: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Big = Big::default();
let mut t_56: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Big = Big::default();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut r_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_72: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_73: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_74: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_75: i64 = 0i64;
let mut t_76: i64 = 0i64;
let mut t_77: u8 = 0u8;
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: i64 = 0i64;
let mut t_84: Big = Big::default();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: i64 = 0i64;
let mut t_89: Big = Big::default();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_97: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_98: i64 = 0i64;
let mut t_99: Big = Big::default();
let mut t_100: i64 = 0i64;
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: i64 = 0i64;
let mut t_110: Big = Big::default();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_117: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_118: i64 = 0i64;
let mut t_119: Big = Big::default();
let mut t_120: i64 = 0i64;
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: i64 = 0i64;
let mut t_130: Big = Big::default();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut r_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_138: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_139: u64 = 0u64;
let mut r_140: u8 = 0u8;
let mut t_141: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_142: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_143: u8 = 0u8;
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut r_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_153: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_154: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_155: u8 = 0u8;
let mut t_156: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_157: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_158: u8 = 0u8;
let mut t_159: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_160: u64 = 0u64;
let mut r_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut r_169: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_171: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_172: u8 = 0u8;
let mut r_173: u8 = 0u8;
let mut t_174: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_175: u64 = 0u64;
let mut r_176: u8 = 0u8;
let mut t_177: u8 = 0u8;
let mut t_178: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_179: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut r_183: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_184: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = Arc::new(Vec::<Arc<str>>::new());
t_2 = a1.f_0.clone();
t_3 = t_2.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(": unknown ledger unit ")));
t_6 = a1.f_0.clone();
t_7 = t_6.f_0.clone();
t_8 = __nm_cat(&*(t_5), &*(t_7));
t_9 = { let mut __t = t_1; let __v = t_8; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
r_184 = k_std_array_concat_2da9cacc_u(a2, t_9);
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_12 = v_10.f_0.clone();
t_13 = a1.f_0.clone();
t_14 = k_std_map_has_cccebae6_u(t_11, t_12, t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = Arc::new(Vec::<Arc<str>>::new());
t_17 = a1.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(": unknown ledger unit ")));
t_21 = a1.f_0.clone();
t_22 = t_21.f_0.clone();
t_23 = __nm_cat(&*(t_20), &*(t_22));
r_24 = { let mut __t = t_16; let __v = t_23; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_24 = Arc::new(Vec::<Arc<str>>::new());
}
t_25 = k_std_array_concat_2da9cacc_u(a2, r_24);
t_26 = a1.f_1.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_27 = a1.f_6.clone();
t_28 = k_strata_kernel_ledger_scope_text_dc8db58d(t_27);
t_29 = __nm_seq(&*(t_28), &*(Arc::<str>::from("")));
t_30 = ((t_29) ^ (1u8));
if (t_30) != 0 {
t_31 = Arc::new(Vec::<Arc<str>>::new());
t_32 = a1.f_0.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_33));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(": a limit of a unit names no scope")));
r_36 = { let mut __t = t_31; let __v = t_35; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_36 = Arc::new(Vec::<Arc<str>>::new());
}
r_53 = r_36;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_37 = __f0.clone();
{ let __nm_s = v_37;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_38 = __f0.clone();
r_52 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_39 = __f0.clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_41 = v_10.f_1.clone();
t_42 = k_std_map_has_b0354769_u(t_40, t_41, v_39.clone());
t_43 = ((t_42) ^ (1u8));
if (t_43) != 0 {
t_44 = Arc::new(Vec::<Arc<str>>::new());
t_45 = a1.f_0.clone();
t_46 = t_45.f_0.clone();
t_47 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(": unknown ledger pool ")));
t_49 = v_39.f_0.clone();
t_50 = __nm_cat(&*(t_48), &*(t_49));
r_51 = { let mut __t = t_44; let __v = t_50; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_51 = Arc::new(Vec::<Arc<str>>::new());
}
r_52 = r_51;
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
t_54 = k_std_array_concat_2da9cacc_u(t_25, r_53);
t_55 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_56 = a1.f_6.clone();
t_57 = k_strata_kernel_ledger_scope_text_dc8db58d(t_56);
t_58 = __nm_bofu(((__nm_sblen(&*(t_57))) as u128));
t_59 = __nm_blt(t_55, t_58);
if (t_59) != 0 {
t_60 = Arc::new(Vec::<Arc<str>>::new());
t_61 = a1.f_0.clone();
t_62 = t_61.f_0.clone();
t_63 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(": a scope is at most ")));
t_65 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_66 = __nm_bdec(t_65);
t_67 = __nm_cat(&*(t_64), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(" bytes")));
r_69 = { let mut __t = t_60; let __v = t_68; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_69 = Arc::new(Vec::<Arc<str>>::new());
}
t_70 = k_std_array_concat_2da9cacc_u(t_54, r_69);
t_71 = a1.f_2.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_94 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_72 = __f0.clone();
t_73 = a1.f_3.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_93 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_74 = __f0.clone();
t_75 = v_74.f_0.clone();
t_76 = v_72.f_0.clone();
t_77 = (((t_75) < (t_76)) as u8);
if (t_77) != 0 {
t_78 = Arc::new(Vec::<Arc<str>>::new());
t_79 = a1.f_0.clone();
t_80 = t_79.f_0.clone();
t_81 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(": the floor ")));
t_83 = v_72.f_0.clone();
t_84 = __nm_bofs(((t_83) as i128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(&*(t_82), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(" is above the cap ")));
t_88 = v_74.f_0.clone();
t_89 = __nm_bofs(((t_88) as i128));
t_90 = __nm_bdec(t_89);
t_91 = __nm_cat(&*(t_87), &*(t_90));
r_92 = { let mut __t = t_78; let __v = t_91; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_92 = Arc::new(Vec::<Arc<str>>::new());
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
t_95 = k_std_array_concat_2da9cacc_u(t_70, r_94);
t_96 = a1.f_2.clone();
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_115 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_97 = __f0.clone();
t_98 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_99 = __nm_bofs(((t_98) as i128));
t_100 = v_97.f_0.clone();
t_101 = __nm_bofs(((t_100) as i128));
t_102 = k_std_int_abs_033b994f(t_101);
t_103 = __nm_blt(t_99, t_102);
if (t_103) != 0 {
t_104 = Arc::new(Vec::<Arc<str>>::new());
t_105 = a1.f_0.clone();
t_106 = t_105.f_0.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(": ")));
t_109 = v_97.f_0.clone();
t_110 = __nm_bofs(((t_109) as i128));
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(&*(t_108), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(" is outside the range of an amount")));
r_114 = { let mut __t = t_104; let __v = t_113; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_114 = Arc::new(Vec::<Arc<str>>::new());
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
t_116 = a1.f_3.clone();
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_135 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_119 = __nm_bofs(((t_118) as i128));
t_120 = v_117.f_0.clone();
t_121 = __nm_bofs(((t_120) as i128));
t_122 = k_std_int_abs_033b994f(t_121);
t_123 = __nm_blt(t_119, t_122);
if (t_123) != 0 {
t_124 = Arc::new(Vec::<Arc<str>>::new());
t_125 = a1.f_0.clone();
t_126 = t_125.f_0.clone();
t_127 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_126));
t_128 = __nm_cat(&*(t_127), &*(Arc::<str>::from(": ")));
t_129 = v_117.f_0.clone();
t_130 = __nm_bofs(((t_129) as i128));
t_131 = __nm_bdec(t_130);
t_132 = __nm_cat(&*(t_128), &*(t_131));
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(" is outside the range of an amount")));
r_134 = { let mut __t = t_124; let __v = t_133; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_134 = Arc::new(Vec::<Arc<str>>::new());
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
t_136 = k_std_array_concat_2da9cacc_u(r_115, r_135);
t_137 = k_std_array_concat_2da9cacc_u(t_95, t_136);
t_138 = a1.f_4.clone();
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_140 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_139 = __f0.clone();
r_140 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_141 = a1.f_5.clone();
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_143 = 0u8;
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_142 = __f0.clone();
r_143 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_144 = k_std_eq_bool_1051e979_u(r_140, r_143);
t_145 = ((t_144) ^ (1u8));
if (t_145) != 0 {
t_146 = Arc::new(Vec::<Arc<str>>::new());
t_147 = a1.f_0.clone();
t_148 = t_147.f_0.clone();
t_149 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(": a cap per period needs its period, and a period its cap")));
r_151 = { let mut __t = t_146; let __v = t_150; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_151 = Arc::new(Vec::<Arc<str>>::new());
}
t_152 = k_std_array_concat_2da9cacc_u(t_137, r_151);
t_153 = a1.f_2.clone();
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_155 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_154 = __f0.clone();
r_155 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_156 = a1.f_3.clone();
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_158 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_157 = __f0.clone();
r_158 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_159 = a1.f_4.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_161 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_160 = __f0.clone();
r_161 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_162 = ((r_158) & (r_161));
t_163 = ((r_155) & (t_162));
if (t_163) != 0 {
t_164 = Arc::new(Vec::<Arc<str>>::new());
t_165 = a1.f_0.clone();
t_166 = t_165.f_0.clone();
t_167 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_166));
t_168 = __nm_cat(&*(t_167), &*(Arc::<str>::from(": sets no limit")));
r_169 = { let mut __t = t_164; let __v = t_168; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_169 = Arc::new(Vec::<Arc<str>>::new());
}
t_170 = k_std_array_concat_2da9cacc_u(t_152, r_169);
t_171 = a1.f_7.clone();
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_173 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_172 = __f0.clone();
r_173 = v_172;
}
_ => {
__nm_trap();
}
}
}
t_174 = a1.f_4.clone();
{ let __nm_s = t_174;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_176 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_175 = __f0.clone();
r_176 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_177 = ((r_173) & (r_176));
if (t_177) != 0 {
t_178 = Arc::new(Vec::<Arc<str>>::new());
t_179 = a1.f_0.clone();
t_180 = t_179.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_180));
t_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(": counts additions only, which needs a cap per period (WG-5598)")));
r_183 = { let mut __t = t_178; let __v = t_182; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_183 = Arc::new(Vec::<Arc<str>>::new());
}
r_184 = k_std_array_concat_2da9cacc_u(t_170, r_183);
}
_ => {
__nm_trap();
}
}
}
return r_184;
}

pub fn k_strata_kernel_ledger_same_limit_6a2fc594_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstd_Option_fa0a2375, mut a3: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>);
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: u8 = 0u8;
let mut v_5: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_6: u8 = 0u8;
let mut t_7: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_0, a1);
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { k_strata_types_LedgerOwner_eq_b29c5b6e(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>) };
t_3 = a0.f_1.clone();
t_4 = k_std_Option_eq_d797406e_u(t_2, t_3, a2.clone());
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_7 = a0.f_6.clone();
t_8 = k_strata_kernel_ledger_scope_text_dc8db58d(t_7);
t_9 = __nm_seq(&*(t_8), &*(a3));
t_10 = ((r_6) | (t_9));
t_11 = ((t_4) & (t_10));
return ((t_1) & (t_11));
}

pub fn k_strata_kernel_ledger_tidy_0aa49ba2(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
t_3 = k_std_map_size_8631b0f4(t_2);
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
t_6 = v_1.f_1.clone();
t_7 = k_std_map_size_25989d45(t_6);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
t_10 = v_1.f_2.clone();
t_11 = __nm_bofu((((t_10.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
t_14 = ((t_9) & (t_13));
r_15 = ((t_5) & (t_14));
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
r_16 = Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) };
} else {
r_16 = a0.f_15.clone();
}
return Tstrata_types_TenantSchema { f_15: r_16, ..a0 };
}

pub fn k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(mut a0: u8) -> i64 {
return (9007199254740991u64 as i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_object_meta_apply_d9188353_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_17: u8 = 0u8;
let mut t_18: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_30: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_36: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_40: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_41: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_52: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_56: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_57: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_62: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_67: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_72: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_76: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_77: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_81: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_82: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_86: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_87: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_92: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_97: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_101: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_102: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_107: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_111: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_112: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_117: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_122: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_123: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_129: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_134: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_139: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_144: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_149: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_153: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_154: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_159: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_164: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_169: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_174: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_175: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_176: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_180: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_183: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_184: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_185: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_186: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_187: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_188: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_189: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_190: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_191: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_192: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_195: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_196: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_197: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_198: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_199: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_203: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut t_206: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_210: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_211: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_212: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_213: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_214: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_215: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_216: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_217: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_218: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_219: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_220: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_223: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_225: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_226: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_227: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_234: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_235: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_236: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_237: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_238: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_239: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_240: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_241: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_242: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_243: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_246: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_247: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_248: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_249: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_250: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_254: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_261: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_262: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_263: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_264: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_265: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_266: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_267: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_268: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_269: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_270: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_271: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_274: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_275: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_276: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_277: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_278: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_285: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_288: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_289: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_290: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_291: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_292: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_293: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_294: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_295: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_296: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_297: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_300: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_301: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_302: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_303: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_304: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_308: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_312: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_315: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_316: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_317: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_318: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_319: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_320: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_321: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_322: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_323: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_324: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_325: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_328: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_329: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_330: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_331: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_332: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_339: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_342: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_343: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_344: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_345: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_346: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_347: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_348: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_349: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_350: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_351: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_354: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_355: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_356: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_357: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_358: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_362: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_366: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_369: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_370: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_371: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_372: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_373: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_374: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_375: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_376: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_377: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_378: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_379: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_380: Arc<str> = Arc::<str>::from("");
let mut t_381: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_382: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_383: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_384: u8 = 0u8;
let mut t_385: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_386: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_387: u8 = 0u8;
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_391: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_392: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_393: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_394: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_395: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_396: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_397: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_398: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_399: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_400: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_401: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_402: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_403: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_404: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_405: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_406: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_407: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_408: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_409: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_410: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_411: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_412: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_413: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_414: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_415: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_416: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_417: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_418: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_422: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_423: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_424: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_425: u8 = 0u8;
let mut t_426: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_427: u8 = 0u8;
let mut x_428: u8 = 0u8;
let mut t_429: Arc<str> = Arc::<str>::from("");
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_432: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_433: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_434: u8 = 0u8;
let mut t_435: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_436: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut x_437: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_438: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_439: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_440: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_441: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_442: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_443: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_444: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_445: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_446: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_447: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_448: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_449: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_450: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_451: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_452: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_453: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_454: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_455: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_456: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_457: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_458: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_459: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_460: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_461: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut x_462: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_463: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_464: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut t_467: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_468: Arc<str> = Arc::<str>::from("");
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_471: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_472: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_473: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_474: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_478: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_479: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_483: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_484: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut t_487: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_488: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_489: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_490: Arc<str> = Arc::<str>::from("");
let mut t_491: Arc<str> = Arc::<str>::from("");
let mut t_492: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_493: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_494: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_495: Arc<str> = Arc::<str>::from("");
let mut t_496: Arc<str> = Arc::<str>::from("");
let mut t_497: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_498: Arc<str> = Arc::<str>::from("");
let mut t_499: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_500: Arc<str> = Arc::<str>::from("");
let mut t_501: Arc<str> = Arc::<str>::from("");
let mut t_502: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_503: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_504: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_505: Arc<str> = Arc::<str>::from("");
let mut t_506: Arc<str> = Arc::<str>::from("");
let mut t_507: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_508: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_509: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_510: Arc<str> = Arc::<str>::from("");
let mut t_511: Arc<str> = Arc::<str>::from("");
let mut t_512: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_513: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_514: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_515: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_516: Arc<str> = Arc::<str>::from("");
let mut t_517: Arc<str> = Arc::<str>::from("");
let mut t_518: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_519: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_520: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_521: Arc<str> = Arc::<str>::from("");
let mut t_522: Arc<str> = Arc::<str>::from("");
let mut t_523: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_524: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_525: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_526: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_527: Arc<str> = Arc::<str>::from("");
let mut t_528: Arc<str> = Arc::<str>::from("");
let mut t_529: Arc<str> = Arc::<str>::from("");
let mut t_530: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_531: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_532: Arc<str> = Arc::<str>::from("");
let mut t_533: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_534: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_535: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_536: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_537: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_538: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_539: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_540: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_541: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_542: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_543: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_544: Arc<str> = Arc::<str>::from("");
let mut t_545: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_546: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_547: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_548: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_549: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_550: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_551: Arc<str> = Arc::<str>::from("");
let mut t_552: Arc<str> = Arc::<str>::from("");
let mut t_553: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_554: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_555: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_556: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_557: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_558: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_559: Arc<str> = Arc::<str>::from("");
let mut t_560: Arc<str> = Arc::<str>::from("");
let mut t_561: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_562: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_563: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_564: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_565: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_566: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_567: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_568: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_569: Arc<str> = Arc::<str>::from("");
let mut t_570: Arc<str> = Arc::<str>::from("");
let mut t_571: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_572: Arc<str> = Arc::<str>::from("");
let mut v_573: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_574: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_575: Arc<str> = Arc::<str>::from("");
let mut t_576: Arc<str> = Arc::<str>::from("");
let mut t_577: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_578: Arc<str> = Arc::<str>::from("");
let mut t_579: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_580: Arc<str> = Arc::<str>::from("");
let mut t_581: Arc<str> = Arc::<str>::from("");
let mut t_582: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_583: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_584: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_585: Arc<str> = Arc::<str>::from("");
let mut t_586: Arc<str> = Arc::<str>::from("");
let mut t_587: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_588: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_589: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_590: Arc<str> = Arc::<str>::from("");
let mut t_591: Arc<str> = Arc::<str>::from("");
let mut t_592: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_593: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_594: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_595: Arc<str> = Arc::<str>::from("");
let mut t_596: Arc<str> = Arc::<str>::from("");
let mut t_597: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_598: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_599: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_600: Arc<str> = Arc::<str>::from("");
let mut t_601: Arc<str> = Arc::<str>::from("");
let mut t_602: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_603: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(v_0, v_1)) };
t_3 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_2);
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(v_6, v_7)) };
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_8);
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_11 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_10)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_11, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
v_16 = __f4.clone();
v_17 = __f5.clone();
t_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C2(v_12, v_13, v_14, v_15, v_16, v_17)) };
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_18);
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_20)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
t_24 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C3(v_22, v_23)) };
t_25 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_24);
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_27 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_26)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_27, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
t_30 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(v_28, v_29)) };
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_30);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
t_36 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C5(v_34, v_35)) };
t_37 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_36);
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_39 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_38)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_39, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_40 = __f0.clone();
t_41 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(v_40)) };
t_42 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_41);
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_43)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(v_45, v_46)) };
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_47);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(v_51)) };
t_53 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_52);
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_55 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_54)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_55, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C9(v_56)) };
t_58 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_57);
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_59)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(v_61)) };
t_63 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_62);
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_65 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_64)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_65, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_66 = __f0.clone();
t_67 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_66)) };
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_67);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(v_71)) };
t_73 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_72);
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_74)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_76 = __f0.clone();
t_77 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_76)) };
t_78 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_77);
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_80 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_79)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_80, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_81 = __f0.clone();
t_82 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C14(v_81)) };
t_83 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_82);
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_85 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_84)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_85, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_86 = __f0.clone();
t_87 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_86)) };
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_87);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_91 = __f0.clone();
t_92 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(v_91)) };
t_93 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_92);
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_95 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_94)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_95, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_96 = __f0.clone();
t_97 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C17(v_96)) };
t_98 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_97);
t_99 = __nm_cat(&*(t_98), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_101 = __f0.clone();
t_102 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(v_101)) };
t_103 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_102);
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_104)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_106 = __f0.clone();
t_107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C19(v_106)) };
t_108 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_107);
t_109 = __nm_cat(&*(t_108), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_110 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_109)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_110, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_111 = __f0.clone();
t_112 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(v_111)) };
t_113 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_112);
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_114)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_116)) };
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_117);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
t_123 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C22(v_121, v_122)) };
t_124 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_123);
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_125)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
t_129 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C23(v_127, v_128)) };
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_129);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_133 = __f0.clone();
t_134 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(v_133)) };
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_134);
t_136 = __nm_cat(&*(t_135), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_136)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_137, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_138 = __f0.clone();
t_139 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C25(v_138)) };
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_139);
t_141 = __nm_cat(&*(t_140), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_143 = __f0.clone();
t_144 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C26(v_143)) };
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_144);
t_146 = __nm_cat(&*(t_145), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_146)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_148 = __f0.clone();
t_149 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C27(v_148)) };
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_149);
t_151 = __nm_cat(&*(t_150), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_152 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_151)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_152, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_153 = __f0.clone();
t_154 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_153)) };
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_154);
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_156)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_158 = __f0.clone();
t_159 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_158)) };
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_159);
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
t_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_163)) };
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_164);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_168 = __f0.clone();
t_169 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_168)) };
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_169);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_173 = __f0.clone();
v_174 = __f1.clone();
t_175 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_173.clone());
{ let __nm_s = t_175;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_176 = __f0.clone();
t_177 = v_173.f_0.clone();
t_178 = __nm_cat(&*(Arc::<str>::from("set retention of ")), &*(t_177));
t_179 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_178)) };
t_180 = v_176.f_0.clone();
t_181 = v_176.f_1.clone();
t_182 = v_176.f_2.clone();
t_183 = v_176.f_3.clone();
t_184 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_174)) };
t_185 = v_176.f_5.clone();
t_186 = v_176.f_6.clone();
t_187 = v_176.f_7.clone();
t_188 = v_176.f_8.clone();
t_189 = v_176.f_9.clone();
t_190 = v_176.f_10.clone();
t_191 = Tstrata_types_ObjectTypeDef { f_0: t_180, f_1: t_181, f_2: t_182, f_3: t_183, f_4: t_184, f_5: t_185, f_6: t_186, f_7: t_187, f_8: t_188, f_9: t_189, f_10: t_190 };
t_192 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_173, t_191);
r_195 = Tstd_Tuple2_19b4253f { f_0: t_179, f_1: t_192 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_193 = __f0.clone();
t_194 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_193)) };
r_195 = Tstd_Tuple2_19b4253f { f_0: t_194, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_195;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_196 = __f0.clone();
t_197 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_196.clone());
{ let __nm_s = t_197;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_198 = __f0.clone();
t_199 = v_198.f_4.clone();
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
t_200 = v_196.f_0.clone();
t_201 = __nm_cat(&*(t_200), &*(Arc::<str>::from(" declares no retention")));
t_202 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_201)) };
r_220 = Tstd_Tuple2_19b4253f { f_0: t_202, f_1: a0 };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_203 = __f0.clone();
t_204 = v_196.f_0.clone();
t_205 = __nm_cat(&*(Arc::<str>::from("clear retention of ")), &*(t_204));
t_206 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_205)) };
t_207 = v_198.f_0.clone();
t_208 = v_198.f_1.clone();
t_209 = v_198.f_2.clone();
t_210 = v_198.f_3.clone();
t_211 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
t_212 = v_198.f_5.clone();
t_213 = v_198.f_6.clone();
t_214 = v_198.f_7.clone();
t_215 = v_198.f_8.clone();
t_216 = v_198.f_9.clone();
t_217 = v_198.f_10.clone();
t_218 = Tstrata_types_ObjectTypeDef { f_0: t_207, f_1: t_208, f_2: t_209, f_3: t_210, f_4: t_211, f_5: t_212, f_6: t_213, f_7: t_214, f_8: t_215, f_9: t_216, f_10: t_217 };
t_219 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_196, t_218);
r_220 = Tstd_Tuple2_19b4253f { f_0: t_206, f_1: t_219 };
}
_ => {
__nm_trap();
}
}
}
r_223 = r_220;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_221 = __f0.clone();
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_221)) };
r_223 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_223;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_224 = __f0.clone();
v_225 = __f1.clone();
t_226 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_224.clone());
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_227 = __f0.clone();
t_228 = v_224.f_0.clone();
t_229 = __nm_cat(&*(Arc::<str>::from("set publication of ")), &*(t_228));
t_230 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_229)) };
t_231 = v_227.f_0.clone();
t_232 = v_227.f_1.clone();
t_233 = v_227.f_2.clone();
t_234 = v_227.f_3.clone();
t_235 = v_227.f_4.clone();
t_236 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C1(v_225)) };
t_237 = v_227.f_6.clone();
t_238 = v_227.f_7.clone();
t_239 = v_227.f_8.clone();
t_240 = v_227.f_9.clone();
t_241 = v_227.f_10.clone();
t_242 = Tstrata_types_ObjectTypeDef { f_0: t_231, f_1: t_232, f_2: t_233, f_3: t_234, f_4: t_235, f_5: t_236, f_6: t_237, f_7: t_238, f_8: t_239, f_9: t_240, f_10: t_241 };
t_243 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_224, t_242);
r_246 = Tstd_Tuple2_19b4253f { f_0: t_230, f_1: t_243 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_244 = __f0.clone();
t_245 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_244)) };
r_246 = Tstd_Tuple2_19b4253f { f_0: t_245, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_246;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_247 = __f0.clone();
t_248 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_247.clone());
{ let __nm_s = t_248;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_249 = __f0.clone();
t_250 = v_249.f_5.clone();
{ let __nm_s = t_250;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
t_251 = v_247.f_0.clone();
t_252 = __nm_cat(&*(t_251), &*(Arc::<str>::from(" declares no publication")));
t_253 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_252)) };
r_271 = Tstd_Tuple2_19b4253f { f_0: t_253, f_1: a0 };
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_254 = __f0.clone();
t_255 = v_247.f_0.clone();
t_256 = __nm_cat(&*(Arc::<str>::from("clear publication of ")), &*(t_255));
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_256)) };
t_258 = v_249.f_0.clone();
t_259 = v_249.f_1.clone();
t_260 = v_249.f_2.clone();
t_261 = v_249.f_3.clone();
t_262 = v_249.f_4.clone();
t_263 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
t_264 = v_249.f_6.clone();
t_265 = v_249.f_7.clone();
t_266 = v_249.f_8.clone();
t_267 = v_249.f_9.clone();
t_268 = v_249.f_10.clone();
t_269 = Tstrata_types_ObjectTypeDef { f_0: t_258, f_1: t_259, f_2: t_260, f_3: t_261, f_4: t_262, f_5: t_263, f_6: t_264, f_7: t_265, f_8: t_266, f_9: t_267, f_10: t_268 };
t_270 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_247, t_269);
r_271 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: t_270 };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_271;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_272 = __f0.clone();
t_273 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_272)) };
r_274 = Tstd_Tuple2_19b4253f { f_0: t_273, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_274;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_275 = __f0.clone();
v_276 = __f1.clone();
t_277 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_275.clone());
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_278 = __f0.clone();
t_279 = v_275.f_0.clone();
t_280 = __nm_cat(&*(Arc::<str>::from("set language field of ")), &*(t_279));
t_281 = __nm_cat(&*(t_280), &*(Arc::<str>::from(" to ")));
t_282 = v_276.f_0.clone();
t_283 = __nm_cat(&*(t_281), &*(t_282));
t_284 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_283)) };
t_285 = v_278.f_0.clone();
t_286 = v_278.f_1.clone();
t_287 = v_278.f_2.clone();
t_288 = v_278.f_3.clone();
t_289 = v_278.f_4.clone();
t_290 = v_278.f_5.clone();
t_291 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_276)) };
t_292 = v_278.f_7.clone();
t_293 = v_278.f_8.clone();
t_294 = v_278.f_9.clone();
t_295 = v_278.f_10.clone();
t_296 = Tstrata_types_ObjectTypeDef { f_0: t_285, f_1: t_286, f_2: t_287, f_3: t_288, f_4: t_289, f_5: t_290, f_6: t_291, f_7: t_292, f_8: t_293, f_9: t_294, f_10: t_295 };
t_297 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_275, t_296);
r_300 = Tstd_Tuple2_19b4253f { f_0: t_284, f_1: t_297 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_298 = __f0.clone();
t_299 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_298)) };
r_300 = Tstd_Tuple2_19b4253f { f_0: t_299, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_300;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_301 = __f0.clone();
t_302 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_301.clone());
{ let __nm_s = t_302;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_303 = __f0.clone();
t_304 = v_303.f_6.clone();
{ let __nm_s = t_304;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_305 = v_301.f_0.clone();
t_306 = __nm_cat(&*(t_305), &*(Arc::<str>::from(" declares no language field")));
t_307 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_306)) };
r_325 = Tstd_Tuple2_19b4253f { f_0: t_307, f_1: a0 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_308 = __f0.clone();
t_309 = v_301.f_0.clone();
t_310 = __nm_cat(&*(Arc::<str>::from("clear language field of ")), &*(t_309));
t_311 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_310)) };
t_312 = v_303.f_0.clone();
t_313 = v_303.f_1.clone();
t_314 = v_303.f_2.clone();
t_315 = v_303.f_3.clone();
t_316 = v_303.f_4.clone();
t_317 = v_303.f_5.clone();
t_318 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_319 = v_303.f_7.clone();
t_320 = v_303.f_8.clone();
t_321 = v_303.f_9.clone();
t_322 = v_303.f_10.clone();
t_323 = Tstrata_types_ObjectTypeDef { f_0: t_312, f_1: t_313, f_2: t_314, f_3: t_315, f_4: t_316, f_5: t_317, f_6: t_318, f_7: t_319, f_8: t_320, f_9: t_321, f_10: t_322 };
t_324 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_301, t_323);
r_325 = Tstd_Tuple2_19b4253f { f_0: t_311, f_1: t_324 };
}
_ => {
__nm_trap();
}
}
}
r_328 = r_325;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_326 = __f0.clone();
t_327 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_326)) };
r_328 = Tstd_Tuple2_19b4253f { f_0: t_327, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_328;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_329 = __f0.clone();
v_330 = __f1.clone();
t_331 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_329.clone());
{ let __nm_s = t_331;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_332 = __f0.clone();
t_333 = v_329.f_0.clone();
t_334 = __nm_cat(&*(Arc::<str>::from("set translation group of ")), &*(t_333));
t_335 = __nm_cat(&*(t_334), &*(Arc::<str>::from(" to ")));
t_336 = v_330.f_0.clone();
t_337 = __nm_cat(&*(t_335), &*(t_336));
t_338 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_337)) };
t_339 = v_332.f_0.clone();
t_340 = v_332.f_1.clone();
t_341 = v_332.f_2.clone();
t_342 = v_332.f_3.clone();
t_343 = v_332.f_4.clone();
t_344 = v_332.f_5.clone();
t_345 = v_332.f_6.clone();
t_346 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_330)) };
t_347 = v_332.f_8.clone();
t_348 = v_332.f_9.clone();
t_349 = v_332.f_10.clone();
t_350 = Tstrata_types_ObjectTypeDef { f_0: t_339, f_1: t_340, f_2: t_341, f_3: t_342, f_4: t_343, f_5: t_344, f_6: t_345, f_7: t_346, f_8: t_347, f_9: t_348, f_10: t_349 };
t_351 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_329, t_350);
r_354 = Tstd_Tuple2_19b4253f { f_0: t_338, f_1: t_351 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_352 = __f0.clone();
t_353 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_352)) };
r_354 = Tstd_Tuple2_19b4253f { f_0: t_353, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_354;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_355 = __f0.clone();
t_356 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_355.clone());
{ let __nm_s = t_356;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_357 = __f0.clone();
t_358 = v_357.f_7.clone();
{ let __nm_s = t_358;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_359 = v_355.f_0.clone();
t_360 = __nm_cat(&*(t_359), &*(Arc::<str>::from(" declares no translation group")));
t_361 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_360)) };
r_379 = Tstd_Tuple2_19b4253f { f_0: t_361, f_1: a0 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_362 = __f0.clone();
t_363 = v_355.f_0.clone();
t_364 = __nm_cat(&*(Arc::<str>::from("clear translation group of ")), &*(t_363));
t_365 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_364)) };
t_366 = v_357.f_0.clone();
t_367 = v_357.f_1.clone();
t_368 = v_357.f_2.clone();
t_369 = v_357.f_3.clone();
t_370 = v_357.f_4.clone();
t_371 = v_357.f_5.clone();
t_372 = v_357.f_6.clone();
t_373 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_374 = v_357.f_8.clone();
t_375 = v_357.f_9.clone();
t_376 = v_357.f_10.clone();
t_377 = Tstrata_types_ObjectTypeDef { f_0: t_366, f_1: t_367, f_2: t_368, f_3: t_369, f_4: t_370, f_5: t_371, f_6: t_372, f_7: t_373, f_8: t_374, f_9: t_375, f_10: t_376 };
t_378 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_355, t_377);
r_379 = Tstd_Tuple2_19b4253f { f_0: t_365, f_1: t_378 };
}
_ => {
__nm_trap();
}
}
}
r_382 = r_379;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_380 = __f0.clone();
t_381 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_380)) };
r_382 = Tstd_Tuple2_19b4253f { f_0: t_381, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_382;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_383 = __f0.clone();
v_384 = __f1.clone();
t_385 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_386 = a0.f_1.clone();
t_387 = k_std_map_has_603daa88_u(t_385, t_386, v_383.clone());
if (t_387) != 0 {
t_388 = v_383.f_0.clone();
t_389 = __nm_cat(&*(Arc::<str>::from("remove object ")), &*(t_388));
t_390 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_389)) };
t_391 = a0.f_0.clone();
t_392 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_393 = a0.f_1.clone();
t_394 = k_std_map_remove_2d915d96_u(t_392, t_393, v_383);
t_395 = a0.f_2.clone();
t_396 = a0.f_3.clone();
t_397 = a0.f_4.clone();
t_398 = a0.f_5.clone();
t_399 = a0.f_6.clone();
t_400 = a0.f_7.clone();
t_401 = a0.f_8.clone();
t_402 = a0.f_9.clone();
t_403 = a0.f_10.clone();
t_404 = a0.f_11.clone();
t_405 = a0.f_12.clone();
t_406 = a0.f_13.clone();
t_407 = a0.f_14.clone();
t_408 = a0.f_15.clone();
t_409 = a0.f_16.clone();
t_410 = a0.f_17.clone();
t_411 = a0.f_18.clone();
t_412 = a0.f_19.clone();
t_413 = a0.f_20.clone();
t_414 = a0.f_21.clone();
t_415 = a0.f_22.clone();
t_416 = a0.f_23.clone();
t_417 = a0.f_24.clone();
t_418 = Tstrata_types_TenantSchema { f_0: t_391, f_1: t_394, f_2: t_395, f_3: t_396, f_4: t_397, f_5: t_398, f_6: t_399, f_7: t_400, f_8: t_401, f_9: t_402, f_10: t_403, f_11: t_404, f_12: t_405, f_13: t_406, f_14: t_407, f_15: t_408, f_16: t_409, f_17: t_410, f_18: t_411, f_19: t_412, f_20: t_413, f_21: t_414, f_22: t_415, f_23: t_416, f_24: t_417 };
r_422 = Tstd_Tuple2_19b4253f { f_0: t_390, f_1: t_418 };
} else {
t_419 = v_383.f_0.clone();
t_420 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_419));
t_421 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_420)) };
r_422 = Tstd_Tuple2_19b4253f { f_0: t_421, f_1: a0 };
}
r_603 = r_422;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_423 = __f0.clone();
t_424 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_425 = k_strata_types_RoleId_eq_72a603d0_u(v_423.clone(), t_424);
t_426 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_427 = k_strata_types_RoleId_eq_72a603d0_u(v_423.clone(), t_426);
x_428 = ((t_425) | (t_427));
if (x_428) != 0 {
t_429 = v_423.f_0.clone();
t_430 = __nm_cat(&*(t_429), &*(Arc::<str>::from(" is built in")));
t_431 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_430)) };
r_472 = Tstd_Tuple2_19b4253f { f_0: t_431, f_1: a0 };
} else {
t_432 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_433 = a0.f_2.clone();
t_434 = k_std_map_has_17017063_u(t_432, t_433, v_423.clone());
if (t_434) != 0 {
t_435 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_436 = a0.f_2.clone();
x_437 = k_std_map_remove_14086a6b_u(t_435, t_436, v_423.clone());
t_438 = a0.f_0.clone();
t_439 = a0.f_1.clone();
t_440 = a0.f_3.clone();
t_441 = a0.f_4.clone();
t_442 = a0.f_5.clone();
t_443 = a0.f_6.clone();
t_444 = a0.f_7.clone();
t_445 = a0.f_8.clone();
t_446 = a0.f_9.clone();
t_447 = a0.f_10.clone();
t_448 = a0.f_11.clone();
t_449 = a0.f_12.clone();
t_450 = a0.f_13.clone();
t_451 = a0.f_14.clone();
t_452 = a0.f_15.clone();
t_453 = a0.f_16.clone();
t_454 = a0.f_17.clone();
t_455 = a0.f_18.clone();
t_456 = a0.f_19.clone();
t_457 = a0.f_20.clone();
t_458 = a0.f_21.clone();
t_459 = a0.f_22.clone();
t_460 = a0.f_23.clone();
t_461 = a0.f_24.clone();
x_462 = Tstrata_types_TenantSchema { f_0: t_438, f_1: t_439, f_2: x_437, f_3: t_440, f_4: t_441, f_5: t_442, f_6: t_443, f_7: t_444, f_8: t_445, f_9: t_446, f_10: t_447, f_11: t_448, f_12: t_449, f_13: t_450, f_14: t_451, f_15: t_452, f_16: t_453, f_17: t_454, f_18: t_455, f_19: t_456, f_20: t_457, f_21: t_458, f_22: t_459, f_23: t_460, f_24: t_461 };
t_463 = Arc::new(Vec::<Tstrata_types_Permission>::new());
x_464 = k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(x_462, v_423.clone(), t_463);
t_465 = v_423.f_0.clone();
t_466 = __nm_cat(&*(Arc::<str>::from("remove role ")), &*(t_465));
t_467 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_466)) };
r_471 = Tstd_Tuple2_19b4253f { f_0: t_467, f_1: x_464 };
} else {
t_468 = v_423.f_0.clone();
t_469 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_468));
t_470 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_469)) };
r_471 = Tstd_Tuple2_19b4253f { f_0: t_470, f_1: a0 };
}
r_472 = r_471;
}
r_603 = r_472;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_473 = __f0.clone();
t_474 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_473)) };
t_475 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_474);
t_476 = __nm_cat(&*(t_475), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_477 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_476)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_477, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_478 = __f0.clone();
t_479 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_478)) };
t_480 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_479);
t_481 = __nm_cat(&*(t_480), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_482 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_481)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_482, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_483 = __f0.clone();
t_484 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_483)) };
t_485 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_484);
t_486 = __nm_cat(&*(t_485), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_487 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_486)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_487, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_488 = __f0.clone();
t_489 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_488)) };
t_490 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_489);
t_491 = __nm_cat(&*(t_490), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_492 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_491)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_492, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_493 = __f0.clone();
t_494 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_493)) };
t_495 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_494);
t_496 = __nm_cat(&*(t_495), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_497 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_496)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_497, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_498 = __f0.clone();
t_499 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_498)) };
t_500 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_499);
t_501 = __nm_cat(&*(t_500), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_502 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_501)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_502, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_503 = __f0.clone();
t_504 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_503)) };
t_505 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_504);
t_506 = __nm_cat(&*(t_505), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_507 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_506)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_507, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_508 = __f0.clone();
t_509 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_508)) };
t_510 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_509);
t_511 = __nm_cat(&*(t_510), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_512 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_511)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_512, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_513 = __f0.clone();
v_514 = __f1.clone();
t_515 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(v_513, v_514)) };
t_516 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_515);
t_517 = __nm_cat(&*(t_516), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_518 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_517)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_518, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_519 = __f0.clone();
t_520 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C51(v_519)) };
t_521 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_520);
t_522 = __nm_cat(&*(t_521), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_523 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_522)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_523, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_524 = __f0.clone();
t_525 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_524.clone());
{ let __nm_s = t_525;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_526 = __f0.clone();
t_527 = v_524.f_0.clone();
t_528 = __nm_cat(&*(Arc::<str>::from("declare ")), &*(t_527));
t_529 = __nm_cat(&*(t_528), &*(Arc::<str>::from(" append-only")));
t_530 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_529)) };
t_531 = v_526.f_0.clone();
t_532 = v_526.f_1.clone();
t_533 = v_526.f_2.clone();
t_534 = v_526.f_3.clone();
t_535 = v_526.f_4.clone();
t_536 = v_526.f_5.clone();
t_537 = v_526.f_6.clone();
t_538 = v_526.f_7.clone();
t_539 = v_526.f_8.clone();
t_540 = v_526.f_9.clone();
t_541 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
t_542 = Tstrata_types_ObjectTypeDef { f_0: t_531, f_1: t_532, f_2: t_533, f_3: t_534, f_4: t_535, f_5: t_536, f_6: t_537, f_7: t_538, f_8: t_539, f_9: t_540, f_10: t_541 };
t_543 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_524, t_542);
r_546 = Tstd_Tuple2_19b4253f { f_0: t_530, f_1: t_543 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_544 = __f0.clone();
t_545 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_544)) };
r_546 = Tstd_Tuple2_19b4253f { f_0: t_545, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_546;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_547 = __f0.clone();
v_548 = __f1.clone();
v_549 = __f2.clone();
t_550 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_547, v_548, v_549)) };
t_551 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_550);
t_552 = __nm_cat(&*(t_551), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_553 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_552)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_553, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_554 = __f0.clone();
v_555 = __f1.clone();
v_556 = __f2.clone();
v_557 = __f3.clone();
t_558 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_554, v_555, v_556, v_557)) };
t_559 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_558);
t_560 = __nm_cat(&*(t_559), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_561 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_560)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_561, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_562 = __f0.clone();
v_563 = __f1.clone();
v_564 = __f2.clone();
v_565 = __f3.clone();
v_566 = __f4.clone();
v_567 = __f5.clone();
t_568 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C55(v_562, v_563, v_564, v_565, v_566, v_567)) };
t_569 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_568);
t_570 = __nm_cat(&*(t_569), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_571 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_570)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_571, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_572 = __f0.clone();
v_573 = __f1.clone();
t_574 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_572, v_573)) };
t_575 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_574);
t_576 = __nm_cat(&*(t_575), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_577 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_576)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_577, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_578 = __f0.clone();
t_579 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_578)) };
t_580 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_579);
t_581 = __nm_cat(&*(t_580), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_582 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_581)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_582, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_583 = __f0.clone();
t_584 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_583)) };
t_585 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_584);
t_586 = __nm_cat(&*(t_585), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_587 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_586)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_587, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_588 = __f0.clone();
t_589 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_588)) };
t_590 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_589);
t_591 = __nm_cat(&*(t_590), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_592 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_591)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_592, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_593 = __f0.clone();
t_594 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_593)) };
t_595 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_594);
t_596 = __nm_cat(&*(t_595), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_597 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_596)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_597, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_598 = __f0.clone();
t_599 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_598)) };
t_600 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(t_599);
t_601 = __nm_cat(&*(t_600), &*(Arc::<str>::from(" is not a change of an object type or a role")));
t_602 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_601)) };
r_603 = Tstd_Tuple2_19b4253f { f_0: t_602, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_603;
}

pub fn k_strata_kernel_object_meta_object_e137fa90_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_e536e12a {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_6: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = a1.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_3));
r_6 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
r_6 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_object_meta_object_put_948b4a5b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_ObjectTypeDef) -> Tstrata_types_TenantSchema {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_insert_45005843_u(t_0, t_1, a1, a2);
return Tstrata_types_TenantSchema { f_1: t_2, ..a0 };
}

pub fn k_strata_kernel_rewrite_Sub_cell_e41aa3ff(mut a0: Tstrata_kernel_rewrite_Sub) -> Tstd_Tuple2_8f02d251 {
let mut t_0: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_6: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: u8 = 0u8;
let mut r_13: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_16: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_19: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_22: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_23: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_24: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_25: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_27: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_28: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_29: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_30: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_31: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_32: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_33: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_34: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_35: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_36: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_37: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_38: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_39: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_40: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_41: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_42: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_43: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_44: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_45: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_46: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_47: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_48: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_49: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_51: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_52: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_53: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_55: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_58: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_61: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_62: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_63: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_64: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_65: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_66: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_67: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_69: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_70: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_71: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_72: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_73: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_74: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_75: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_76: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_77: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_80: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_82: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_85: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_87: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_90: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_92: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_95: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_97: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: u8 = 0u8;
let mut r_100: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_101: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_102: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_103: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_104: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_105: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_106: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_107: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_108: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_109: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_110: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_111: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_112: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_115: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_116: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_117: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_118: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_121: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_123: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_125: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_135: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_139: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut v_141: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_142: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_143: Arc<str> = Arc::<str>::from("");
let mut r_144: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_145: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_146: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_147: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_148: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_149: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_150: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_151: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_152: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_153: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_3;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_6;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
v_11 = __f4.clone();
v_12 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_13;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_16;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_19;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_22;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_24;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_27;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_28 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_29;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_30 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_31;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_32 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_33;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_34 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_35;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_36 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_37;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_38 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_39;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_40 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_41;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_42 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_43;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_44 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_45;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_46 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_47;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_48 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_49;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_50 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_51;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_52 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_53;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_54 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_55;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_58;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_61;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_62 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_63;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_64 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_65;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_66 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_67;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_68 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_69;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_70 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_71;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_72 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_73;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_74 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_75;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_76 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_77;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_80;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_81 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_82;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_85;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_86 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_87;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_90;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_91 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_92;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_95;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_96 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_97;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_100;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_101 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_102;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_103 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_104;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_105 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_106;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_107 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_108;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_109 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_110;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_111 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_112;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_113 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_114;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_115 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_116;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_117 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_118;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_121;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_122 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_123;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_124 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_125;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
v_128 = __f2.clone();
r_153 = Tstd_Tuple2_8f02d251 { f_0: v_126, f_1: v_127 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
v_132 = __f3.clone();
r_153 = Tstd_Tuple2_8f02d251 { f_0: v_129, f_1: v_130 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_133 = __f0.clone();
v_134 = __f1.clone();
v_135 = __f2.clone();
v_136 = __f3.clone();
v_137 = __f4.clone();
v_138 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_139;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_142;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_143 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_144;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_145 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_146;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_147 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_148;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_149 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_150;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_151 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.cell", &*(Arc::<str>::from("only a rewriting change is substituted")));
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
return r_153;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_17: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_18: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_19: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_34: u8 = 0u8;
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_41: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_42: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_44: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_45: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_46: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_48: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_49: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_50: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_51: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_52: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_53: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_54: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_56: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_57: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_62: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_64: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_65: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_66: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_67: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_68: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_69: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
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
let mut v_90: Arc<str> = Arc::<str>::from("");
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
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut v_113: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_114: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_115: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_116: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_117: u8 = 0u8;
let mut t_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: u8 = 0u8;
let mut t_123: u8 = 0u8;
let mut t_124: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Arc<str> = Arc::<str>::from("");
let mut r_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Arc<str> = Arc::<str>::from("");
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_136: u8 = 0u8;
let mut r_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_143: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_145: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_146: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_147: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_150: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_151: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_152: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_154: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_155: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_156: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_158: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_159: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_160: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_161: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_162: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_163: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_164: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_166: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_167: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_168: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_170: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_171: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_172: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_173: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_174: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_175: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_176: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_177: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_178: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_179: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_180: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_181: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_182: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_183: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_184: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_186: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_187: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_188: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_191: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_192: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_193: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_194: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_195: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_196: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_197: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_198: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_199: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_200: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_201: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_204: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_206: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_208: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_211: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_214: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_215: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_216: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_218: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_219: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_220: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_221: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_223: u8 = 0u8;
let mut r_224: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_225: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_226: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_227: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_228: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_229: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_230: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_231: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_232: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_233: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_235: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_236: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_237: Arc<str> = Arc::<str>::from("");
let mut r_238: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_239: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_240: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_241: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_242: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_244: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_245: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_246: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_247: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_249: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_250: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_251: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_252: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_254: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_255: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_256: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_257: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_259: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_260: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_261: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_262: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_263: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_264: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_265: Arc<str> = Arc::<str>::from("");
let mut v_266: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_267: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_268: Arc<str> = Arc::<str>::from("");
let mut r_269: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_270: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_271: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_272: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_273: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_274: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_275: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_276: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_278: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_281: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_282: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_283: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_284: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_285: u8 = 0u8;
let mut t_286: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: u8 = 0u8;
let mut t_289: u8 = 0u8;
let mut t_290: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_291: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_292: Arc<str> = Arc::<str>::from("");
let mut r_293: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_294: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_295: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_296: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_298: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_299: Arc<str> = Arc::<str>::from("");
let mut v_300: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_301: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_302: u8 = 0u8;
let mut r_303: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_304: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_305: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_306: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_307: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_308: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_309: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_310: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_311: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_312: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_313: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_314: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_315: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_316: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_317: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_318: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_319: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_320: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_321: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_322: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_323: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_324: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_325: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_326: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_327: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_328: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_329: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_330: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_331: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_332: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_333: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_334: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_335: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_336: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_337: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_338: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_339: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_340: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_341: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_342: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_343: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_344: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_345: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_346: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_347: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_348: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_350: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_351: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_352: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_353: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_354: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_355: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_356: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_357: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_358: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_359: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_360: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_361: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_362: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_363: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_364: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_365: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_366: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_367: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_368: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_369: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_370: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_371: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_372: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_373: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_374: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_375: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_376: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_377: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_378: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_379: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_381: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_382: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_383: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_384: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_385: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_388: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_389: u8 = 0u8;
let mut r_390: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_391: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_392: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_393: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_394: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_395: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_396: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_397: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_398: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_399: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_400: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_401: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_402: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_403: Arc<str> = Arc::<str>::from("");
let mut r_404: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_405: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_406: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_407: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_408: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_409: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_410: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_411: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_412: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_413: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_414: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_415: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_416: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_417: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_418: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_419: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_420: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_421: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_422: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_423: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_424: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_425: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_426: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_427: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_428: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_429: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_430: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_431: Arc<str> = Arc::<str>::from("");
let mut v_432: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_433: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_434: Arc<str> = Arc::<str>::from("");
let mut r_435: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_436: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_437: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_438: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_439: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_440: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_441: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_442: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_443: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_444: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_445: Arc<str> = Arc::<str>::from("");
let mut t_446: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_447: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_448: u8 = 0u8;
let mut t_449: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: u8 = 0u8;
let mut t_452: u8 = 0u8;
let mut t_453: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_454: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_455: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_456: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_457: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_458: u8 = 0u8;
let mut t_459: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_460: Arc<str> = Arc::<str>::from("");
let mut t_461: u8 = 0u8;
let mut t_462: u8 = 0u8;
let mut t_463: u8 = 0u8;
let mut t_464: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_467: Arc<str> = Arc::<str>::from("");
let mut t_468: Arc<str> = Arc::<str>::from("");
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Arc<str> = Arc::<str>::from("");
let mut t_471: Arc<str> = Arc::<str>::from("");
let mut t_472: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_473: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_474: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_475: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_476: Arc<str> = Arc::<str>::from("");
let mut v_477: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_478: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_479: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_480: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_481: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_482: Arc<str> = Arc::<str>::from("");
let mut r_483: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_484: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_485: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_486: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_487: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_488: Arc<str> = Arc::<str>::from("");
let mut r_489: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_490: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_491: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_492: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_493: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_494: Arc<str> = Arc::<str>::from("");
let mut r_495: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_496: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_497: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_498: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_499: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_500: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_501: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_502: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_503: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_504: Arc<str> = Arc::<str>::from("");
let mut r_505: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_506: Arc<str> = Arc::<str>::from("");
let mut r_507: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_508: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_509: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_510: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_511: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_512: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_513: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_514: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_515: Arc<str> = Arc::<str>::from("");
let mut r_516: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_517: Arc<str> = Arc::<str>::from("");
let mut r_518: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_519: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_520: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_521: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_522: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_523: Arc<str> = Arc::<str>::from("");
let mut r_524: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_525: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_526: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_527: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_528: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_529: Arc<str> = Arc::<str>::from("");
let mut r_530: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_531: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_532: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_533: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_534: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_535: Arc<str> = Arc::<str>::from("");
let mut r_536: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_537: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_538: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_539: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_540: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_541: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_542: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_543: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_544: Arc<str> = Arc::<str>::from("");
let mut r_545: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_546: Arc<str> = Arc::<str>::from("");
let mut r_547: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_548: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_549: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_550: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_551: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_552: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_553: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_554: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_555: Arc<str> = Arc::<str>::from("");
let mut r_556: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_557: Arc<str> = Arc::<str>::from("");
let mut r_558: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_559: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_560: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_561: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_562: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_563: Arc<str> = Arc::<str>::from("");
let mut r_564: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_565: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_566: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_567: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_568: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_569: Arc<str> = Arc::<str>::from("");
let mut r_570: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_571: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_572: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_573: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_574: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_575: Arc<str> = Arc::<str>::from("");
let mut r_576: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_577: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_578: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_579: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_580: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_581: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_582: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_583: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_584: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_585: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_586: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_587: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_588: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_589: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_590: Arc<str> = Arc::<str>::from("");
let mut r_591: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_592: Arc<str> = Arc::<str>::from("");
let mut r_593: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_594: Arc<str> = Arc::<str>::from("");
let mut r_595: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_596: Arc<str> = Arc::<str>::from("");
let mut r_597: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_598: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_599: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_600: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_601: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_602: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_603: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_604: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_605: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_606: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_607: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_608: Arc<str> = Arc::<str>::from("");
let mut r_609: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_610: Arc<str> = Arc::<str>::from("");
let mut r_611: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_612: Arc<str> = Arc::<str>::from("");
let mut r_613: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_614: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_615: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_616: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_617: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_618: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_619: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_620: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_621: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_622: Arc<str> = Arc::<str>::from("");
let mut r_623: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_624: Arc<str> = Arc::<str>::from("");
let mut r_625: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_626: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_627: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_628: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_629: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_630: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_631: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_632: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_633: Arc<str> = Arc::<str>::from("");
let mut r_634: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_635: Arc<str> = Arc::<str>::from("");
let mut r_636: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_637: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_638: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_639: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_640: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_641: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_642: Arc<str> = Arc::<str>::from("");
let mut r_643: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_644: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_645: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_646: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_647: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_648: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_649: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_650: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_651: Arc<str> = Arc::<str>::from("");
let mut r_652: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_653: Arc<str> = Arc::<str>::from("");
let mut r_654: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_655: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_656: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_657: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_658: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_659: Arc<str> = Arc::<str>::from("");
let mut r_660: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_661: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_1 = __f0.clone();
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_18 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_4)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_5 = __f0.clone();
t_6 = t_0.f_0.clone();
t_7 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_5, t_6);
t_8 = t_0.f_1.clone();
t_9 = t_8.f_0.clone();
t_10 = __nm_seq(&*(v_3.clone()), &*(t_9));
t_11 = ((t_7) & (t_10));
if (t_11) != 0 {
t_12 = k_strata_kernel_rewrite_Sub_var_2c295283_u(a0, v_2, v_3);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_13 = __f0.clone();
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_13)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
} else {
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_17 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_16)) };
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
r_661 = r_18;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_22 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_19, v_20, v_21)) };
r_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_22)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_23 = __f0.clone();
t_24 = a0.f_0.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
v_33 = __f4.clone();
v_34 = __f5.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_41 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_44 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_45 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_46 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_47 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_48 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_49 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_50 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_51 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_52 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_53 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_54 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_55 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_56 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_57 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_62 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_64 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_65 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_66 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_67 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_68 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_69 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_72 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_75 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_78 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_81 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_84 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_85 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_86 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_87 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_88 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_89 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_90 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_91 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_92 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_95 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_96 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
r_117 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
v_103 = __f3.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
v_106 = __f2.clone();
v_107 = __f3.clone();
v_108 = __f4.clone();
v_109 = __f5.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_112 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_113 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_114 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_115 = __f0.clone();
r_117 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_116 = __f0.clone();
r_117 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_117) != 0 {
t_118 = t_0.f_0.clone();
t_119 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_23.clone(), t_118);
t_120 = t_0.f_1.clone();
t_121 = t_120.f_0.clone();
t_122 = __nm_seq(&*(v_20.clone()), &*(t_121));
t_123 = ((t_119) & (t_122));
if (t_123) != 0 {
t_124 = a0.f_0.clone();
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_127;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_130;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
v_133 = __f2.clone();
v_134 = __f3.clone();
v_135 = __f4.clone();
v_136 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_137;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_140;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_143;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_146;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_147 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_148;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_151;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_152 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_153;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_154 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_155;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_156 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_157;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_158 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_159;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_160 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_161;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_162 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_163;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_164 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_165;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_166 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_167;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_168 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_169;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_170 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_171;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_172 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_173;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_174 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_175;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_176 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_177;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_178 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_179;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_180 = __f0.clone();
v_181 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_182;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_185;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_186 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_187;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_188 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_189;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_190 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_191;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_192 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_193;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_194 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_195;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_196 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_197;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_198 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_199;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_200 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_201;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_202 = __f0.clone();
v_203 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_204;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_205 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_206;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_209;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_210 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_211;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_214;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_215 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_216;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_219;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_220 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_221;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_222 = __f0.clone();
v_223 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_224;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_225 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_226;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_227 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_228;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_229 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_230;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_231 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_232;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_233 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_234;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_235 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_236;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_237 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_238;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_239 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_240;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_241 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_242;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_243 = __f0.clone();
v_244 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_245;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_246 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_247;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_248 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_249;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_250 = __f0.clone();
v_251 = __f1.clone();
v_252 = __f2.clone();
r_278 = v_252;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
v_256 = __f3.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_257;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
v_261 = __f3.clone();
v_262 = __f4.clone();
v_263 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_264;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_265 = __f0.clone();
v_266 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_267;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_268 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_269;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_270 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_271;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_272 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_273;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_274 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_275;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_276 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_278 = r_277;
}
_ => {
__nm_trap();
}
}
}
r_279 = r_278.f_0.clone();
} else {
r_279 = v_20.clone();
}
t_280 = a0.f_1.clone();
t_281 = Tstrata_types_FieldId { f_0: v_20 };
t_282 = k_strata_kernel_rewrite_reached_63eaa4d7_u(t_280, v_23, t_281);
{ let __nm_s = t_282;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_285 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_283 = __f0.clone();
t_284 = t_0.f_0.clone();
r_285 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_283, t_284);
}
_ => {
__nm_trap();
}
}
}
t_286 = t_0.f_1.clone();
t_287 = t_286.f_0.clone();
t_288 = __nm_seq(&*(v_21.clone()), &*(t_287));
t_289 = ((r_285) & (t_288));
if (t_289) != 0 {
t_290 = a0.f_0.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_291 = __f0.clone();
v_292 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_293;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_294 = __f0.clone();
v_295 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_296;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_297 = __f0.clone();
v_298 = __f1.clone();
v_299 = __f2.clone();
v_300 = __f3.clone();
v_301 = __f4.clone();
v_302 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_303;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_304 = __f0.clone();
v_305 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_306;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_307 = __f0.clone();
v_308 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_309;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_310 = __f0.clone();
v_311 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_312;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_313 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_314;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_315 = __f0.clone();
v_316 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_317;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_318 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_319;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_320 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_321;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_322 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_323;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_324 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_325;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_326 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_327;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_328 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_329;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_330 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_331;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_332 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_333;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_334 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_335;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_336 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_337;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_338 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_339;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_340 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_341;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_342 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_343;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_344 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_345;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_346 = __f0.clone();
v_347 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_348;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_349 = __f0.clone();
v_350 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_351;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_352 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_353;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_354 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_355;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_356 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_357;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_358 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_359;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_360 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_361;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_362 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_363;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_364 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_365;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_366 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_367;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_368 = __f0.clone();
v_369 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_370;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_371 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_372;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_373 = __f0.clone();
v_374 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_375;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_376 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_377;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_378 = __f0.clone();
v_379 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_380;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_381 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_382;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_383 = __f0.clone();
v_384 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_385;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_386 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_387;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_388 = __f0.clone();
v_389 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_390;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_391 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_392;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_393 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_394;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_395 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_396;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_397 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_398;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_399 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_400;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_401 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_402;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_403 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_404;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_405 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_406;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_407 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_408;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_409 = __f0.clone();
v_410 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_411;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_412 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_413;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_414 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_415;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_416 = __f0.clone();
v_417 = __f1.clone();
v_418 = __f2.clone();
r_444 = v_418;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_419 = __f0.clone();
v_420 = __f1.clone();
v_421 = __f2.clone();
v_422 = __f3.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_423;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_424 = __f0.clone();
v_425 = __f1.clone();
v_426 = __f2.clone();
v_427 = __f3.clone();
v_428 = __f4.clone();
v_429 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_430;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_431 = __f0.clone();
v_432 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_433;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_434 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_435;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_436 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_437;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_438 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_439;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_440 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_441;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_442 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*(Arc::<str>::from("not a rename")));
r_444 = r_443;
}
_ => {
__nm_trap();
}
}
}
r_445 = r_444.f_0.clone();
} else {
r_445 = v_21;
}
t_446 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_19, r_279, r_445)) };
r_474 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_446)) };
} else {
t_447 = t_0.f_0.clone();
t_448 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_23.clone(), t_447);
t_449 = t_0.f_1.clone();
t_450 = t_449.f_0.clone();
t_451 = __nm_seq(&*(v_20.clone()), &*(t_450));
t_452 = ((t_448) & (t_451));
t_453 = a0.f_1.clone();
t_454 = Tstrata_types_FieldId { f_0: v_20.clone() };
t_455 = k_strata_kernel_rewrite_reached_63eaa4d7_u(t_453, v_23, t_454);
{ let __nm_s = t_455;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_458 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_456 = __f0.clone();
t_457 = t_0.f_0.clone();
r_458 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_456, t_457);
}
_ => {
__nm_trap();
}
}
}
t_459 = t_0.f_1.clone();
t_460 = t_459.f_0.clone();
t_461 = __nm_seq(&*(v_21.clone()), &*(t_460));
t_462 = ((r_458) & (t_461));
t_463 = ((t_452) | (t_462));
if (t_463) != 0 {
t_464 = t_0.f_0.clone();
t_465 = t_464.f_0.clone();
t_466 = t_0.f_1.clone();
t_467 = t_466.f_0.clone();
t_468 = __nm_cat(&*(t_467), &*(Arc::<str>::from(" through a reference, which would take two steps after the move")));
t_469 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_468));
t_470 = __nm_cat(&*(t_465), &*(t_469));
t_471 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_470));
r_473 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_471)) };
} else {
t_472 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_19, v_20, v_21)) };
r_473 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_472)) };
}
r_474 = r_473;
}
r_475 = r_474;
}
_ => {
__nm_trap();
}
}
}
r_661 = r_475;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_476 = __f0.clone();
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C4 => {
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C5 => {
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_477 = __f0.clone();
r_661 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_478 = __f0.clone();
t_479 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_478);
{ let __nm_s = t_479;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_480 = __f0.clone();
t_481 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_480)) };
r_483 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_481)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_482 = __f0.clone();
r_483 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_482)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_483;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_484 = __f0.clone();
t_485 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_484);
{ let __nm_s = t_485;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_486 = __f0.clone();
t_487 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(v_486)) };
r_489 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_487)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_488 = __f0.clone();
r_489 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_488)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_489;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_490 = __f0.clone();
t_491 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_490);
{ let __nm_s = t_491;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_492 = __f0.clone();
t_493 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_492)) };
r_495 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_493)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_494 = __f0.clone();
r_495 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_494)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_495;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_496 = __f0.clone();
v_497 = __f1.clone();
v_498 = __f2.clone();
t_499 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_497);
{ let __nm_s = t_499;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_500 = __f0.clone();
t_501 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_498);
{ let __nm_s = t_501;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_502 = __f0.clone();
t_503 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_496, v_500, v_502)) };
r_505 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_503)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_504 = __f0.clone();
r_505 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_504)) };
}
_ => {
__nm_trap();
}
}
}
r_507 = r_505;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_506 = __f0.clone();
r_507 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_506)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_507;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_508 = __f0.clone();
v_509 = __f1.clone();
t_510 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_508);
{ let __nm_s = t_510;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_511 = __f0.clone();
t_512 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_509);
{ let __nm_s = t_512;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_513 = __f0.clone();
t_514 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_511, v_513)) };
r_516 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_514)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_515 = __f0.clone();
r_516 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_515)) };
}
_ => {
__nm_trap();
}
}
}
r_518 = r_516;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_517 = __f0.clone();
r_518 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_517)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_518;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_519 = __f0.clone();
t_520 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_519);
{ let __nm_s = t_520;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_521 = __f0.clone();
t_522 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_521)) };
r_524 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_522)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_523 = __f0.clone();
r_524 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_523)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_524;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_525 = __f0.clone();
t_526 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_525);
{ let __nm_s = t_526;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_527 = __f0.clone();
t_528 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_527)) };
r_530 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_528)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_529 = __f0.clone();
r_530 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_529)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_530;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_531 = __f0.clone();
t_532 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_531);
{ let __nm_s = t_532;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_533 = __f0.clone();
t_534 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_533)) };
r_536 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_534)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_535 = __f0.clone();
r_536 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_535)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_536;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_537 = __f0.clone();
v_538 = __f1.clone();
t_539 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_537);
{ let __nm_s = t_539;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_540 = __f0.clone();
t_541 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_538);
{ let __nm_s = t_541;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_542 = __f0.clone();
t_543 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_540, v_542)) };
r_545 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_543)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_544 = __f0.clone();
r_545 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_544)) };
}
_ => {
__nm_trap();
}
}
}
r_547 = r_545;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_546 = __f0.clone();
r_547 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_546)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_547;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_548 = __f0.clone();
v_549 = __f1.clone();
t_550 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_548);
{ let __nm_s = t_550;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_551 = __f0.clone();
t_552 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_549);
{ let __nm_s = t_552;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_553 = __f0.clone();
t_554 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_551, v_553)) };
r_556 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_554)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_555 = __f0.clone();
r_556 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_555)) };
}
_ => {
__nm_trap();
}
}
}
r_558 = r_556;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_557 = __f0.clone();
r_558 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_557)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_558;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_559 = __f0.clone();
t_560 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_559);
{ let __nm_s = t_560;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_561 = __f0.clone();
t_562 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_561)) };
r_564 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_562)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_563 = __f0.clone();
r_564 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_563)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_564;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_565 = __f0.clone();
t_566 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_565);
{ let __nm_s = t_566;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_567 = __f0.clone();
t_568 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_567)) };
r_570 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_568)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_569 = __f0.clone();
r_570 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_569)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_570;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_571 = __f0.clone();
t_572 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_571);
{ let __nm_s = t_572;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_573 = __f0.clone();
t_574 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_573)) };
r_576 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_574)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_575 = __f0.clone();
r_576 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_575)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_576;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_577 = __f0.clone();
v_578 = __f1.clone();
v_579 = __f2.clone();
v_580 = __f3.clone();
t_581 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_577);
{ let __nm_s = t_581;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_582 = __f0.clone();
t_583 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_578);
{ let __nm_s = t_583;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_584 = __f0.clone();
t_585 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_579);
{ let __nm_s = t_585;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_586 = __f0.clone();
t_587 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_580);
{ let __nm_s = t_587;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_588 = __f0.clone();
t_589 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_582, v_584, v_586, v_588)) };
r_591 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_589)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_590 = __f0.clone();
r_591 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_590)) };
}
_ => {
__nm_trap();
}
}
}
r_593 = r_591;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_592 = __f0.clone();
r_593 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_592)) };
}
_ => {
__nm_trap();
}
}
}
r_595 = r_593;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_594 = __f0.clone();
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
v_596 = __f0.clone();
r_597 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_596)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_597;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_598 = __f0.clone();
v_599 = __f1.clone();
v_600 = __f2.clone();
t_601 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_598);
{ let __nm_s = t_601;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_602 = __f0.clone();
t_603 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_599);
{ let __nm_s = t_603;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_604 = __f0.clone();
t_605 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_600);
{ let __nm_s = t_605;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_606 = __f0.clone();
t_607 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_602, v_604, v_606)) };
r_609 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_607)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_608 = __f0.clone();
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
v_610 = __f0.clone();
r_611 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_610)) };
}
_ => {
__nm_trap();
}
}
}
r_613 = r_611;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_612 = __f0.clone();
r_613 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_612)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_613;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_614 = __f0.clone();
v_615 = __f1.clone();
v_616 = __f2.clone();
t_617 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_615);
{ let __nm_s = t_617;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_618 = __f0.clone();
t_619 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_616);
{ let __nm_s = t_619;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_620 = __f0.clone();
t_621 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_614, v_618, v_620)) };
r_623 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_621)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_622 = __f0.clone();
r_623 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_622)) };
}
_ => {
__nm_trap();
}
}
}
r_625 = r_623;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_624 = __f0.clone();
r_625 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_624)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_625;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_626 = __f0.clone();
v_627 = __f1.clone();
t_628 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_626);
{ let __nm_s = t_628;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_629 = __f0.clone();
t_630 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_627);
{ let __nm_s = t_630;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_631 = __f0.clone();
t_632 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_629, v_631)) };
r_634 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_632)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_633 = __f0.clone();
r_634 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_633)) };
}
_ => {
__nm_trap();
}
}
}
r_636 = r_634;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_635 = __f0.clone();
r_636 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_635)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_636;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_637 = __f0.clone();
v_638 = __f1.clone();
t_639 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_638);
{ let __nm_s = t_639;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_640 = __f0.clone();
t_641 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_637, v_640)) };
r_643 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_641)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_642 = __f0.clone();
r_643 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_642)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_643;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_644 = __f0.clone();
v_645 = __f1.clone();
t_646 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_644);
{ let __nm_s = t_646;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_647 = __f0.clone();
t_648 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_645);
{ let __nm_s = t_648;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_649 = __f0.clone();
t_650 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_647, v_649)) };
r_652 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_650)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_651 = __f0.clone();
r_652 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_651)) };
}
_ => {
__nm_trap();
}
}
}
r_654 = r_652;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_653 = __f0.clone();
r_654 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_653)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_654;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_655 = __f0.clone();
t_656 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_655);
{ let __nm_s = t_656;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_657 = __f0.clone();
t_658 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_657)) };
r_660 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_658)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_659 = __f0.clone();
r_660 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_659)) };
}
_ => {
__nm_trap();
}
}
}
r_661 = r_660;
}
_ => {
__nm_trap();
}
}
}
return r_661;
}

pub fn k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Result_0cdf51ad {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut t_2: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_0)) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a2.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.rewrite.Sub.exprs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a2[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), t_3);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_9 = __f0.clone();
t_10 = { let mut __t = v_7; let __v = v_9; __nm_push("strata.kernel.rewrite.Sub.exprs", &mut __t, __v); __t };
r_12 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_10)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_11 = __f0.clone();
r_12 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_13 = __f0.clone();
r_14 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_rewrite_Sub_keys_e509b134_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_e247e6e2, mut a3: Tstd_Map_43abfc77) -> Tstrata_types_Result_335fe3b6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_2: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut t_3: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut t_4: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
t_0 = k_std_map_entries_72a575c4(a3);
t_1 = k_std_map_empty_d25071cb();
t_2 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rewrite.Sub.keys");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_4.f_0.clone();
t_10 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_11 = __f0.clone();
t_12 = t_4.f_1.clone();
t_13 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a2.clone(), t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = k_std_map_insert_51512a07_u(t_15, v_8, v_11, v_14);
r_18 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_16)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_17 = __f0.clone();
r_18 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_18;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_19 = __f0.clone();
r_20 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_19)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_21 = __f0.clone();
r_22 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_22;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_rewrite_Sub_name_5656b156_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstrata_types_Result_fda84735 {
let mut t_0: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: u8 = 0u8;
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut v_61: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut v_68: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut v_76: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut v_104: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut v_118: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut v_125: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut v_146: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut v_153: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut v_160: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut v_167: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut v_174: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_175: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_183: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut v_190: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut v_197: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut v_204: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut v_211: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut v_218: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut v_225: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut v_232: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut v_239: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut v_246: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_247: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut v_261: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_262: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut v_269: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut v_284: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut v_291: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_292: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut v_299: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut v_306: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_307: u8 = 0u8;
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut v_314: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut t_320: Arc<str> = Arc::<str>::from("");
let mut v_321: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut v_328: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Arc<str> = Arc::<str>::from("");
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut v_335: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut v_342: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut v_349: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Arc<str> = Arc::<str>::from("");
let mut t_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Arc<str> = Arc::<str>::from("");
let mut v_356: Arc<str> = Arc::<str>::from("");
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut v_363: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut v_370: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Arc<str> = Arc::<str>::from("");
let mut t_373: Arc<str> = Arc::<str>::from("");
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_378: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_379: Arc<str> = Arc::<str>::from("");
let mut t_380: Arc<str> = Arc::<str>::from("");
let mut t_381: Arc<str> = Arc::<str>::from("");
let mut t_382: Arc<str> = Arc::<str>::from("");
let mut t_383: Arc<str> = Arc::<str>::from("");
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut v_385: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_386: Arc<str> = Arc::<str>::from("");
let mut t_387: Arc<str> = Arc::<str>::from("");
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut t_391: Arc<str> = Arc::<str>::from("");
let mut v_392: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Arc<str> = Arc::<str>::from("");
let mut t_395: Arc<str> = Arc::<str>::from("");
let mut t_396: Arc<str> = Arc::<str>::from("");
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut v_399: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_400: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_401: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_402: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_403: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_404: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_405: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut v_412: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_413: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_414: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_415: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_416: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_417: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Arc<str> = Arc::<str>::from("");
let mut t_423: Arc<str> = Arc::<str>::from("");
let mut v_424: Arc<str> = Arc::<str>::from("");
let mut v_425: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Arc<str> = Arc::<str>::from("");
let mut t_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Arc<str> = Arc::<str>::from("");
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut v_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut v_439: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Arc<str> = Arc::<str>::from("");
let mut t_443: Arc<str> = Arc::<str>::from("");
let mut t_444: Arc<str> = Arc::<str>::from("");
let mut t_445: Arc<str> = Arc::<str>::from("");
let mut v_446: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_447: Arc<str> = Arc::<str>::from("");
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut t_452: Arc<str> = Arc::<str>::from("");
let mut v_453: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_454: Arc<str> = Arc::<str>::from("");
let mut t_455: Arc<str> = Arc::<str>::from("");
let mut t_456: Arc<str> = Arc::<str>::from("");
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Arc<str> = Arc::<str>::from("");
let mut v_460: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_461: Arc<str> = Arc::<str>::from("");
let mut t_462: Arc<str> = Arc::<str>::from("");
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut r_467: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut r_468: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
t_1 = t_0.f_0.clone();
t_2 = k_strata_types_ObjectTypeId_eq_ee014195_u(a1.clone(), t_1);
t_3 = ((t_2) ^ (1u8));
t_4 = t_0.f_1.clone();
t_5 = k_strata_types_FieldId_eq_929a38f5_u(a2.clone(), t_4);
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_3) | (t_6));
if (t_7) != 0 {
r_468 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(a2)) };
} else {
t_8 = a0.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = a1.f_0.clone();
t_12 = a2.f_0.clone();
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_14 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_13));
t_15 = __nm_cat(&*(t_11), &*(t_14));
t_16 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_15));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_16)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = a1.f_0.clone();
t_20 = a2.f_0.clone();
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_22 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_21));
t_23 = __nm_cat(&*(t_19), &*(t_22));
t_24 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_23));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
v_28 = __f3.clone();
v_29 = __f4.clone();
v_30 = __f5.clone();
t_31 = a1.f_0.clone();
t_32 = a2.f_0.clone();
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_34 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_33));
t_35 = __nm_cat(&*(t_31), &*(t_34));
t_36 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_35));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
t_39 = a1.f_0.clone();
t_40 = a2.f_0.clone();
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_42 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_41));
t_43 = __nm_cat(&*(t_39), &*(t_42));
t_44 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_43));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = a1.f_0.clone();
t_48 = a2.f_0.clone();
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_50 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_49));
t_51 = __nm_cat(&*(t_47), &*(t_50));
t_52 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_51));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_52)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
t_55 = a1.f_0.clone();
t_56 = a2.f_0.clone();
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_58 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_57));
t_59 = __nm_cat(&*(t_55), &*(t_58));
t_60 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_59));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_60)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_61 = __f0.clone();
t_62 = a1.f_0.clone();
t_63 = a2.f_0.clone();
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_65 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_64));
t_66 = __nm_cat(&*(t_62), &*(t_65));
t_67 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_66));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_67)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = a1.f_0.clone();
t_71 = a2.f_0.clone();
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_73 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_72));
t_74 = __nm_cat(&*(t_70), &*(t_73));
t_75 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_74));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_75)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_76 = __f0.clone();
t_77 = a1.f_0.clone();
t_78 = a2.f_0.clone();
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_80 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_79));
t_81 = __nm_cat(&*(t_77), &*(t_80));
t_82 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_81));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_82)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_83 = __f0.clone();
t_84 = a1.f_0.clone();
t_85 = a2.f_0.clone();
t_86 = __nm_cat(&*(t_85), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_87 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_86));
t_88 = __nm_cat(&*(t_84), &*(t_87));
t_89 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_88));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_89)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_90 = __f0.clone();
t_91 = a1.f_0.clone();
t_92 = a2.f_0.clone();
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_94 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_93));
t_95 = __nm_cat(&*(t_91), &*(t_94));
t_96 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_95));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_96)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_97 = __f0.clone();
t_98 = a1.f_0.clone();
t_99 = a2.f_0.clone();
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_101 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_100));
t_102 = __nm_cat(&*(t_98), &*(t_101));
t_103 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_102));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_103)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_104 = __f0.clone();
t_105 = a1.f_0.clone();
t_106 = a2.f_0.clone();
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_108 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_107));
t_109 = __nm_cat(&*(t_105), &*(t_108));
t_110 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_109));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_110)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_111 = __f0.clone();
t_112 = a1.f_0.clone();
t_113 = a2.f_0.clone();
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_115 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_114));
t_116 = __nm_cat(&*(t_112), &*(t_115));
t_117 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_116));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_117)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_118 = __f0.clone();
t_119 = a1.f_0.clone();
t_120 = a2.f_0.clone();
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_122 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_121));
t_123 = __nm_cat(&*(t_119), &*(t_122));
t_124 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_123));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_124)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_125 = __f0.clone();
t_126 = a1.f_0.clone();
t_127 = a2.f_0.clone();
t_128 = __nm_cat(&*(t_127), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_129 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_128));
t_130 = __nm_cat(&*(t_126), &*(t_129));
t_131 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_130));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_131)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_132 = __f0.clone();
t_133 = a1.f_0.clone();
t_134 = a2.f_0.clone();
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_136 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_135));
t_137 = __nm_cat(&*(t_133), &*(t_136));
t_138 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_137));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_138)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_139 = __f0.clone();
t_140 = a1.f_0.clone();
t_141 = a2.f_0.clone();
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_143 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_142));
t_144 = __nm_cat(&*(t_140), &*(t_143));
t_145 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_144));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_145)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_146 = __f0.clone();
t_147 = a1.f_0.clone();
t_148 = a2.f_0.clone();
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_150 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_149));
t_151 = __nm_cat(&*(t_147), &*(t_150));
t_152 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_151));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_152)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_153 = __f0.clone();
t_154 = a1.f_0.clone();
t_155 = a2.f_0.clone();
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_157 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_156));
t_158 = __nm_cat(&*(t_154), &*(t_157));
t_159 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_158));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_159)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_160 = __f0.clone();
t_161 = a1.f_0.clone();
t_162 = a2.f_0.clone();
t_163 = __nm_cat(&*(t_162), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_164 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_163));
t_165 = __nm_cat(&*(t_161), &*(t_164));
t_166 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_165));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_166)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_167 = __f0.clone();
t_168 = a1.f_0.clone();
t_169 = a2.f_0.clone();
t_170 = __nm_cat(&*(t_169), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_171 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_170));
t_172 = __nm_cat(&*(t_168), &*(t_171));
t_173 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_172));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_173)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
t_176 = a1.f_0.clone();
t_177 = a2.f_0.clone();
t_178 = __nm_cat(&*(t_177), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_179 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_178));
t_180 = __nm_cat(&*(t_176), &*(t_179));
t_181 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_180));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_181)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
t_184 = a1.f_0.clone();
t_185 = a2.f_0.clone();
t_186 = __nm_cat(&*(t_185), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_187 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_186));
t_188 = __nm_cat(&*(t_184), &*(t_187));
t_189 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_188));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_189)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_190 = __f0.clone();
t_191 = a1.f_0.clone();
t_192 = a2.f_0.clone();
t_193 = __nm_cat(&*(t_192), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_194 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_193));
t_195 = __nm_cat(&*(t_191), &*(t_194));
t_196 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_195));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_196)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_197 = __f0.clone();
t_198 = a1.f_0.clone();
t_199 = a2.f_0.clone();
t_200 = __nm_cat(&*(t_199), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_201 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_200));
t_202 = __nm_cat(&*(t_198), &*(t_201));
t_203 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_202));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_203)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_204 = __f0.clone();
t_205 = a1.f_0.clone();
t_206 = a2.f_0.clone();
t_207 = __nm_cat(&*(t_206), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_208 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_207));
t_209 = __nm_cat(&*(t_205), &*(t_208));
t_210 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_209));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_210)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_211 = __f0.clone();
t_212 = a1.f_0.clone();
t_213 = a2.f_0.clone();
t_214 = __nm_cat(&*(t_213), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_215 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_214));
t_216 = __nm_cat(&*(t_212), &*(t_215));
t_217 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_216));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_217)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_218 = __f0.clone();
t_219 = a1.f_0.clone();
t_220 = a2.f_0.clone();
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_222 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_221));
t_223 = __nm_cat(&*(t_219), &*(t_222));
t_224 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_223));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_224)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_225 = __f0.clone();
t_226 = a1.f_0.clone();
t_227 = a2.f_0.clone();
t_228 = __nm_cat(&*(t_227), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_229 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_228));
t_230 = __nm_cat(&*(t_226), &*(t_229));
t_231 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_230));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_231)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_232 = __f0.clone();
t_233 = a1.f_0.clone();
t_234 = a2.f_0.clone();
t_235 = __nm_cat(&*(t_234), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_236 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_235));
t_237 = __nm_cat(&*(t_233), &*(t_236));
t_238 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_237));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_238)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_239 = __f0.clone();
t_240 = a1.f_0.clone();
t_241 = a2.f_0.clone();
t_242 = __nm_cat(&*(t_241), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_243 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_242));
t_244 = __nm_cat(&*(t_240), &*(t_243));
t_245 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_244));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_245)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
t_248 = a1.f_0.clone();
t_249 = a2.f_0.clone();
t_250 = __nm_cat(&*(t_249), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_251 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_250));
t_252 = __nm_cat(&*(t_248), &*(t_251));
t_253 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_252));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_253)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_254 = __f0.clone();
t_255 = a1.f_0.clone();
t_256 = a2.f_0.clone();
t_257 = __nm_cat(&*(t_256), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_258 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_257));
t_259 = __nm_cat(&*(t_255), &*(t_258));
t_260 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_259));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_260)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
t_263 = a1.f_0.clone();
t_264 = a2.f_0.clone();
t_265 = __nm_cat(&*(t_264), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_266 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_265));
t_267 = __nm_cat(&*(t_263), &*(t_266));
t_268 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_267));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_268)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_269 = __f0.clone();
t_270 = a1.f_0.clone();
t_271 = a2.f_0.clone();
t_272 = __nm_cat(&*(t_271), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_273 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_272));
t_274 = __nm_cat(&*(t_270), &*(t_273));
t_275 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_274));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_275)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_276 = __f0.clone();
v_277 = __f1.clone();
t_278 = a1.f_0.clone();
t_279 = a2.f_0.clone();
t_280 = __nm_cat(&*(t_279), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_281 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_280));
t_282 = __nm_cat(&*(t_278), &*(t_281));
t_283 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_282));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_283)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_284 = __f0.clone();
t_285 = a1.f_0.clone();
t_286 = a2.f_0.clone();
t_287 = __nm_cat(&*(t_286), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_288 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_287));
t_289 = __nm_cat(&*(t_285), &*(t_288));
t_290 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_289));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_290)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_291 = __f0.clone();
v_292 = __f1.clone();
t_293 = a1.f_0.clone();
t_294 = a2.f_0.clone();
t_295 = __nm_cat(&*(t_294), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_296 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_295));
t_297 = __nm_cat(&*(t_293), &*(t_296));
t_298 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_297));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_298)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_299 = __f0.clone();
t_300 = a1.f_0.clone();
t_301 = a2.f_0.clone();
t_302 = __nm_cat(&*(t_301), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_303 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_302));
t_304 = __nm_cat(&*(t_300), &*(t_303));
t_305 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_304));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_305)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_306 = __f0.clone();
v_307 = __f1.clone();
t_308 = a1.f_0.clone();
t_309 = a2.f_0.clone();
t_310 = __nm_cat(&*(t_309), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_311 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_310));
t_312 = __nm_cat(&*(t_308), &*(t_311));
t_313 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_312));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_313)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_314 = __f0.clone();
t_315 = a1.f_0.clone();
t_316 = a2.f_0.clone();
t_317 = __nm_cat(&*(t_316), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_318 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_317));
t_319 = __nm_cat(&*(t_315), &*(t_318));
t_320 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_319));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_320)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_321 = __f0.clone();
t_322 = a1.f_0.clone();
t_323 = a2.f_0.clone();
t_324 = __nm_cat(&*(t_323), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_325 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_324));
t_326 = __nm_cat(&*(t_322), &*(t_325));
t_327 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_326));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_327)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_328 = __f0.clone();
t_329 = a1.f_0.clone();
t_330 = a2.f_0.clone();
t_331 = __nm_cat(&*(t_330), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_332 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_331));
t_333 = __nm_cat(&*(t_329), &*(t_332));
t_334 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_333));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_334)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_335 = __f0.clone();
t_336 = a1.f_0.clone();
t_337 = a2.f_0.clone();
t_338 = __nm_cat(&*(t_337), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_339 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_338));
t_340 = __nm_cat(&*(t_336), &*(t_339));
t_341 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_340));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_341)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_342 = __f0.clone();
t_343 = a1.f_0.clone();
t_344 = a2.f_0.clone();
t_345 = __nm_cat(&*(t_344), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_346 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_345));
t_347 = __nm_cat(&*(t_343), &*(t_346));
t_348 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_347));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_348)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_349 = __f0.clone();
t_350 = a1.f_0.clone();
t_351 = a2.f_0.clone();
t_352 = __nm_cat(&*(t_351), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_353 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_352));
t_354 = __nm_cat(&*(t_350), &*(t_353));
t_355 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_354));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_355)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_356 = __f0.clone();
t_357 = a1.f_0.clone();
t_358 = a2.f_0.clone();
t_359 = __nm_cat(&*(t_358), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_360 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_359));
t_361 = __nm_cat(&*(t_357), &*(t_360));
t_362 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_361));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_362)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_363 = __f0.clone();
t_364 = a1.f_0.clone();
t_365 = a2.f_0.clone();
t_366 = __nm_cat(&*(t_365), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_367 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_366));
t_368 = __nm_cat(&*(t_364), &*(t_367));
t_369 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_368));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_369)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_370 = __f0.clone();
t_371 = a1.f_0.clone();
t_372 = a2.f_0.clone();
t_373 = __nm_cat(&*(t_372), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_374 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_373));
t_375 = __nm_cat(&*(t_371), &*(t_374));
t_376 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_375));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_376)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_377 = __f0.clone();
v_378 = __f1.clone();
t_379 = a1.f_0.clone();
t_380 = a2.f_0.clone();
t_381 = __nm_cat(&*(t_380), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_382 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_381));
t_383 = __nm_cat(&*(t_379), &*(t_382));
t_384 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_383));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_384)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_385 = __f0.clone();
t_386 = a1.f_0.clone();
t_387 = a2.f_0.clone();
t_388 = __nm_cat(&*(t_387), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_389 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_388));
t_390 = __nm_cat(&*(t_386), &*(t_389));
t_391 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_390));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_391)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_392 = __f0.clone();
t_393 = a1.f_0.clone();
t_394 = a2.f_0.clone();
t_395 = __nm_cat(&*(t_394), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_396 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_395));
t_397 = __nm_cat(&*(t_393), &*(t_396));
t_398 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_397));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_398)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_399 = __f0.clone();
v_400 = __f1.clone();
v_401 = __f2.clone();
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(v_401)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_402 = __f0.clone();
v_403 = __f1.clone();
v_404 = __f2.clone();
v_405 = __f3.clone();
t_406 = a1.f_0.clone();
t_407 = a2.f_0.clone();
t_408 = __nm_cat(&*(t_407), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_409 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_408));
t_410 = __nm_cat(&*(t_406), &*(t_409));
t_411 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_410));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_411)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_412 = __f0.clone();
v_413 = __f1.clone();
v_414 = __f2.clone();
v_415 = __f3.clone();
v_416 = __f4.clone();
v_417 = __f5.clone();
t_418 = a1.f_0.clone();
t_419 = a2.f_0.clone();
t_420 = __nm_cat(&*(t_419), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_421 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_420));
t_422 = __nm_cat(&*(t_418), &*(t_421));
t_423 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_422));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_423)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_424 = __f0.clone();
v_425 = __f1.clone();
t_426 = a1.f_0.clone();
t_427 = a2.f_0.clone();
t_428 = __nm_cat(&*(t_427), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_429 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_428));
t_430 = __nm_cat(&*(t_426), &*(t_429));
t_431 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_430));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_431)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_432 = __f0.clone();
t_433 = a1.f_0.clone();
t_434 = a2.f_0.clone();
t_435 = __nm_cat(&*(t_434), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_436 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_435));
t_437 = __nm_cat(&*(t_433), &*(t_436));
t_438 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_437));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_438)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_439 = __f0.clone();
t_440 = a1.f_0.clone();
t_441 = a2.f_0.clone();
t_442 = __nm_cat(&*(t_441), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_443 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_442));
t_444 = __nm_cat(&*(t_440), &*(t_443));
t_445 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_444));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_445)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_446 = __f0.clone();
t_447 = a1.f_0.clone();
t_448 = a2.f_0.clone();
t_449 = __nm_cat(&*(t_448), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_450 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_449));
t_451 = __nm_cat(&*(t_447), &*(t_450));
t_452 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_451));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_452)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_453 = __f0.clone();
t_454 = a1.f_0.clone();
t_455 = a2.f_0.clone();
t_456 = __nm_cat(&*(t_455), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_457 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_456));
t_458 = __nm_cat(&*(t_454), &*(t_457));
t_459 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_458));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_459)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_460 = __f0.clone();
t_461 = a1.f_0.clone();
t_462 = a2.f_0.clone();
t_463 = __nm_cat(&*(t_462), &*(Arc::<str>::from(" as a field of its own record, which it is no longer after the move")));
t_464 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_463));
t_465 = __nm_cat(&*(t_461), &*(t_464));
t_466 = __nm_cat(&*(Arc::<str>::from("reads ")), &*(t_465));
r_467 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_466)) };
}
_ => {
__nm_trap();
}
}
}
r_468 = r_467;
}
return r_468;
}

pub fn k_strata_kernel_rewrite_Sub_names_354c63c7_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<Vec<Tstrata_types_FieldId>>) -> Tstrata_types_Result_45087c4d {
let mut t_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut t_2: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_1 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_0)) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a2.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.rewrite.Sub.names");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a2[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_3);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_9 = __f0.clone();
t_10 = { let mut __t = v_7; let __v = v_9; __nm_push("strata.kernel.rewrite.Sub.names", &mut __t, __v); __t };
r_12 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_10)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_11 = __f0.clone();
r_12 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_13 = __f0.clone();
r_14 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Tstd_Option_28e54c83) -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut r_7: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
r_7 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_3 = __f0.clone();
t_4 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_3)) };
r_6 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_4)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_5 = __f0.clone();
r_6 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(v_5)) };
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
return r_7;
}

pub fn k_strata_kernel_rewrite_Sub_text_a353f413_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<str>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
t_0 = Tstrata_types_FieldId { f_0: a2 };
t_1 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0, a1, t_0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_3)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_rewrite_Sub_var_2c295283_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_Scope, mut a2: Arc<str>) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: u8 = 0u8;
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_62: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_76: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: u8 = 0u8;
let mut t_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_117: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_136: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_138: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_139: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_142: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_146: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_152: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_159: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_160: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_161: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_164: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_165: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_166: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_167: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_3)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_6)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
v_11 = __f4.clone();
v_12 = __f5.clone();
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_13)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_16)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_19)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
t_22 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_22)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0.clone();
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
t_27 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_27)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_28 = __f0.clone();
t_29 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_29)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_31)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_33)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_34 = __f0.clone();
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_35)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_37)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_38 = __f0.clone();
t_39 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_39)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_40 = __f0.clone();
t_41 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_41)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_42 = __f0.clone();
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_43)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_45)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_46 = __f0.clone();
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_47)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_48 = __f0.clone();
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_49)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_51)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_52 = __f0.clone();
t_53 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_53)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_54 = __f0.clone();
t_55 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_55)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_58)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
t_61 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_61)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_62 = __f0.clone();
t_63 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_63)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_64 = __f0.clone();
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_65)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_66 = __f0.clone();
t_67 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_67)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_68 = __f0.clone();
t_69 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_69)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_70 = __f0.clone();
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_71)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_72 = __f0.clone();
t_73 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_73)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_74 = __f0.clone();
t_75 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_75)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_76 = __f0.clone();
t_77 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_77)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
t_80 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_80)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_81 = __f0.clone();
t_82 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_82)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
t_85 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_85)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_86 = __f0.clone();
t_87 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_87)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
t_90 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_90)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_91 = __f0.clone();
t_92 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_92)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
t_95 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_95)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_96 = __f0.clone();
t_97 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_97)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
t_100 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_100)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_101 = __f0.clone();
t_102 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_102)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_103 = __f0.clone();
t_104 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_104)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_105 = __f0.clone();
t_106 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_106)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_107 = __f0.clone();
t_108 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_108)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_109 = __f0.clone();
t_110 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_110)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_111 = __f0.clone();
t_112 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_112)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_113 = __f0.clone();
t_114 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_114)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_115 = __f0.clone();
t_116 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_116)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_117 = __f0.clone();
t_118 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_118)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
t_121 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_121)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_122 = __f0.clone();
t_123 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_123)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_124 = __f0.clone();
t_125 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_125)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
v_128 = __f2.clone();
t_129 = v_128.f_0.clone();
t_130 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, t_129)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_130)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
v_133 = __f2.clone();
v_134 = __f3.clone();
t_135 = a0.f_0.clone();
t_136 = a0.f_1.clone();
t_137 = Tstrata_types_FieldId { f_0: a2.clone() };
t_138 = k_strata_kernel_rewrite_cell_sub_d8b381f3_u(t_135, t_136, v_131, t_137);
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstrata_kernel_rewrite_Read::C0(__f0) => {
v_139 = __f0.clone();
t_140 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_146 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_140)) };
}
__nm_Tstrata_kernel_rewrite_Read::C1(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = v_133.f_0.clone();
t_144 = v_134.f_0.clone();
t_145 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(a1, t_143, t_144)) };
r_146 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_145)) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_146;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
v_149 = __f2.clone();
v_150 = __f3.clone();
v_151 = __f4.clone();
v_152 = __f5.clone();
t_153 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_153)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
t_156 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_156)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_157 = __f0.clone();
t_158 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_158)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_159 = __f0.clone();
t_160 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_160)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_161 = __f0.clone();
t_162 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_162)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_163 = __f0.clone();
t_164 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_164)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_165 = __f0.clone();
t_166 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_167 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_166)) };
}
_ => {
__nm_trap();
}
}
}
return r_167;
}

pub fn k_strata_kernel_rewrite_automation_base_1bd62740_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_WorkflowId) -> Tstd_Option_e247e6e2 {
let mut t_0: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_1: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_10: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_18: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_24: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut r_28: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_36: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_41: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
t_0 = a0.f_10.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_28 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_std_map_entries_df1ad85a(v_1);
t_3 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.rewrite.automation_base");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = t_5.f_1.clone();
t_10 = t_9.f_3.clone();
t_11 = k_strata_types_WorkflowId_eq_48098d37_u(t_10, a1.clone());
if (t_11) != 0 {
t_12 = t_9.f_1.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_13 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_13)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_14)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_16 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_16)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_17 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_18 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_19 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_20 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_21 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_22 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_23 = __f0.clone();
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_24;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_26 = t_4;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_25 = __f0.clone();
r_26 = { let mut __t = t_4; let __v = v_25; __nm_push("strata.kernel.rewrite.automation_base", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
} else {
r_27 = t_4;
}
t_4 = r_27;
t_6 = (t_6).wrapping_add(1u64);
}
r_28 = t_4;
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
t_30 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_31 = k_std_set_of_array_d9fc5f50_u(t_30, x_29.clone());
t_32 = k_std_set_size_6b6855a1(t_31);
t_33 = Big::S(1i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_36 = k_std_set_of_array_d9fc5f50_u(t_35, x_29);
t_37 = k_std_set_elements_f0e6db89(t_36);
t_38 = Big::S(0i64);
t_39 = __nm_bofu((((t_37.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.rewrite.automation_base", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_40 = t_37[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_40)) };
} else {
r_41 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
return r_41;
}

pub fn k_strata_kernel_rewrite_cell_sub_d8b381f3_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId) -> Tstrata_kernel_rewrite_Read {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: u8 = 0u8;
let mut t_129: u8 = 0u8;
let mut t_130: u8 = 0u8;
let mut t_131: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_132: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_133: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_138: u8 = 0u8;
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_142: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_144: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_145: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_146: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut t_147: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_148: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_151: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_155: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_156: Arc<str> = Arc::<str>::from("");
let mut v_157: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_158: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_161: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_162: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_163: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_164: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_165: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_166: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_167: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_168: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_169: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_2)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_5)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
t_12 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_12)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_15)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_18)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_21)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
t_23 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_23)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_26)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0.clone();
t_28 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0.clone();
t_30 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0.clone();
t_32 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0.clone();
t_34 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_34)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0.clone();
t_36 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0.clone();
t_38 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_38)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0.clone();
t_40 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0.clone();
t_42 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0.clone();
t_44 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0.clone();
t_46 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_46)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0.clone();
t_48 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_48)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0.clone();
t_50 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_50)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0.clone();
t_52 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_52)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0.clone();
t_54 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_54)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_57)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_60)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
t_62 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_62)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0.clone();
t_64 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_64)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0.clone();
t_66 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_66)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0.clone();
t_68 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_68)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0.clone();
t_70 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_70)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0.clone();
t_72 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_72)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0.clone();
t_74 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_74)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0.clone();
t_76 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_76)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
t_79 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0.clone();
t_81 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_81)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
t_84 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_84)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0.clone();
t_86 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_86)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
t_89 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_89)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0.clone();
t_91 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_91)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
t_94 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_94)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0.clone();
t_96 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_96)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_99)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0.clone();
t_101 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_101)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0.clone();
t_103 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_103)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0.clone();
t_105 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_105)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0.clone();
t_107 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_107)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0.clone();
t_109 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_109)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0.clone();
t_111 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_111)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0.clone();
t_113 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_113)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0.clone();
t_115 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_115)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0.clone();
t_117 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_117)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
t_120 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_120)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0.clone();
t_122 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_122)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0.clone();
t_124 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_124)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
v_127 = __f2.clone();
t_128 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_125.clone(), a2.clone());
t_129 = k_strata_types_FieldId_eq_929a38f5_u(v_126, a3.clone());
t_130 = ((t_128) & (t_129));
if (t_130) != 0 {
t_131 = Tstd_Tuple2_8f02d251 { f_0: v_125, f_1: v_127 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_131)) };
} else {
t_132 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_132)) };
}
r_169 = r_133;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
v_137 = __f3.clone();
t_138 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_134.clone(), a2.clone());
t_139 = k_strata_types_FieldId_eq_929a38f5_u(v_135, a3.clone());
t_140 = ((t_138) & (t_139));
if (t_140) != 0 {
t_141 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1, v_134.clone(), v_136.clone());
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_142 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_146 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_142)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_143 = __f0.clone();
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
t_147 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_148 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_147)) };
}
r_169 = r_148;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
v_151 = __f2.clone();
v_152 = __f3.clone();
v_153 = __f4.clone();
v_154 = __f5.clone();
t_155 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_155)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
t_158 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_158)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_159 = __f0.clone();
t_160 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_160)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_161 = __f0.clone();
t_162 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_162)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_163 = __f0.clone();
t_164 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_164)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_165 = __f0.clone();
t_166 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_166)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_167 = __f0.clone();
t_168 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_168)) };
}
_ => {
__nm_trap();
}
}
}
return r_169;
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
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
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_77: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_82: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_93: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut r_102: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_103: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_104: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_110: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_111: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut v_114: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_116: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_117: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut v_123: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_124: u8 = 0u8;
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_137: u8 = 0u8;
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_147: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_148: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut v_151: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_153: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_154: u8 = 0u8;
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_162: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_163: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_164: u8 = 0u8;
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: u8 = 0u8;
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_188: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_189: u8 = 0u8;
let mut t_190: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_191: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_192: u8 = 0u8;
let mut t_193: u8 = 0u8;
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut r_201: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_202: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_203: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_204: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_205: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_206: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_207: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_208: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_209: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_210: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_212: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_213: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_214: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_215: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_216: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_217: Arc<str> = Arc::<str>::from("");
let mut v_218: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut v_220: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_221: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_222: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_223: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_224: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = a1.f_1.clone();
t_77 = k_std_map_get_72d7be2b_u(t_75, t_76, v_72.clone());
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_78 = v_72.f_0.clone();
t_79 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_78));
r_104 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_79)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_80 = __f0.clone();
t_81 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_82 = v_80.f_2.clone();
t_83 = k_std_map_has_e02d1ba1_u(t_81, t_82, v_73.clone());
t_84 = ((t_83) ^ (1u8));
if (t_84) != 0 {
t_85 = v_72.f_0.clone();
t_86 = v_73.f_0.clone();
t_87 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_86));
t_88 = __nm_cat(&*(t_85), &*(t_87));
t_89 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_88));
r_103 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_89)) };
} else {
t_90 = k_strata_types_FieldId_eq_929a38f5_u(v_73, v_74.clone());
t_91 = ((t_90) ^ (1u8));
t_92 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_93 = v_80.f_2.clone();
t_94 = k_std_map_has_e02d1ba1_u(t_92, t_93, v_74.clone());
t_95 = ((t_91) & (t_94));
if (t_95) != 0 {
t_96 = v_72.f_0.clone();
t_97 = v_74.f_0.clone();
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(" exists")));
t_99 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_98));
t_100 = __nm_cat(&*(t_96), &*(t_99));
t_101 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_100));
r_102 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_101)) };
} else {
r_102 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_103 = r_102;
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
r_224 = r_104;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
v_107 = __f2.clone();
v_108 = __f3.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_110 = a1.f_1.clone();
t_111 = k_std_map_get_72d7be2b_u(t_109, t_110, v_105.clone());
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_112 = v_105.f_0.clone();
t_113 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_112));
r_210 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_113)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_116 = v_114.f_2.clone();
t_117 = k_std_map_get_57f6cd71_u(t_115, t_116, v_106.clone());
{ let __nm_s = t_117;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_118 = v_105.f_0.clone();
t_119 = v_106.f_0.clone();
t_120 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_119));
t_121 = __nm_cat(&*(t_118), &*(t_120));
t_122 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_121));
r_209 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_122)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_123 = __f0.clone();
t_124 = k_strata_types_FieldId_eq_929a38f5_u(v_106.clone(), v_107.clone());
if (t_124) != 0 {
t_125 = v_105.f_0.clone();
t_126 = v_106.f_0.clone();
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" cannot move along itself")));
t_128 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_127));
t_129 = __nm_cat(&*(t_125), &*(t_128));
r_208 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_129)) };
} else {
t_130 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1.clone(), v_105.clone(), v_107.clone());
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_131 = v_105.f_0.clone();
t_132 = v_107.f_0.clone();
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(" is not a reference to one record of another object type")));
t_134 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_133));
t_135 = __nm_cat(&*(t_131), &*(t_134));
r_207 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_135)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_136 = __f0.clone();
t_137 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_136.clone(), v_105.clone());
if (t_137) != 0 {
t_138 = v_105.f_0.clone();
t_139 = v_107.f_0.clone();
t_140 = v_105.f_0.clone();
t_141 = __nm_cat(&*(t_140), &*(Arc::<str>::from(", the type it moves from")));
t_142 = __nm_cat(&*(Arc::<str>::from(" points at ")), &*(t_141));
t_143 = __nm_cat(&*(t_139), &*(t_142));
t_144 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_143));
t_145 = __nm_cat(&*(t_138), &*(t_144));
r_206 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_145)) };
} else {
t_146 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_147 = a1.f_1.clone();
t_148 = k_std_map_get_72d7be2b_u(t_146, t_147, v_136.clone());
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_149 = v_136.f_0.clone();
t_150 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_149));
r_205 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_150)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_151 = __f0.clone();
t_152 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_153 = v_151.f_2.clone();
t_154 = k_std_map_has_e02d1ba1_u(t_152, t_153, v_108.clone());
if (t_154) != 0 {
t_155 = v_136.f_0.clone();
t_156 = v_108.f_0.clone();
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" exists")));
t_158 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_157));
t_159 = __nm_cat(&*(t_155), &*(t_158));
t_160 = __nm_cat(&*(Arc::<str>::from("field ")), &*(t_159));
r_204 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_160)) };
} else {
t_161 = v_123.f_2.clone();
t_162 = k_strata_kernel_types_FieldType_ref_target_01044950(t_161);
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_164 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_163 = __f0.clone();
r_164 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_164) != 0 {
t_165 = v_105.f_0.clone();
t_166 = v_106.f_0.clone();
t_167 = v_136.f_0.clone();
t_168 = v_108.f_0.clone();
t_169 = __nm_cat(&*(t_168), &*(Arc::<str>::from(" in one step")));
t_170 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_169));
t_171 = __nm_cat(&*(t_167), &*(t_170));
t_172 = __nm_cat(&*(Arc::<str>::from(" is a reference; a read through it cannot be followed to ")), &*(t_171));
t_173 = __nm_cat(&*(t_166), &*(t_172));
t_174 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_173));
t_175 = __nm_cat(&*(t_165), &*(t_174));
r_203 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_175)) };
} else {
t_176 = v_123.f_4.clone();
if (t_176) != 0 {
t_177 = v_105.f_0.clone();
t_178 = v_106.f_0.clone();
t_179 = v_105.f_0.clone();
t_180 = v_136.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from(", which it is not among the records of ")), &*(t_180));
t_182 = __nm_cat(&*(t_179), &*(t_181));
t_183 = __nm_cat(&*(Arc::<str>::from(" is unique among the records of ")), &*(t_182));
t_184 = __nm_cat(&*(t_178), &*(t_183));
t_185 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_184));
t_186 = __nm_cat(&*(t_177), &*(t_185));
r_202 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_186)) };
} else {
t_187 = v_123.f_6.clone();
{ let __nm_s = t_187;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_189 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_188 = __f0.clone();
r_189 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_190 = v_123.f_7.clone();
{ let __nm_s = t_190;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_192 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_191 = __f0.clone();
r_192 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_193 = ((r_189) | (r_192));
if (t_193) != 0 {
t_194 = v_105.f_0.clone();
t_195 = v_106.f_0.clone();
t_196 = v_105.f_0.clone();
t_197 = __nm_cat(&*(Arc::<str>::from(" carries a read rule or personal data declared over ")), &*(t_196));
t_198 = __nm_cat(&*(t_195), &*(t_197));
t_199 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_198));
t_200 = __nm_cat(&*(t_194), &*(t_199));
r_201 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_200)) };
} else {
r_201 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_202 = r_201;
}
r_203 = r_202;
}
r_204 = r_203;
}
r_205 = r_204;
}
_ => {
__nm_trap();
}
}
}
r_206 = r_205;
}
r_207 = r_206;
}
_ => {
__nm_trap();
}
}
}
r_208 = r_207;
}
r_209 = r_208;
}
_ => {
__nm_trap();
}
}
}
r_210 = r_209;
}
_ => {
__nm_trap();
}
}
}
r_224 = r_210;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_211 = __f0.clone();
v_212 = __f1.clone();
v_213 = __f2.clone();
v_214 = __f3.clone();
v_215 = __f4.clone();
v_216 = __f5.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_219 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_220 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_221 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_222 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_223 = __f0.clone();
r_224 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
_ => {
__nm_trap();
}
}
}
return r_224;
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_22: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_29: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_31: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_33: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_34: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_35: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_40: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_41: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_44: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_45: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_47: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut r_48: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut tcp_a1: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.rewrite.in_dependency_order/loop0");
t_0 = a1.f_0.clone();
t_1 = k_std_set_size_103f45ab(t_0);
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_48 = a1.f_1.clone();
} else {
t_21 = { let __c0 = a0.f_0.clone(); let __c1 = a1.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_4(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_22 = a1.f_0.clone();
t_23 = k_std_set_elements_1e0e2f82(t_22);
x_24 = k_std_array_filter_c2822460_u(t_21, t_23);
t_25 = __nm_bofu((((x_24.len() as u64)) as u128));
t_26 = Big::S(0i64);
t_27 = __nm_beq(t_25, t_26);
if (t_27) != 0 {
t_28 = a1.f_0.clone();
r_29 = k_std_set_elements_1e0e2f82(t_28);
} else {
r_29 = x_24;
}
x_30 = r_29;
t_31 = a1.f_0.clone();
t_32 = a1.f_1.clone();
t_33 = Tstd_Tuple2_be592a6f { f_0: t_31, f_1: t_32 };
t_34 = t_33;
t_36 = 0u64;
t_37 = (x_30.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.rewrite.in_dependency_order/loop0");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = x_30[__nm_ix(t_36)].clone();
t_39 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_40 = t_34.f_0.clone();
t_41 = k_std_set_remove_878118dc_u(t_39, t_40, t_35.clone());
t_42 = t_34.f_1.clone();
t_43 = { let mut __t = t_42; let __v = t_35; __nm_push("strata.kernel.rewrite.in_dependency_order/loop0", &mut __t, __v); __t };
t_34 = Tstd_Tuple2_be592a6f { f_0: t_41, f_1: t_43 };
t_36 = (t_36).wrapping_add(1u64);
}
x_44 = t_34;
t_45 = x_44.f_0.clone();
t_46 = x_44.f_1.clone();
t_47 = Tstd_Tuple2_be592a6f { f_0: t_45, f_1: t_46 };
tcp_a0 = a0;
tcp_a1 = t_47;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
return r_48;
}
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_4(mut cp_6: Tstd_Map_b4bd2290, mut cp_16: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_8: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_18: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_38f59e90_u(t_5, cp_6, a0.clone());
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_20 = 1u8;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_8 = __f0.clone();
t_17 = { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_9(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_18 = v_8.f_2.clone();
t_19 = k_std_set_elements_1e0e2f82(t_18);
r_20 = k_std_array_all_30c02516_u(t_17, t_19);
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_9(mut cp_11: Tstd_Set_af8caed9, mut cp_14: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_15: u8 = 0u8;
t_10 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_12 = k_std_set_has_e18df56a_u(t_10, cp_11, a0.clone());
t_13 = ((t_12) ^ (1u8));
t_15 = k_strata_kernel_dependencies_DependentId_e_fda2d344_u(a0, cp_14);
return ((t_13) | (t_15));
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0);
t_1 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_2 = Tstd_Tuple2_be592a6f { f_0: a1, f_1: t_1 };
return k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u(x_0, t_2);
}

pub fn k_strata_kernel_rewrite_is_rewriting_185c9bca(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_92 = 0u8;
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 1u8;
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

pub fn k_strata_kernel_rewrite_reached_63eaa4d7_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstd_Option_e247e6e2 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_6: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_9: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_10: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_13: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_14: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_15: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_16: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_16 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_5 = v_3.f_2.clone();
t_6 = k_std_map_get_57f6cd71_u(t_4, t_5, a2);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_15 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_2.clone();
t_9 = k_strata_kernel_types_FieldType_ref_target_01044950(t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_14 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_2.clone();
if (t_11) != 0 {
r_13 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
} else {
t_12 = v_10.f_0.clone();
r_13 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_12)) };
}
r_14 = r_13;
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

pub fn k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut v_1: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut r_2: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut x_3: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_9: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut x_10: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut x_15: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_16: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_17: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_18: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_19: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_20: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_21: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_22: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_23: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_24: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_25: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_26: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_27: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_28: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_29: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_30: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_31: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_32: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_33: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_34: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_35: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_36: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_37: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_38: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_39: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
t_0 = a0.f_3.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d6ed177d::C0 => {
r_2 = k_std_map_empty_91e5b045();
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_bofu((((a2.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_beq(t_4, t_5);
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_9 = k_std_map_remove_d64c36e7_u(t_7, x_3, a1);
} else {
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_9 = k_std_map_insert_3e5051a7_u(t_8, x_3, a1, a2);
}
x_10 = r_9;
t_11 = k_std_map_size_b371c417(x_10.clone());
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
r_14 = Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) };
} else {
r_14 = Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C1(x_10)) };
}
x_15 = r_14;
t_16 = a0.f_0.clone();
t_17 = a0.f_1.clone();
t_18 = a0.f_2.clone();
t_19 = a0.f_4.clone();
t_20 = a0.f_5.clone();
t_21 = a0.f_6.clone();
t_22 = a0.f_7.clone();
t_23 = a0.f_8.clone();
t_24 = a0.f_9.clone();
t_25 = a0.f_10.clone();
t_26 = a0.f_11.clone();
t_27 = a0.f_12.clone();
t_28 = a0.f_13.clone();
t_29 = a0.f_14.clone();
t_30 = a0.f_15.clone();
t_31 = a0.f_16.clone();
t_32 = a0.f_17.clone();
t_33 = a0.f_18.clone();
t_34 = a0.f_19.clone();
t_35 = a0.f_20.clone();
t_36 = a0.f_21.clone();
t_37 = a0.f_22.clone();
t_38 = a0.f_23.clone();
t_39 = a0.f_24.clone();
return Tstrata_types_TenantSchema { f_0: t_16, f_1: t_17, f_2: t_18, f_3: x_15, f_4: t_19, f_5: t_20, f_6: t_21, f_7: t_22, f_8: t_23, f_9: t_24, f_10: t_25, f_11: t_26, f_12: t_27, f_13: t_28, f_14: t_29, f_15: t_30, f_16: t_31, f_17: t_32, f_18: t_33, f_19: t_34, f_20: t_35, f_21: t_36, f_22: t_37, f_23: t_38, f_24: t_39 };
}

pub fn k_strata_kernel_search_apply_95751212_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_17: u8 = 0u8;
let mut x_18: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_24: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut x_30: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_36: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_40: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut x_41: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_47: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut x_52: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_56: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut x_57: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_62: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_67: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_72: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_76: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_77: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_81: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut x_82: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_86: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_87: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut x_92: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut x_97: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_101: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut x_102: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_107: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_111: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_112: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut x_117: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_122: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut x_123: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_129: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut x_134: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_139: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut x_144: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_149: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_153: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut x_154: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut x_159: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut x_164: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut x_169: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_174: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut x_175: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_180: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut x_186: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_191: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_197: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_202: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_208: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_213: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_218: u8 = 0u8;
let mut x_219: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_223: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_224: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_228: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut x_229: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_233: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut x_234: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_238: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut x_239: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_243: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut x_244: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_248: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut x_249: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_253: Arc<str> = Arc::<str>::from("");
let mut x_254: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_258: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut x_259: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_263: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut x_264: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_268: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_269: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Big = Big::default();
let mut t_272: Big = Big::default();
let mut t_273: u8 = 0u8;
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_276: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_277: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_278: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_281: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_282: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut x_283: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_284: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_285: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_286: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_289: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_290: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_291: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_292: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_293: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_294: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_295: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_296: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_297: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_298: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_299: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_300: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_301: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_302: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_303: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_304: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_305: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_306: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_307: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_308: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_309: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_310: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_311: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_312: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_313: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_314: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_315: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_316: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_319: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_320: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_323: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_324: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_327: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_328: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_331: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_332: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_333: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_334: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_335: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_336: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_337: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_338: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_339: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_340: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_341: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_342: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_345: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_346: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_347: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_348: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_349: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_350: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_351: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_352: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_353: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_354: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_355: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_356: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_357: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_358: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_359: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_360: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_361: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_362: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_363: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_364: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_365: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_366: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_367: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_368: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_369: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_370: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_371: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_372: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_373: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_378: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_379: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_380: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_381: Arc<str> = Arc::<str>::from("");
let mut t_382: Arc<str> = Arc::<str>::from("");
let mut t_383: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_384: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_385: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_386: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_388: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut t_391: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_392: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_393: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_394: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_395: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_396: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_397: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_398: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_402: Arc<str> = Arc::<str>::from("");
let mut v_403: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut x_404: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_408: Arc<str> = Arc::<str>::from("");
let mut x_409: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_413: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut x_414: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_418: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut x_419: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_423: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut x_424: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_428: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut x_429: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_433: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
x_2 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(v_0, v_1)) };
t_3 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_2);
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
x_8 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(v_6, v_7)) };
t_9 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_8);
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_11 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_10)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_11, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
v_16 = __f4.clone();
v_17 = __f5.clone();
x_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C2(v_12, v_13, v_14, v_15, v_16, v_17)) };
t_19 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_18);
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_20)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
x_24 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C3(v_22, v_23)) };
t_25 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_24);
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_27 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_26)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_27, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
x_30 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(v_28, v_29)) };
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_30);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
x_36 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C5(v_34, v_35)) };
t_37 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_36);
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_39 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_38)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_39, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_40 = __f0.clone();
x_41 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(v_40)) };
t_42 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_41);
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_43)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
x_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(v_45, v_46)) };
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_47);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_51 = __f0.clone();
x_52 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(v_51)) };
t_53 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_52);
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_55 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_54)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_55, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_56 = __f0.clone();
x_57 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C9(v_56)) };
t_58 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_57);
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_59)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_61 = __f0.clone();
x_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(v_61)) };
t_63 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_62);
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_65 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_64)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_65, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_66 = __f0.clone();
x_67 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_66)) };
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_67);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_71 = __f0.clone();
x_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(v_71)) };
t_73 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_72);
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_74)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_76 = __f0.clone();
x_77 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_76)) };
t_78 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_77);
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_80 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_79)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_80, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_81 = __f0.clone();
x_82 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C14(v_81)) };
t_83 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_82);
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_85 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_84)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_85, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_86 = __f0.clone();
x_87 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_86)) };
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_87);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_91 = __f0.clone();
x_92 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(v_91)) };
t_93 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_92);
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_95 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_94)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_95, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_96 = __f0.clone();
x_97 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C17(v_96)) };
t_98 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_97);
t_99 = __nm_cat(&*(t_98), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_101 = __f0.clone();
x_102 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(v_101)) };
t_103 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_102);
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_104)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_106 = __f0.clone();
x_107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C19(v_106)) };
t_108 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_107);
t_109 = __nm_cat(&*(t_108), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_110 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_109)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_110, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_111 = __f0.clone();
x_112 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(v_111)) };
t_113 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_112);
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_114)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_116 = __f0.clone();
x_117 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_116)) };
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_117);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
x_123 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C22(v_121, v_122)) };
t_124 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_123);
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_125)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
x_129 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C23(v_127, v_128)) };
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_129);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_133 = __f0.clone();
x_134 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(v_133)) };
t_135 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_134);
t_136 = __nm_cat(&*(t_135), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_136)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_137, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_138 = __f0.clone();
x_139 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C25(v_138)) };
t_140 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_139);
t_141 = __nm_cat(&*(t_140), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_143 = __f0.clone();
x_144 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C26(v_143)) };
t_145 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_144);
t_146 = __nm_cat(&*(t_145), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_146)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_148 = __f0.clone();
x_149 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C27(v_148)) };
t_150 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_149);
t_151 = __nm_cat(&*(t_150), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_152 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_151)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_152, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_153 = __f0.clone();
x_154 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_153)) };
t_155 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_154);
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_156)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_158 = __f0.clone();
x_159 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_158)) };
t_160 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_159);
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
x_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_163)) };
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_164);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_168 = __f0.clone();
x_169 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_168)) };
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_169);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_173 = __f0.clone();
v_174 = __f1.clone();
x_175 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C32(v_173, v_174)) };
t_176 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_175);
t_177 = __nm_cat(&*(t_176), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_177)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_179 = __f0.clone();
x_180 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C33(v_179)) };
t_181 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_180);
t_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_182)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
x_186 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C34(v_184, v_185)) };
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_186);
t_188 = __nm_cat(&*(t_187), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_188)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_190 = __f0.clone();
x_191 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C35(v_190)) };
t_192 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_191);
t_193 = __nm_cat(&*(t_192), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_194 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_193)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_194, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_195 = __f0.clone();
v_196 = __f1.clone();
x_197 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C36(v_195, v_196)) };
t_198 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_197);
t_199 = __nm_cat(&*(t_198), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_200 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_199)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_200, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_201 = __f0.clone();
x_202 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C37(v_201)) };
t_203 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_202);
t_204 = __nm_cat(&*(t_203), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_205 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_204)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_205, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
x_208 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C38(v_206, v_207)) };
t_209 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_208);
t_210 = __nm_cat(&*(t_209), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_211 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_210)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_211, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_212 = __f0.clone();
x_213 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C39(v_212)) };
t_214 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_213);
t_215 = __nm_cat(&*(t_214), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_216 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_215)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_216, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
x_219 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_217, v_218)) };
t_220 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_219);
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_221)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_223 = __f0.clone();
x_224 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_223)) };
t_225 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_224);
t_226 = __nm_cat(&*(t_225), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_227 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_226)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_227, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_228 = __f0.clone();
x_229 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_228)) };
t_230 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_229);
t_231 = __nm_cat(&*(t_230), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_233 = __f0.clone();
x_234 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_233)) };
t_235 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_234);
t_236 = __nm_cat(&*(t_235), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_237 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_236)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_237, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_238 = __f0.clone();
x_239 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_238)) };
t_240 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_239);
t_241 = __nm_cat(&*(t_240), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_242 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_241)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_242, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_243 = __f0.clone();
x_244 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_243)) };
t_245 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_244);
t_246 = __nm_cat(&*(t_245), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_246)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_247, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_248 = __f0.clone();
x_249 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_248)) };
t_250 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_249);
t_251 = __nm_cat(&*(t_250), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_252 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_251)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_252, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_253 = __f0.clone();
x_254 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_253)) };
t_255 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_254);
t_256 = __nm_cat(&*(t_255), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_256)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_258 = __f0.clone();
x_259 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_258)) };
t_260 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_259);
t_261 = __nm_cat(&*(t_260), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_262 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_261)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_262, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_263 = __f0.clone();
x_264 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_263)) };
t_265 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_264);
t_266 = __nm_cat(&*(t_265), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_267 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_266)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_267, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_268 = __f0.clone();
v_269 = __f1.clone();
x_270 = v_268.f_0.clone();
t_271 = __nm_bofu((((v_269.len() as u64)) as u128));
t_272 = Big::S(0i64);
t_273 = __nm_beq(t_271, t_272);
if (t_273) != 0 {
t_274 = __nm_cat(&*(x_270), &*(Arc::<str>::from(": a searchable declaration names a field; clear it to index none")));
t_275 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_274)) };
r_315 = Tstd_Tuple2_19b4253f { f_0: t_275, f_1: a0 };
} else {
t_276 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_277 = a0.f_1.clone();
x_278 = k_std_map_get_72d7be2b_u(t_276, t_277, v_268.clone());
{ let __nm_s = x_278;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_279 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(x_270));
t_280 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_279)) };
r_314 = Tstd_Tuple2_19b4253f { f_0: t_280, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_281 = __f0.clone();
t_282 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_269)) };
x_283 = Tstrata_types_ObjectTypeDef { f_9: t_282, ..v_281 };
t_284 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_285 = a0.f_1.clone();
x_286 = k_std_map_insert_45005843_u(t_284, t_285, v_268, x_283);
t_287 = __nm_cat(&*(Arc::<str>::from("set searchable fields of ")), &*(x_270));
t_288 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_287)) };
t_289 = a0.f_0.clone();
t_290 = a0.f_2.clone();
t_291 = a0.f_3.clone();
t_292 = a0.f_4.clone();
t_293 = a0.f_5.clone();
t_294 = a0.f_6.clone();
t_295 = a0.f_7.clone();
t_296 = a0.f_8.clone();
t_297 = a0.f_9.clone();
t_298 = a0.f_10.clone();
t_299 = a0.f_11.clone();
t_300 = a0.f_12.clone();
t_301 = a0.f_13.clone();
t_302 = a0.f_14.clone();
t_303 = a0.f_15.clone();
t_304 = a0.f_16.clone();
t_305 = a0.f_17.clone();
t_306 = a0.f_18.clone();
t_307 = a0.f_19.clone();
t_308 = a0.f_20.clone();
t_309 = a0.f_21.clone();
t_310 = a0.f_22.clone();
t_311 = a0.f_23.clone();
t_312 = a0.f_24.clone();
t_313 = Tstrata_types_TenantSchema { f_0: t_289, f_1: x_286, f_2: t_290, f_3: t_291, f_4: t_292, f_5: t_293, f_6: t_294, f_7: t_295, f_8: t_296, f_9: t_297, f_10: t_298, f_11: t_299, f_12: t_300, f_13: t_301, f_14: t_302, f_15: t_303, f_16: t_304, f_17: t_305, f_18: t_306, f_19: t_307, f_20: t_308, f_21: t_309, f_22: t_310, f_23: t_311, f_24: t_312 };
r_314 = Tstd_Tuple2_19b4253f { f_0: t_288, f_1: t_313 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
}
r_433 = r_315;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_316 = __f0.clone();
x_317 = v_316.f_0.clone();
t_318 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_319 = a0.f_1.clone();
x_320 = k_std_map_get_72d7be2b_u(t_318, t_319, v_316.clone());
{ let __nm_s = x_320;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_321 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(x_317));
t_322 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_321)) };
r_371 = Tstd_Tuple2_19b4253f { f_0: t_322, f_1: a0 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_323 = __f0.clone();
t_324 = v_323.f_9.clone();
{ let __nm_s = t_324;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
t_325 = __nm_cat(&*(x_317), &*(Arc::<str>::from(" declares no searchable fields")));
t_326 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_325)) };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_326, f_1: a0 };
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_327 = __f0.clone();
t_328 = v_323.f_0.clone();
t_329 = v_323.f_1.clone();
t_330 = v_323.f_2.clone();
t_331 = v_323.f_3.clone();
t_332 = v_323.f_4.clone();
t_333 = v_323.f_5.clone();
t_334 = v_323.f_6.clone();
t_335 = v_323.f_7.clone();
t_336 = v_323.f_8.clone();
t_337 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
t_338 = v_323.f_10.clone();
x_339 = Tstrata_types_ObjectTypeDef { f_0: t_328, f_1: t_329, f_2: t_330, f_3: t_331, f_4: t_332, f_5: t_333, f_6: t_334, f_7: t_335, f_8: t_336, f_9: t_337, f_10: t_338 };
t_340 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_341 = a0.f_1.clone();
x_342 = k_std_map_insert_45005843_u(t_340, t_341, v_316, x_339);
t_343 = __nm_cat(&*(Arc::<str>::from("clear searchable fields of ")), &*(x_317));
t_344 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_343)) };
t_345 = a0.f_0.clone();
t_346 = a0.f_2.clone();
t_347 = a0.f_3.clone();
t_348 = a0.f_4.clone();
t_349 = a0.f_5.clone();
t_350 = a0.f_6.clone();
t_351 = a0.f_7.clone();
t_352 = a0.f_8.clone();
t_353 = a0.f_9.clone();
t_354 = a0.f_10.clone();
t_355 = a0.f_11.clone();
t_356 = a0.f_12.clone();
t_357 = a0.f_13.clone();
t_358 = a0.f_14.clone();
t_359 = a0.f_15.clone();
t_360 = a0.f_16.clone();
t_361 = a0.f_17.clone();
t_362 = a0.f_18.clone();
t_363 = a0.f_19.clone();
t_364 = a0.f_20.clone();
t_365 = a0.f_21.clone();
t_366 = a0.f_22.clone();
t_367 = a0.f_23.clone();
t_368 = a0.f_24.clone();
t_369 = Tstrata_types_TenantSchema { f_0: t_345, f_1: x_342, f_2: t_346, f_3: t_347, f_4: t_348, f_5: t_349, f_6: t_350, f_7: t_351, f_8: t_352, f_9: t_353, f_10: t_354, f_11: t_355, f_12: t_356, f_13: t_357, f_14: t_358, f_15: t_359, f_16: t_360, f_17: t_361, f_18: t_362, f_19: t_363, f_20: t_364, f_21: t_365, f_22: t_366, f_23: t_367, f_24: t_368 };
r_370 = Tstd_Tuple2_19b4253f { f_0: t_344, f_1: t_369 };
}
_ => {
__nm_trap();
}
}
}
r_371 = r_370;
}
_ => {
__nm_trap();
}
}
}
r_433 = r_371;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_372 = __f0.clone();
x_373 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C52(v_372)) };
t_374 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_373);
t_375 = __nm_cat(&*(t_374), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_376 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_375)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_376, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_377 = __f0.clone();
v_378 = __f1.clone();
v_379 = __f2.clone();
x_380 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_377, v_378, v_379)) };
t_381 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_380);
t_382 = __nm_cat(&*(t_381), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_383 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_382)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_383, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_384 = __f0.clone();
v_385 = __f1.clone();
v_386 = __f2.clone();
v_387 = __f3.clone();
x_388 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_384, v_385, v_386, v_387)) };
t_389 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_388);
t_390 = __nm_cat(&*(t_389), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_390)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_391, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_392 = __f0.clone();
v_393 = __f1.clone();
v_394 = __f2.clone();
v_395 = __f3.clone();
v_396 = __f4.clone();
v_397 = __f5.clone();
x_398 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C55(v_392, v_393, v_394, v_395, v_396, v_397)) };
t_399 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_398);
t_400 = __nm_cat(&*(t_399), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_401 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_400)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_401, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_402 = __f0.clone();
v_403 = __f1.clone();
x_404 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_402, v_403)) };
t_405 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_404);
t_406 = __nm_cat(&*(t_405), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_407 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_406)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_407, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_408 = __f0.clone();
x_409 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_408)) };
t_410 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_409);
t_411 = __nm_cat(&*(t_410), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_412 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_411)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_412, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_413 = __f0.clone();
x_414 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_413)) };
t_415 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_414);
t_416 = __nm_cat(&*(t_415), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_417 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_416)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_417, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_418 = __f0.clone();
x_419 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_418)) };
t_420 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_419);
t_421 = __nm_cat(&*(t_420), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_422 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_421)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_422, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_423 = __f0.clone();
x_424 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_423)) };
t_425 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_424);
t_426 = __nm_cat(&*(t_425), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_427 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_426)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_427, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_428 = __f0.clone();
x_429 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_428)) };
t_430 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(x_429);
t_431 = __nm_cat(&*(t_430), &*(Arc::<str>::from(" is not a change of searchable fields")));
t_432 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_431)) };
r_433 = Tstd_Tuple2_19b4253f { f_0: t_432, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_433;
}

pub fn k_strata_kernel_settings_apply_define_dee309ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingDef) -> Tstd_Tuple2_9bbf397c {
let mut x_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_2: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_3: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_4: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_6: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_7: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_11: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_12: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_13: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_14: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_15: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_16: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_17: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_18: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_19: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_20: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_21: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_22: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_23: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_24: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_25: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_26: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_27: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_28: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_29: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_30: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_31: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_32: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_33: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_34: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
x_0 = a1.f_0.clone();
t_1 = a0.f_13.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = k_std_map_empty_a2c469c7();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_6 = k_std_map_insert_7019178c_u(t_5, x_4, x_0.clone(), a1);
x_7 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C1(x_6)) };
t_8 = x_0.f_0.clone();
x_9 = __nm_cat(&*(Arc::<str>::from("define setting ")), &*(t_8));
t_10 = a0.f_0.clone();
t_11 = a0.f_1.clone();
t_12 = a0.f_2.clone();
t_13 = a0.f_3.clone();
t_14 = a0.f_4.clone();
t_15 = a0.f_5.clone();
t_16 = a0.f_6.clone();
t_17 = a0.f_7.clone();
t_18 = a0.f_8.clone();
t_19 = a0.f_9.clone();
t_20 = a0.f_10.clone();
t_21 = a0.f_11.clone();
t_22 = a0.f_12.clone();
t_23 = a0.f_14.clone();
t_24 = a0.f_15.clone();
t_25 = a0.f_16.clone();
t_26 = a0.f_17.clone();
t_27 = a0.f_18.clone();
t_28 = a0.f_19.clone();
t_29 = a0.f_20.clone();
t_30 = a0.f_21.clone();
t_31 = a0.f_22.clone();
t_32 = a0.f_23.clone();
t_33 = a0.f_24.clone();
t_34 = Tstrata_types_TenantSchema { f_0: t_10, f_1: t_11, f_2: t_12, f_3: t_13, f_4: t_14, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18, f_9: t_19, f_10: t_20, f_11: t_21, f_12: t_22, f_13: x_7, f_14: t_23, f_15: t_24, f_16: t_25, f_17: t_26, f_18: t_27, f_19: t_28, f_20: t_29, f_21: t_30, f_22: t_31, f_23: t_32, f_24: t_33 };
return Tstd_Tuple2_9bbf397c { f_0: x_9, f_1: t_34 };
}

pub fn k_strata_kernel_settings_apply_remove_481ecef8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Tuple2_19b4253f {
let mut t_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut r_2: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_3: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_7: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: u8 = 0u8;
let mut r_11: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut x_12: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut x_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut x_17: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_18: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_19: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_20: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_21: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_22: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_23: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_24: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_25: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_26: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_27: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_28: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_29: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_30: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_31: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_32: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_33: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_34: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_35: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_36: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_37: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_38: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_39: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_40: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_41: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_42: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
t_0 = a0.f_13.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_2 = k_std_map_empty_a2c469c7();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_5 = k_std_map_has_cfe66c13_u(t_4, x_3.clone(), a1.clone());
t_6 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4cd6658a_u(t_6, x_3, a1.clone());
t_8 = Big::S(0i64);
t_9 = k_std_map_size_335da5fe(x_7.clone());
x_10 = __nm_blt(t_8, t_9);
if (x_10) != 0 {
r_11 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C1(x_7)) };
} else {
r_11 = Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) };
}
x_12 = r_11;
x_13 = a1.f_0.clone();
if (x_5) != 0 {
t_14 = __nm_cat(&*(Arc::<str>::from("remove setting ")), &*(x_13));
r_16 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_14)) };
} else {
t_15 = __nm_cat(&*(Arc::<str>::from("no setting ")), &*(x_13));
r_16 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_15)) };
}
x_17 = r_16;
t_18 = a0.f_0.clone();
t_19 = a0.f_1.clone();
t_20 = a0.f_2.clone();
t_21 = a0.f_3.clone();
t_22 = a0.f_4.clone();
t_23 = a0.f_5.clone();
t_24 = a0.f_6.clone();
t_25 = a0.f_7.clone();
t_26 = a0.f_8.clone();
t_27 = a0.f_9.clone();
t_28 = a0.f_10.clone();
t_29 = a0.f_11.clone();
t_30 = a0.f_12.clone();
t_31 = a0.f_14.clone();
t_32 = a0.f_15.clone();
t_33 = a0.f_16.clone();
t_34 = a0.f_17.clone();
t_35 = a0.f_18.clone();
t_36 = a0.f_19.clone();
t_37 = a0.f_20.clone();
t_38 = a0.f_21.clone();
t_39 = a0.f_22.clone();
t_40 = a0.f_23.clone();
t_41 = a0.f_24.clone();
t_42 = Tstrata_types_TenantSchema { f_0: t_18, f_1: t_19, f_2: t_20, f_3: t_21, f_4: t_22, f_5: t_23, f_6: t_24, f_7: t_25, f_8: t_26, f_9: t_27, f_10: t_28, f_11: t_29, f_12: t_30, f_13: x_12, f_14: t_31, f_15: t_32, f_16: t_33, f_17: t_34, f_18: t_35, f_19: t_36, f_20: t_37, f_21: t_38, f_22: t_39, f_23: t_40, f_24: t_41 };
return Tstd_Tuple2_19b4253f { f_0: x_17, f_1: t_42 };
}

pub fn k_strata_kernel_summary_fingerprint_b7fb0d1c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_summary_Declared) -> Arc<str> {
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_1: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_2: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_3: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_4: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_5: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_6: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_7: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u32 = 0u32;
let mut t_10: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_11: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_12: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_14: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut r_15: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut x_16: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_17: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_18: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_19: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>);
let mut t_21: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Expr| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>);
let mut t_22: Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Option_28e54c83| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_28e54c83) -> Tstrata_types_Json>);
let mut t_23: Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>);
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_25: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>| -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) -> Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>>);
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldType| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>);
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Tuple2_51a06575| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_51a06575) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstd_Tuple2_51a06575>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_51a06575>>) -> Tstrata_types_Json>);
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Arc<Vec<Tstd_Tuple2_51a06575>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple4_c8c9642c = Tstd_Tuple4_c8c9642c::__nm_zero();
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = t_1.f_0.clone();
t_3 = t_1.f_1.clone();
t_4 = t_1.f_2.clone();
t_5 = t_1.f_3.clone();
t_6 = t_1.f_4.clone();
t_7 = t_1.f_5.clone();
t_8 = t_1.f_6.clone();
t_9 = t_1.f_7.clone();
t_10 = t_1.f_8.clone();
t_11 = t_1.f_9.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_15 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) };
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_std_set_empty_1c7e9b02();
t_14 = Tstrata_types_SummaryDecl { f_0: t_13, ..v_12 };
r_15 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
x_16 = Tstrata_types_AggregateDef { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: r_15 };
t_17 = a1.f_0.clone();
t_18 = a1.f_1.clone();
x_19 = k_strata_kernel_summary_types_of_0fb3112a_u(a0, t_17, t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstrata_types_Json { k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstrata_types_Json>) };
t_21 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_22 = k_strata_kernel_json_option_267e642b(t_21);
t_23 = { (Arc::new(move |_a0: Tstrata_types_AggregateDef| -> Tstrata_types_Json { k_strata_kernel_json_types_AggregateDef_b87d28b2(_a0) }) as Arc<dyn Fn(Tstrata_types_AggregateDef) -> Tstrata_types_Json>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_25 = k_strata_kernel_json_tuple2_0a2ec1e0(t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldType| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldType_82f7fbc6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldType) -> Tstrata_types_Json>) };
t_27 = (&*(t_25))(t_26);
t_28 = k_strata_kernel_json_array_77b9ccd3(t_27);
t_29 = t_0.f_1.clone();
t_30 = t_0.f_2.clone();
t_31 = k_std_map_entries_1368d713(x_19);
t_32 = Tstd_Tuple4_c8c9642c { f_0: t_29, f_1: t_30, f_2: x_16, f_3: t_31 };
t_33 = k_strata_kernel_json_tuple4_ec23b125_u(t_20, t_22, t_23, t_28, t_32);
return k_strata_kernel_canon_canonical_json_57023ca2(t_33);
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_3: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_10: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_15: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_21: u8 = 0u8;
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut x_25: u8 = 0u8;
let mut t_26: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_27: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_28: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_31: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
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
t_8 = t_3.f_0.clone();
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(t_8)) };
x_10 = k_std_set_insert_cc1161f9_u(t_7, t_2, t_9);
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_13 = t_3.f_0.clone();
t_14 = k_std_map_get_fde456ee_u(t_11, t_12, t_13);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_24 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(a0.clone(), v_15.clone());
t_17 = t_3.f_1.clone();
t_18 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(a1.clone(), t_17);
t_19 = __nm_seq(&*(t_16), &*(t_18));
t_20 = k_strata_kernel_summary_eligibility_aee1c6dd_u(a0.clone(), v_15);
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_21 = __f0.clone();
r_23 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_22 = __f0.clone();
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_24 = ((t_19) & (r_23));
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
if (x_25) != 0 {
r_31 = x_10;
} else {
t_26 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_27 = t_3.f_1.clone();
t_28 = t_27.f_0.clone();
t_29 = t_28.f_1.clone();
t_30 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_29)) };
r_31 = k_std_set_insert_cc1161f9_u(t_26, x_10, t_30);
}
t_2 = r_31;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_templates_apply_4ca7377d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_38: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_39: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_59: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_79: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_83: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_109: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_113: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_117: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_129: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_137: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_160: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: u8 = 0u8;
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_182: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_186: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_187: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_191: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_192: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_193: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_194: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_195: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_196: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_197: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_198: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_199: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_200: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_201: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_202: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_203: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_204: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_205: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_206: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_207: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_208: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_209: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut r_210: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_211: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_212: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_213: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_214: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_215: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_216: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_217: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_218: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_219: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_220: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_221: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_222: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_223: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_224: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_225: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_226: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_227: u8 = 0u8;
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut r_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_233: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_234: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_235: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_236: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_237: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_238: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_239: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_240: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_241: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_242: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_243: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_244: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_245: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_246: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_247: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_248: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_249: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_250: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_251: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut x_252: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_253: Big = Big::default();
let mut t_254: Big = Big::default();
let mut t_255: u8 = 0u8;
let mut r_256: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut r_257: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_258: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_259: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_260: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_261: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_262: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_263: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_264: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_265: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_266: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_267: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_268: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_272: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_273: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_274: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_275: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_276: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_277: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_278: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_279: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_280: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_281: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_282: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_283: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_284: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_285: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_286: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_287: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_288: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_289: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_290: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_291: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut r_292: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_293: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_294: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_295: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_296: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_297: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_298: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_299: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_300: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_301: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_302: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_303: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_304: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_305: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_306: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_307: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_308: u8 = 0u8;
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut r_313: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_314: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_315: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_316: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_317: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_318: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_319: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_320: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_321: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_322: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_323: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_324: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_325: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_326: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_327: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_328: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_329: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_330: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_331: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_332: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_333: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut x_334: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_335: Big = Big::default();
let mut t_336: Big = Big::default();
let mut t_337: u8 = 0u8;
let mut r_338: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut r_339: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_340: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_341: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_342: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_343: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_344: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_345: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_346: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_347: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_348: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_352: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_353: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_354: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_355: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_356: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_357: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_358: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_359: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_360: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_361: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_362: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_363: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_364: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_365: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_366: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_367: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_368: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_369: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_370: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_371: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_372: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut r_373: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_376: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_377: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_378: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_379: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_380: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_381: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_382: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_383: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_384: Arc<str> = Arc::<str>::from("");
let mut t_385: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_386: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_387: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_388: u8 = 0u8;
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Arc<str> = Arc::<str>::from("");
let mut r_391: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_392: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_393: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_394: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_395: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_396: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_397: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_398: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_399: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_400: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_401: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_402: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_403: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_404: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_405: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_406: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_407: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_408: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_409: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_410: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_411: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_412: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_413: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_414: Big = Big::default();
let mut t_415: Big = Big::default();
let mut t_416: u8 = 0u8;
let mut r_417: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut r_418: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_419: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_420: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_421: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_422: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_423: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_424: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_425: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_426: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_427: Arc<str> = Arc::<str>::from("");
let mut t_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_430: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_434: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_435: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_439: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_443: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_444: Arc<str> = Arc::<str>::from("");
let mut t_445: Arc<str> = Arc::<str>::from("");
let mut t_446: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_447: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_448: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_449: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut t_452: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_453: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_454: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_455: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_456: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_460: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_461: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_462: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_463: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_464: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_465: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut t_467: Arc<str> = Arc::<str>::from("");
let mut t_468: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_469: Arc<str> = Arc::<str>::from("");
let mut v_470: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_471: Arc<str> = Arc::<str>::from("");
let mut t_472: Arc<str> = Arc::<str>::from("");
let mut t_473: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Arc<str> = Arc::<str>::from("");
let mut t_477: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_478: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_482: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_483: Arc<str> = Arc::<str>::from("");
let mut t_484: Arc<str> = Arc::<str>::from("");
let mut t_485: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_486: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_487: Arc<str> = Arc::<str>::from("");
let mut t_488: Arc<str> = Arc::<str>::from("");
let mut t_489: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_490: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_491: Arc<str> = Arc::<str>::from("");
let mut t_492: Arc<str> = Arc::<str>::from("");
let mut t_493: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_494: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_9 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_8)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_9, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
t_16 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_22)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_27)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_37 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_36)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_37, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_41)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_45)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_47 = __f0.clone();
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_53)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_58 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_57)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_58, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_61)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_65)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_67 = __f0.clone();
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_73)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_78 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_77)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_78, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_82 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_81)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_82, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_85)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_93)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_95 = __f0.clone();
t_96 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_98 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_97)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_98, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
t_101 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_102)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
t_106 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_108 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_107)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_108, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_112 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_111)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_112, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_113 = __f0.clone();
t_114 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_116 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_115)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_116, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_123)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_125 = __f0.clone();
t_126 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_127)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_129 = __f0.clone();
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_136 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_135)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_136, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_137 = __f0.clone();
t_138 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_140 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_139)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_144 = __nm_cat(&*(t_143), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_145 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_144)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_146 = __f0.clone();
t_147 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_148 = __nm_cat(&*(t_147), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_148)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_149, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
t_152 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_153 = __nm_cat(&*(t_152), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_154 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_153)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_154, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_155 = __f0.clone();
t_156 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_158 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_157)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_158, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
t_161 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_163 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_162)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_163, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_164 = __f0.clone();
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_173 = __f0.clone();
t_174 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_176 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_175)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_176, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
t_179 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_180 = __nm_cat(&*(t_179), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_181 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_180)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_181, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_182 = __f0.clone();
t_183 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_185 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_184)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_185, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_186 = __f0.clone();
t_187 = v_186.f_0.clone();
t_188 = t_187.f_0.clone();
t_189 = __nm_cat(&*(Arc::<str>::from("define mail template ")), &*(t_188));
t_190 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_189)) };
t_191 = a0.f_0.clone();
t_192 = a0.f_1.clone();
t_193 = a0.f_2.clone();
t_194 = a0.f_3.clone();
t_195 = a0.f_4.clone();
t_196 = a0.f_5.clone();
t_197 = a0.f_6.clone();
t_198 = a0.f_7.clone();
t_199 = a0.f_8.clone();
t_200 = a0.f_9.clone();
t_201 = a0.f_10.clone();
t_202 = a0.f_11.clone();
t_203 = a0.f_12.clone();
t_204 = a0.f_13.clone();
t_205 = a0.f_14.clone();
t_206 = a0.f_15.clone();
t_207 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_208 = a0.f_16.clone();
{ let __nm_s = t_208;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_210 = k_std_map_empty_35cc26e1();
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_209 = __f0.clone();
r_210 = v_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = v_186.f_0.clone();
t_212 = k_std_map_insert_bce1e17f_u(t_207, r_210, t_211, v_186);
t_213 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(t_212)) };
t_214 = a0.f_17.clone();
t_215 = a0.f_18.clone();
t_216 = a0.f_19.clone();
t_217 = a0.f_20.clone();
t_218 = a0.f_21.clone();
t_219 = a0.f_22.clone();
t_220 = a0.f_23.clone();
t_221 = a0.f_24.clone();
t_222 = Tstrata_types_TenantSchema { f_0: t_191, f_1: t_192, f_2: t_193, f_3: t_194, f_4: t_195, f_5: t_196, f_6: t_197, f_7: t_198, f_8: t_199, f_9: t_200, f_10: t_201, f_11: t_202, f_12: t_203, f_13: t_204, f_14: t_205, f_15: t_206, f_16: t_213, f_17: t_214, f_18: t_215, f_19: t_216, f_20: t_217, f_21: t_218, f_22: t_219, f_23: t_220, f_24: t_221 };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_190, f_1: t_222 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_223 = __f0.clone();
t_224 = a0.f_16.clone();
{ let __nm_s = t_224;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_227 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_225 = __f0.clone();
t_226 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_227 = k_std_map_has_5bd37e71_u(t_226, v_225, v_223.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_227) != 0 {
t_228 = v_223.f_0.clone();
t_229 = __nm_cat(&*(Arc::<str>::from("remove mail template ")), &*(t_228));
r_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_229)) };
} else {
t_230 = v_223.f_0.clone();
t_231 = __nm_cat(&*(Arc::<str>::from("no mail template ")), &*(t_230));
r_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
}
t_233 = a0.f_0.clone();
t_234 = a0.f_1.clone();
t_235 = a0.f_2.clone();
t_236 = a0.f_3.clone();
t_237 = a0.f_4.clone();
t_238 = a0.f_5.clone();
t_239 = a0.f_6.clone();
t_240 = a0.f_7.clone();
t_241 = a0.f_8.clone();
t_242 = a0.f_9.clone();
t_243 = a0.f_10.clone();
t_244 = a0.f_11.clone();
t_245 = a0.f_12.clone();
t_246 = a0.f_13.clone();
t_247 = a0.f_14.clone();
t_248 = a0.f_15.clone();
t_249 = a0.f_16.clone();
{ let __nm_s = t_249;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_257 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) };
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_250 = __f0.clone();
t_251 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_252 = k_std_map_remove_e6697e34_u(t_251, v_250, v_223);
t_253 = k_std_map_size_c3eb92cc(x_252.clone());
t_254 = Big::S(0i64);
t_255 = __nm_beq(t_253, t_254);
if (t_255) != 0 {
r_256 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) };
} else {
r_256 = Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C1(x_252)) };
}
r_257 = r_256;
}
_ => {
__nm_trap();
}
}
}
t_258 = a0.f_17.clone();
t_259 = a0.f_18.clone();
t_260 = a0.f_19.clone();
t_261 = a0.f_20.clone();
t_262 = a0.f_21.clone();
t_263 = a0.f_22.clone();
t_264 = a0.f_23.clone();
t_265 = a0.f_24.clone();
t_266 = Tstrata_types_TenantSchema { f_0: t_233, f_1: t_234, f_2: t_235, f_3: t_236, f_4: t_237, f_5: t_238, f_6: t_239, f_7: t_240, f_8: t_241, f_9: t_242, f_10: t_243, f_11: t_244, f_12: t_245, f_13: t_246, f_14: t_247, f_15: t_248, f_16: r_257, f_17: t_258, f_18: t_259, f_19: t_260, f_20: t_261, f_21: t_262, f_22: t_263, f_23: t_264, f_24: t_265 };
r_494 = Tstd_Tuple2_19b4253f { f_0: r_232, f_1: t_266 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_267 = __f0.clone();
t_268 = v_267.f_0.clone();
t_269 = t_268.f_0.clone();
t_270 = __nm_cat(&*(Arc::<str>::from("define notice template ")), &*(t_269));
t_271 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_270)) };
t_272 = a0.f_0.clone();
t_273 = a0.f_1.clone();
t_274 = a0.f_2.clone();
t_275 = a0.f_3.clone();
t_276 = a0.f_4.clone();
t_277 = a0.f_5.clone();
t_278 = a0.f_6.clone();
t_279 = a0.f_7.clone();
t_280 = a0.f_8.clone();
t_281 = a0.f_9.clone();
t_282 = a0.f_10.clone();
t_283 = a0.f_11.clone();
t_284 = a0.f_12.clone();
t_285 = a0.f_13.clone();
t_286 = a0.f_14.clone();
t_287 = a0.f_15.clone();
t_288 = a0.f_16.clone();
t_289 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_290 = a0.f_17.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_292 = k_std_map_empty_bfe20ba6();
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_291 = __f0.clone();
r_292 = v_291;
}
_ => {
__nm_trap();
}
}
}
t_293 = v_267.f_0.clone();
t_294 = k_std_map_insert_8bfa2cff_u(t_289, r_292, t_293, v_267);
t_295 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(t_294)) };
t_296 = a0.f_18.clone();
t_297 = a0.f_19.clone();
t_298 = a0.f_20.clone();
t_299 = a0.f_21.clone();
t_300 = a0.f_22.clone();
t_301 = a0.f_23.clone();
t_302 = a0.f_24.clone();
t_303 = Tstrata_types_TenantSchema { f_0: t_272, f_1: t_273, f_2: t_274, f_3: t_275, f_4: t_276, f_5: t_277, f_6: t_278, f_7: t_279, f_8: t_280, f_9: t_281, f_10: t_282, f_11: t_283, f_12: t_284, f_13: t_285, f_14: t_286, f_15: t_287, f_16: t_288, f_17: t_295, f_18: t_296, f_19: t_297, f_20: t_298, f_21: t_299, f_22: t_300, f_23: t_301, f_24: t_302 };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_271, f_1: t_303 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_304 = __f0.clone();
t_305 = a0.f_17.clone();
{ let __nm_s = t_305;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_308 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_306 = __f0.clone();
t_307 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_308 = k_std_map_has_ed48918e_u(t_307, v_306, v_304.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_308) != 0 {
t_309 = v_304.f_0.clone();
t_310 = __nm_cat(&*(Arc::<str>::from("remove notice template ")), &*(t_309));
r_313 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_310)) };
} else {
t_311 = v_304.f_0.clone();
t_312 = __nm_cat(&*(Arc::<str>::from("no notice template ")), &*(t_311));
r_313 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_312)) };
}
t_314 = a0.f_0.clone();
t_315 = a0.f_1.clone();
t_316 = a0.f_2.clone();
t_317 = a0.f_3.clone();
t_318 = a0.f_4.clone();
t_319 = a0.f_5.clone();
t_320 = a0.f_6.clone();
t_321 = a0.f_7.clone();
t_322 = a0.f_8.clone();
t_323 = a0.f_9.clone();
t_324 = a0.f_10.clone();
t_325 = a0.f_11.clone();
t_326 = a0.f_12.clone();
t_327 = a0.f_13.clone();
t_328 = a0.f_14.clone();
t_329 = a0.f_15.clone();
t_330 = a0.f_16.clone();
t_331 = a0.f_17.clone();
{ let __nm_s = t_331;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_339 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) };
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_332 = __f0.clone();
t_333 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
x_334 = k_std_map_remove_97187290_u(t_333, v_332, v_304);
t_335 = k_std_map_size_acf2da74(x_334.clone());
t_336 = Big::S(0i64);
t_337 = __nm_beq(t_335, t_336);
if (t_337) != 0 {
r_338 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) };
} else {
r_338 = Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C1(x_334)) };
}
r_339 = r_338;
}
_ => {
__nm_trap();
}
}
}
t_340 = a0.f_18.clone();
t_341 = a0.f_19.clone();
t_342 = a0.f_20.clone();
t_343 = a0.f_21.clone();
t_344 = a0.f_22.clone();
t_345 = a0.f_23.clone();
t_346 = a0.f_24.clone();
t_347 = Tstrata_types_TenantSchema { f_0: t_314, f_1: t_315, f_2: t_316, f_3: t_317, f_4: t_318, f_5: t_319, f_6: t_320, f_7: t_321, f_8: t_322, f_9: t_323, f_10: t_324, f_11: t_325, f_12: t_326, f_13: t_327, f_14: t_328, f_15: t_329, f_16: t_330, f_17: r_339, f_18: t_340, f_19: t_341, f_20: t_342, f_21: t_343, f_22: t_344, f_23: t_345, f_24: t_346 };
r_494 = Tstd_Tuple2_19b4253f { f_0: r_313, f_1: t_347 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_348 = __f0.clone();
t_349 = v_348.f_0.clone();
t_350 = __nm_cat(&*(Arc::<str>::from("define token ")), &*(t_349));
t_351 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_350)) };
t_352 = a0.f_0.clone();
t_353 = a0.f_1.clone();
t_354 = a0.f_2.clone();
t_355 = a0.f_3.clone();
t_356 = a0.f_4.clone();
t_357 = a0.f_5.clone();
t_358 = a0.f_6.clone();
t_359 = a0.f_7.clone();
t_360 = a0.f_8.clone();
t_361 = a0.f_9.clone();
t_362 = a0.f_10.clone();
t_363 = a0.f_11.clone();
t_364 = a0.f_12.clone();
t_365 = a0.f_13.clone();
t_366 = a0.f_14.clone();
t_367 = a0.f_15.clone();
t_368 = a0.f_16.clone();
t_369 = a0.f_17.clone();
t_370 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_371 = a0.f_18.clone();
{ let __nm_s = t_371;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_373 = k_std_map_empty_de481d65();
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_372 = __f0.clone();
r_373 = v_372;
}
_ => {
__nm_trap();
}
}
}
t_374 = v_348.f_0.clone();
t_375 = k_std_map_insert_0cec6db1_u(t_370, r_373, t_374, v_348);
t_376 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(t_375)) };
t_377 = a0.f_19.clone();
t_378 = a0.f_20.clone();
t_379 = a0.f_21.clone();
t_380 = a0.f_22.clone();
t_381 = a0.f_23.clone();
t_382 = a0.f_24.clone();
t_383 = Tstrata_types_TenantSchema { f_0: t_352, f_1: t_353, f_2: t_354, f_3: t_355, f_4: t_356, f_5: t_357, f_6: t_358, f_7: t_359, f_8: t_360, f_9: t_361, f_10: t_362, f_11: t_363, f_12: t_364, f_13: t_365, f_14: t_366, f_15: t_367, f_16: t_368, f_17: t_369, f_18: t_376, f_19: t_377, f_20: t_378, f_21: t_379, f_22: t_380, f_23: t_381, f_24: t_382 };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_351, f_1: t_383 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_384 = __f0.clone();
t_385 = a0.f_18.clone();
{ let __nm_s = t_385;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_388 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_386 = __f0.clone();
t_387 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_388 = k_std_map_has_e04d1dcc_u(t_387, v_386, v_384.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_388) != 0 {
t_389 = __nm_cat(&*(Arc::<str>::from("remove token ")), &*(v_384.clone()));
r_391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_389)) };
} else {
t_390 = __nm_cat(&*(Arc::<str>::from("no token ")), &*(v_384.clone()));
r_391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_390)) };
}
t_392 = a0.f_0.clone();
t_393 = a0.f_1.clone();
t_394 = a0.f_2.clone();
t_395 = a0.f_3.clone();
t_396 = a0.f_4.clone();
t_397 = a0.f_5.clone();
t_398 = a0.f_6.clone();
t_399 = a0.f_7.clone();
t_400 = a0.f_8.clone();
t_401 = a0.f_9.clone();
t_402 = a0.f_10.clone();
t_403 = a0.f_11.clone();
t_404 = a0.f_12.clone();
t_405 = a0.f_13.clone();
t_406 = a0.f_14.clone();
t_407 = a0.f_15.clone();
t_408 = a0.f_16.clone();
t_409 = a0.f_17.clone();
t_410 = a0.f_18.clone();
{ let __nm_s = t_410;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_418 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) };
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_411 = __f0.clone();
t_412 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_413 = k_std_map_remove_9e7d5083_u(t_412, v_411, v_384);
t_414 = k_std_map_size_3a1e7d04(x_413.clone());
t_415 = Big::S(0i64);
t_416 = __nm_beq(t_414, t_415);
if (t_416) != 0 {
r_417 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) };
} else {
r_417 = Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C1(x_413)) };
}
r_418 = r_417;
}
_ => {
__nm_trap();
}
}
}
t_419 = a0.f_19.clone();
t_420 = a0.f_20.clone();
t_421 = a0.f_21.clone();
t_422 = a0.f_22.clone();
t_423 = a0.f_23.clone();
t_424 = a0.f_24.clone();
t_425 = Tstrata_types_TenantSchema { f_0: t_392, f_1: t_393, f_2: t_394, f_3: t_395, f_4: t_396, f_5: t_397, f_6: t_398, f_7: t_399, f_8: t_400, f_9: t_401, f_10: t_402, f_11: t_403, f_12: t_404, f_13: t_405, f_14: t_406, f_15: t_407, f_16: t_408, f_17: t_409, f_18: r_418, f_19: t_419, f_20: t_420, f_21: t_421, f_22: t_422, f_23: t_423, f_24: t_424 };
r_494 = Tstd_Tuple2_19b4253f { f_0: r_391, f_1: t_425 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_426 = __f0.clone();
t_427 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_428 = __nm_cat(&*(t_427), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_429 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_428)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_429, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_430 = __f0.clone();
t_431 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_432 = __nm_cat(&*(t_431), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_433 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_432)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_433, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_434 = __f0.clone();
v_435 = __f1.clone();
t_436 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_437 = __nm_cat(&*(t_436), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_438 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_437)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_438, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_439 = __f0.clone();
t_440 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_441 = __nm_cat(&*(t_440), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_442 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_441)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_442, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_443 = __f0.clone();
t_444 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_445 = __nm_cat(&*(t_444), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_446 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_445)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_446, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_447 = __f0.clone();
v_448 = __f1.clone();
v_449 = __f2.clone();
t_450 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_451 = __nm_cat(&*(t_450), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_452 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_451)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_452, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_453 = __f0.clone();
v_454 = __f1.clone();
v_455 = __f2.clone();
v_456 = __f3.clone();
t_457 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_458 = __nm_cat(&*(t_457), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_459 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_458)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_459, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_460 = __f0.clone();
v_461 = __f1.clone();
v_462 = __f2.clone();
v_463 = __f3.clone();
v_464 = __f4.clone();
v_465 = __f5.clone();
t_466 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_467 = __nm_cat(&*(t_466), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_468 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_467)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_468, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_469 = __f0.clone();
v_470 = __f1.clone();
t_471 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_472 = __nm_cat(&*(t_471), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_473 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_472)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_473, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_474 = __f0.clone();
t_475 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_476 = __nm_cat(&*(t_475), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_477 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_476)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_477, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_478 = __f0.clone();
t_479 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_480 = __nm_cat(&*(t_479), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_481 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_480)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_481, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_482 = __f0.clone();
t_483 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_484 = __nm_cat(&*(t_483), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_485 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_484)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_485, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_486 = __f0.clone();
t_487 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_488 = __nm_cat(&*(t_487), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_489 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_488)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_489, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_490 = __f0.clone();
t_491 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_492 = __nm_cat(&*(t_491), &*(Arc::<str>::from(" is not a change of a template or a token")));
t_493 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_492)) };
r_494 = Tstd_Tuple2_19b4253f { f_0: t_493, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_494;
}

