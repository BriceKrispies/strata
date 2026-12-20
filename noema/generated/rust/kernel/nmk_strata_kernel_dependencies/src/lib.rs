#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_definitions::*;
use nmk_strata_kernel_types::*;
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
pub struct Tstd_Map_b4bd2290 {
pub f_0: Arc<Vec<Tstd_Tuple2_b38f3760>>,
}

impl Tstd_Map_b4bd2290 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple2_295394a8 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstd_Map_59c400e5,
}

impl Tstd_Tuple2_295394a8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_295394a8 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) } } }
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

pub fn k_std_array_bsearch_c132e0b8_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6bb949e5_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_concat_023d3b52_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Arc<Vec<Tstd_Tuple2_295394a8>>) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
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

pub fn k_std_array_insert_at_77751e1f_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Big, mut a2: Tstd_Tuple2_295394a8) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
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
return k_std_array_concat_023d3b52_u(t_3, t_7);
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

pub fn k_std_fst_c149a84f(mut a0: Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0.clone();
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

pub fn k_std_map_entries_ea108baa(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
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

pub fn k_std_map_get_d32902ca_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Option_cc8b1a0a {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_6: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut r_7: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C1(t_6)) };
} else {
r_7 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C0) };
}
return r_7;
}

pub fn k_std_map_insert_e3fee5f9_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstd_Map_59c400e5) -> Tstd_Map_3fb0a56e {
let mut x_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_ea108baa(a1.clone());
x_1 = k_std_map_search_da43d36e_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_295394a8 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_295394a8 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_77751e1f_u(x_0, t_8, t_9);
}
return Tstd_Map_3fb0a56e { f_0: r_10 };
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

pub fn k_std_map_search_da43d36e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_ea108baa(a1);
return k_std_array_bsearch_c132e0b8_u(a0, t_0, t_1, a2);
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

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f(mut a0: Tstrata_kernel_dependencies_DependencyGraph) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> Tstd_Set_af8caed9 { k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9>) };
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_l_0(mut cp_1: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_2: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_5: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_6: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_19: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = k_std_map_entries_1e9d8282(t_2);
t_4 = k_std_set_empty_d71be67b();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_Tuple2_cmp_04ec56b6(t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = (&*(t_12))(t_13);
t_15 = t_10.f_1.clone();
t_16 = k_std_set_has_fc4c0a4e_u(t_14, t_15, a0.clone());
if (t_16) != 0 {
t_17 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_18 = t_6.f_0.clone();
r_19 = k_std_set_insert_a9d5ad60_u(t_17, t_5, t_18);
} else {
r_19 = t_5;
}
t_5 = r_19;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_0: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_3: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_4: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_16: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_17: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = k_std_map_entries_1e9d8282(t_0);
t_2 = k_std_set_empty_d71be67b();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_1.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_10 = k_std_Tuple2_cmp_04ec56b6(t_9);
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = (&*(t_10))(t_11);
t_13 = t_8.f_1.clone();
t_14 = k_std_set_has_fc4c0a4e_u(t_12, t_13, a1.clone());
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_16 = t_4.f_0.clone();
r_17 = k_std_set_insert_a9d5ad60_u(t_15, t_3, t_16);
} else {
r_17 = t_3;
}
t_3 = r_17;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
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

