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
use nmkp_strata_kernel_agents_cyc_1::*;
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
pub struct Tstd_Tuple2_4313eb96 {
pub f_0: Tstrata_types_RoleId,
pub f_1: Tstrata_kernel_rules_RolePower,
}

impl Tstd_Tuple2_4313eb96 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4313eb96 { f_0: Tstrata_types_RoleId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C0(Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(Arc::<str>::from(""))) })) } } }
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
pub struct Tstd_Tuple3_62490a0d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstrata_kernel_dependencies_Reads,
pub f_2: Tstrata_kernel_dependencies_Reads,
}

impl Tstd_Tuple3_62490a0d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_62490a0d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } }, f_2: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } } }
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
pub struct Tstrata_kernel_rewrite_Sub {
pub f_0: Tstrata_types_SchemaChange,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstrata_kernel_rewrite_Sub {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rewrite_Sub { f_0: Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Arc::<str>::from(""))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_rules_RolePower {
C0(Tstrata_types_Grant),
C1(Tstrata_types_PolicyId, Tstrata_types_Action, Tstrata_types_Resource, Tstd_Option_28e54c83),
}
#[derive(Clone)]
pub struct Tstrata_kernel_rules_RolePower { pub v: Arc<__nm_Tstrata_kernel_rules_RolePower> }

impl Tstrata_kernel_rules_RolePower {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C0(Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(Arc::<str>::from(""))) })) } }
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

pub fn k_std_array_any_5533c468_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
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

pub fn k_std_set_inter_0cc153b5_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstd_Set_af8caed9) -> Tstd_Set_af8caed9 {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_4: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_3 = { let __c0 = a0; let __c1 = a2; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_std_set_inter_0cc153b5_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_4 = k_std_set_elements_1e0e2f82(a1);
t_5 = k_std_array_filter_c2822460_u(t_3, t_4);
return Tstd_Set_af8caed9 { f_0: t_5 };
}

pub fn k_std_set_inter_0cc153b5_u_l_0(mut cp_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut cp_2: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
return k_std_set_has_e18df56a_u(cp_1, cp_2, a0);
}

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-post");
}

pub fn k_strata_kernel_definitions_all_steps_a0492d2e(mut a0: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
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
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
v_22 = __f5.clone();
v_23 = __f6.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
v_27 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
v_31 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
v_39 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(v_42);
t_45 = k_strata_kernel_definitions_all_steps_a0492d2e(v_43);
r_50 = k_std_array_concat_3be11c0c_u(t_44, t_45);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
v_49 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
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

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e(mut a0: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_4: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_5: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_6: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_13: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_14: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_15: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_20: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_21: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_22: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_27: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_28: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_31: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_32: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_42: Arc<str> = Arc::<str>::from("");
let mut v_43: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut v_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut v_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_54: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_55: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_58: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_60: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut x_61: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut v_62: Arc<str> = Arc::<str>::from("");
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut v_73: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_74: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut v_78: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Arc<str> = Arc::<str>::from("");
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut v_84: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut v_86: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Arc<str> = Arc::<str>::from("");
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_98: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_99: Arc<str> = Arc::<str>::from("");
let mut v_100: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_101: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_103: u8 = 0u8;
let mut x_104: u8 = 0u8;
let mut v_105: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut t_110: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_33a57399| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>);
let mut t_111: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_112: u8 = 0u8;
let mut t_113: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut r_114: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut x_116: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_117: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_118: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut r_120: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_121: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = a0.f_6.clone();
t_1 = k_strata_kernel_definitions_all_steps_a0492d2e(t_0);
t_2 = Arc::new(Vec::<Tstd_Tuple2_33a57399>::new());
t_3 = k_std_set_empty_f00da84b();
t_4 = Tstd_Tuple2_6f51de83 { f_0: t_2, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.definitions.operation_powers");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_1[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
t_13 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_14 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_11)) };
t_15 = Tstd_Tuple2_33a57399 { f_0: t_13, f_1: t_14 };
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_15)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
v_19 = __f3.clone();
t_20 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_21 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_17)) };
t_22 = Tstd_Tuple2_33a57399 { f_0: t_20, f_1: t_21 };
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_22)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
t_26 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
t_27 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_24)) };
t_28 = Tstd_Tuple2_33a57399 { f_0: t_26, f_1: t_27 };
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_28)) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
v_33 = __f4.clone();
v_34 = __f5.clone();
v_35 = __f6.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
v_39 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
v_51 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
v_54 = __f2.clone();
v_55 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
v_58 = __f2.clone();
v_59 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
v_68 = __f3.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
v_71 = __f2.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
v_75 = __f3.clone();
v_76 = __f4.clone();
v_77 = __f5.clone();
v_78 = __f6.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
v_86 = __f3.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
v_90 = __f3.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
v_94 = __f3.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
v_98 = __f3.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
v_102 = __f3.clone();
r_103 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_104 = r_103;
{ let __nm_s = x_61;
match &*__nm_s.v {
__nm_Tstd_Option_28706086::C0 => {
r_115 = t_5.f_0.clone();
}
__nm_Tstd_Option_28706086::C1(__f0) => {
v_105 = __f0.clone();
t_110 = { let __c0 = v_105.clone(); (Arc::new(move |_a0: Tstd_Tuple2_33a57399| -> u8 { k_strata_kernel_definitions_operation_powe_04f6f68e_l_106(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>) };
t_111 = t_5.f_0.clone();
t_112 = k_std_array_any_91142356_u(t_110, t_111);
if (t_112) != 0 {
r_114 = t_5.f_0.clone();
} else {
t_113 = t_5.f_0.clone();
r_114 = { let mut __t = t_113; let __v = v_105; __nm_push("strata.kernel.definitions.operation_powers", &mut __t, __v); __t };
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
x_116 = r_115;
if (x_104) != 0 {
t_117 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_118 = t_5.f_1.clone();
t_119 = k_strata_kernel_definitions_LEDGER_POST_63c785e9(0u8);
r_120 = k_std_set_insert_9d1a40e7_u(t_117, t_118, t_119);
} else {
r_120 = t_5.f_1.clone();
}
x_121 = r_120;
t_5 = Tstd_Tuple2_6f51de83 { f_0: x_116, f_1: x_121 };
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_l_106(mut cp_109: Tstd_Tuple2_33a57399, mut a0: Tstd_Tuple2_33a57399) -> u8 {
let mut t_107: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>);
let mut t_108: Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>> = (Arc::new(|_p0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>);
t_107 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { k_strata_types_Action_eq_8bce0108(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>) };
t_108 = { (Arc::new(move |_a0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { k_strata_types_Resource_eq_ea274497(_a0) }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>) };
return k_std_Tuple2_eq_7298701e_u(t_107, t_108, a0, cp_109);
}

pub fn k_strata_kernel_definitions_uniques_78652d1e(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Tstrata_types_UniqueDef>> {
let mut t_0: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_1: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_UniqueDef>::new());
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_1c697a39(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(mut a0: Tstrata_kernel_dependencies_ChangeClass, mut a1: Tstrata_kernel_dependencies_ChangeClass) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_0 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_2 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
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

pub fn k_strata_kernel_dependencies_classify_e5e4b57f_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_ChangeClass {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_5: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_12: u8 = 0u8;
let mut t_13: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_14: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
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
let mut v_33: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_34: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_35: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_36: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_37: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_42: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_43: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_44: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_45: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_46: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_47: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_48: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_49: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: u8 = 0u8;
let mut v_64: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_65: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_66: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_67: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_70: Arc<str> = Arc::<str>::from("");
let mut v_71: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_72: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_94: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_95: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_96: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_97: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
t_4 = v_3.f_0.clone();
t_5 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_2, t_4);
t_6 = v_3.f_2.clone();
r_97 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_5, t_6);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
v_11 = __f4.clone();
v_12 = __f5.clone();
t_13 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_7, v_8);
t_14 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(v_10, v_11)) };
r_97 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_13, t_14);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_21 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_24 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_25 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_26 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_27 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_28 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_29 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_30 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_31 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_32 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_33 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_34 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_35 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_36 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_37 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_42 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_43 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_44 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_45 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_46 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_47 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_48 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_49 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_52 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_55 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_58 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_61 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_64 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_65 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_66 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_67 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_68 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_69 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_70 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_71 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_72 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_75 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_76 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C1) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
v_83 = __f3.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C1) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
v_87 = __f3.clone();
v_88 = __f4.clone();
v_89 = __f5.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_92 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_93 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_94 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_95 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_96 = __f0.clone();
r_97 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_97;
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

pub fn k_strata_kernel_dependencies_field_class_4d8fae92_u(mut a0: Tstd_Option_0e9265c3, mut a1: Tstrata_types_FieldType) -> Tstrata_kernel_dependencies_ChangeClass {
let mut v_0: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut r_4: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_4 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_2.clone();
t_2 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u(t_1, a1);
if (t_2) != 0 {
r_3 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
} else {
r_3 = Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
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

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u(mut a0: Tstrata_kernel_dependencies_Footprint, mut a1: Tstrata_kernel_dependencies_DependencyGraph, mut a2: Tstrata_kernel_dependencies_DependencyGraph) -> Tstd_Set_af8caed9 {
let mut x_0: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_1: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_11: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_15: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_16: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_17: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_18: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_19: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_20: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut r_21: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut r_22: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut t_24: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_25: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_26: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_31: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_39: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_43: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_44: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_45: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_46: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_47: u8 = 0u8;
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_54: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_55: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_60: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_61: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_62: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_68: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_74: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_79: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_81: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_82: u8 = 0u8;
let mut t_90: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_91: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_92: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_93: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_94: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_96: u8 = 0u8;
let mut t_97: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_98: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut r_99: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_100: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
x_0 = a1.f_0.clone();
x_1 = a2.f_0.clone();
t_2 = k_std_map_entries_1e9d8282(x_0);
t_3 = Arc::new(Vec::<Tstd_Tuple3_62490a0d>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = t_5.f_0.clone();
t_12 = k_std_set_has_e18df56a_u(t_9, t_10, t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_15 = t_5.f_0.clone();
t_16 = k_std_map_get_38f59e90_u(t_14, x_1.clone(), t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_21 = t_4;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_5.f_0.clone();
t_19 = t_5.f_1.clone();
t_20 = Tstd_Tuple3_62490a0d { f_0: t_18, f_1: t_19, f_2: v_17 };
r_21 = { let mut __t = t_4; let __v = t_20; __nm_push("strata.kernel.dependencies.impact_between", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
} else {
r_22 = t_4;
}
t_4 = r_22;
t_6 = (t_6).wrapping_add(1u64);
}
x_23 = t_4;
t_24 = k_std_set_empty_d71be67b();
t_25 = t_24;
t_27 = 0u64;
t_28 = (x_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = x_23[__nm_ix(t_27)].clone();
t_30 = t_26.f_1.clone();
t_31 = t_26.f_2.clone();
t_38 = { let __c0 = a0.f_0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_32(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_39 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_40 = k_std_Tuple2_cmp_04ec56b6(t_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_42 = (&*(t_40))(t_41);
t_43 = t_30.f_1.clone();
t_44 = t_31.f_1.clone();
t_45 = k_std_set_inter_84826825_u(t_42, t_43, t_44);
t_46 = k_std_set_elements_e635f88a(t_45);
t_47 = k_std_array_any_d95f9cce_u(t_38, t_46);
t_51 = { let __c0 = a0.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_48(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = t_30.f_0.clone();
t_54 = t_31.f_0.clone();
t_55 = k_std_set_inter_dbadedf4_u(t_52, t_53, t_54);
t_56 = k_std_set_elements_f0e6db89(t_55);
t_57 = k_std_array_any_77ece951_u(t_51, t_56);
t_58 = ((t_47) | (t_57));
if (t_58) != 0 {
t_59 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_60 = t_26.f_0.clone();
r_61 = k_std_set_insert_a9d5ad60_u(t_59, t_25, t_60);
} else {
r_61 = t_25;
}
t_25 = r_61;
t_27 = (t_27).wrapping_add(1u64);
}
x_62 = t_25;
t_63 = Big::S(0i64);
t_64 = __nm_bofu((((x_23.len() as u64)) as u128));
t_65 = Big::S(1i64);
t_66 = __nm_badd(t_64, t_65);
t_67 = k_std_array_range_b5e8a0dd_u(t_63, t_66);
t_68 = x_62;
t_70 = 0u64;
t_71 = (t_67.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_67[__nm_ix(t_70)].clone();
t_73 = t_68;
t_75 = 0u64;
t_76 = (x_23.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_23[__nm_ix(t_75)].clone();
t_78 = t_74.f_1.clone();
t_79 = t_74.f_2.clone();
t_80 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_81 = t_74.f_0.clone();
t_82 = k_std_set_has_e18df56a_u(t_80, t_73.clone(), t_81);
if (t_82) != 0 {
r_100 = t_73;
} else {
t_90 = { let __c0 = t_73.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_83(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_91 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_92 = t_78.f_2.clone();
t_93 = t_79.f_2.clone();
t_94 = k_std_set_inter_0cc153b5_u(t_91, t_92, t_93);
t_95 = k_std_set_elements_1e0e2f82(t_94);
t_96 = k_std_array_any_5533c468_u(t_90, t_95);
if (t_96) != 0 {
t_97 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_98 = t_74.f_0.clone();
r_99 = k_std_set_insert_a9d5ad60_u(t_97, t_73, t_98);
} else {
r_99 = t_73;
}
r_100 = r_99;
}
t_73 = r_100;
t_75 = (t_75).wrapping_add(1u64);
}
t_68 = t_73;
t_70 = (t_70).wrapping_add(1u64);
}
return t_68;
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_32(mut cp_37: Tstd_Set_bdc8c710, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = k_std_Tuple2_cmp_04ec56b6(t_33);
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = (&*(t_34))(t_35);
return k_std_set_has_fc4c0a4e_u(t_36, cp_37, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_48(mut cp_50: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_49: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_49 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_49, cp_50, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_83(mut cp_85: Tstd_Set_af8caed9, mut cp_88: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_84: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_86: u8 = 0u8;
let mut t_87: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_89: u8 = 0u8;
t_84 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_86 = k_std_set_has_e18df56a_u(t_84, cp_85, a0.clone());
t_87 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_89 = k_std_set_has_e18df56a_u(t_87, cp_88, a0);
return ((t_86) | (t_89));
}

pub fn k_strata_kernel_dependencies_impact_d8f7b008_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_af8caed9 {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_1: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a1.clone());
t_1 = k_strata_kernel_dependencies_footprint_f71459f1_u(a0, a1);
return k_strata_kernel_dependencies_impact_betwee_82a95028_u(t_1, x_0.clone(), x_0.clone());
}

pub fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_types_FieldType) -> u8 {
let mut t_0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_3: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: u64 = 0u64;
let mut v_11: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_12: u8 = 0u8;
let mut v_13: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_22: u64 = 0u64;
let mut v_23: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_27: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: u64 = 0u64;
let mut v_30: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut tcp_a0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut tcp_a1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.same_or_wider");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
t_0 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_0, a1);
}
__nm_Tstrata_types_FieldType::C1 => {
t_1 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_1, a1);
}
__nm_Tstrata_types_FieldType::C2 => {
t_2 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C2) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_2, a1);
}
__nm_Tstrata_types_FieldType::C3 => {
t_3 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_3, a1);
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_12 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_4, v_6);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_8 = __f0.clone();
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_12;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_13 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0.clone();
tcp_a0 = v_13;
tcp_a1 = v_16;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_20 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_20;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
t_24 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C6(v_21, v_22, v_23)) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_24, a1);
}
__nm_Tstrata_types_FieldType::C7 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_31 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_27 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_31 = 1u8;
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
return r_32;
}
}

pub fn k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("separations-define");
}

pub fn k_strata_kernel_duties_is_separation_chang_11fa8cec(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0.clone();
r_92 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_holds_is_hold_change_cdab3f1e(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0.clone();
r_92 = 1u8;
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

pub fn k_strata_kernel_ledger_account_limit_3c970318_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> Tstd_Option_93418ad5 {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_5: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_6: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_12: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_13: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut r_14: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut r_15: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_15 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_2.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_14 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_3 = __f0.clone();
t_4 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.ledger.account_limit");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_10 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_6.clone(), a1.clone(), a2.clone(), a3.clone());
if (t_10) != 0 {
r_11 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_6)) };
} else {
r_11 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_13 = r_11;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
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
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_ledger_accounts_of_61d914fc(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_3: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_3 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
r_3 = k_std_map_values_0d00efc3(t_2);
}
_ => {
__nm_trap();
}
}
}
return r_3;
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

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_1: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut t_2: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_3: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_16: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_24: u8 = 0u8;
let mut t_25: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_30: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_35: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_40: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_43: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_44: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_46: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_47: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_48: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_49: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_52: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_53: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_55: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_56: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_57: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_58: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_59: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_60: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_61: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_63: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_64: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_65: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_67: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_68: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_69: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_71: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_72: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_73: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_74: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_75: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_76: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_77: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_78: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_79: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_80: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_81: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_83: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_84: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_85: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_86: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_87: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_88: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_89: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_91: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_92: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_93: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_95: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_96: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_97: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_98: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_99: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_100: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_101: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_102: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_103: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_104: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_105: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_106: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_107: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_109: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_110: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_111: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_112: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_113: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_114: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_115: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_117: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_118: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_119: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_120: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_121: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_122: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_123: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_125: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_126: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_127: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_128: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_129: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_130: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_131: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_133: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_134: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_135: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_137: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_138: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_139: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_140: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_141: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_142: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_143: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_144: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_146: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_147: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_148: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_149: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_150: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_151: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_152: u8 = 0u8;
let mut t_157: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_158: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_159: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_160: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_161: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_162: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_163: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_164: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_165: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_166: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_167: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_173: u8 = 0u8;
let mut t_174: u8 = 0u8;
let mut t_175: Big = Big::default();
let mut t_176: Big = Big::default();
let mut t_177: u8 = 0u8;
let mut x_178: u8 = 0u8;
let mut t_179: Big = Big::default();
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut x_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_184: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_186: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_187: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_188: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_189: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_195: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_196: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_197: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_198: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_199: Big = Big::default();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_203: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_204: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_205: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_206: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_207: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_208: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_209: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_210: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_211: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_212: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_213: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_214: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_215: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_216: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_222: u8 = 0u8;
let mut t_223: u8 = 0u8;
let mut t_224: Big = Big::default();
let mut t_225: Big = Big::default();
let mut t_226: u8 = 0u8;
let mut x_227: u8 = 0u8;
let mut t_228: Big = Big::default();
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut x_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_233: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_234: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_235: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_236: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_237: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_238: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_244: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_245: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_246: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_247: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_248: Big = Big::default();
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_252: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_253: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_254: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_255: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_256: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_257: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_258: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_259: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_260: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_261: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_262: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_263: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_264: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_265: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_266: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_267: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_268: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_269: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_270: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_271: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_272: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_273: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut x_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_276: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_277: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_278: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_279: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_280: u8 = 0u8;
let mut t_281: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_282: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_283: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_284: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut v_285: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_286: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_287: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_288: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_289: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_290: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_291: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_292: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_293: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_294: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_295: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_296: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_297: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_298: Big = Big::default();
let mut t_304: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_305: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_306: Big = Big::default();
let mut t_307: u8 = 0u8;
let mut t_308: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_309: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_310: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_311: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_312: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_313: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_314: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_315: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_316: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_317: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_318: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_319: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_320: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_321: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_322: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_323: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_324: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_325: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_326: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_327: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_328: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_329: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_330: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_331: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_332: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_333: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_334: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_335: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_336: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_337: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_338: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_339: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_340: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_341: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_342: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_343: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_344: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_345: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_346: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_347: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_348: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_350: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_351: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_352: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_353: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_354: u8 = 0u8;
let mut t_355: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_356: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_357: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_358: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_359: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_360: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_361: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_362: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_363: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_364: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_365: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_366: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_367: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_368: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_369: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_370: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_371: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_372: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_373: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_374: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_375: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_376: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_377: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_378: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_379: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_380: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_381: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_382: Arc<str> = Arc::<str>::from("");
let mut t_383: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_384: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_385: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_386: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_387: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_388: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_389: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_390: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_391: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_392: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_393: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_394: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_395: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_396: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_397: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_398: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_399: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_400: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_401: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_402: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_403: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_404: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_405: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_406: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_407: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_408: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_409: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_410: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_411: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_412: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_413: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_414: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_415: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_416: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_417: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_418: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_419: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_420: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_421: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_422: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_423: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_424: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_425: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_426: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_427: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_428: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_429: Arc<str> = Arc::<str>::from("");
let mut v_430: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_431: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_432: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_433: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_436: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_437: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_438: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_439: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_440: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_441: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_442: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_443: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_444: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_445: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_446: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_447: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_448: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_449: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_450: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_451: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_452: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_453: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_454: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_455: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_456: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut x_457: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_458: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut t_459: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_460: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_461: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_462: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_463: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_464: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_465: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
t_0 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
t_1 = Tstd_Tuple2_b7ab344a { f_0: t_0, f_1: a2 };
t_2 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.check_limits");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_0f72eef0::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = v_8.f_0.clone();
t_12 = v_8.f_1.clone();
t_13 = Tstd_Tuple2_b7ab344a { f_0: t_11, f_1: t_12 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_13)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = v_8.f_0.clone();
t_17 = v_8.f_1.clone();
t_18 = Tstd_Tuple2_b7ab344a { f_0: t_16, f_1: t_17 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_18)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
v_24 = __f5.clone();
t_25 = v_8.f_0.clone();
t_26 = v_8.f_1.clone();
t_27 = Tstd_Tuple2_b7ab344a { f_0: t_25, f_1: t_26 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_27)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
t_30 = v_8.f_0.clone();
t_31 = v_8.f_1.clone();
t_32 = Tstd_Tuple2_b7ab344a { f_0: t_30, f_1: t_31 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
t_35 = v_8.f_0.clone();
t_36 = v_8.f_1.clone();
t_37 = Tstd_Tuple2_b7ab344a { f_0: t_35, f_1: t_36 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_37)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = v_8.f_0.clone();
t_41 = v_8.f_1.clone();
t_42 = Tstd_Tuple2_b7ab344a { f_0: t_40, f_1: t_41 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_43 = __f0.clone();
t_44 = v_8.f_0.clone();
t_45 = v_8.f_1.clone();
t_46 = Tstd_Tuple2_b7ab344a { f_0: t_44, f_1: t_45 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_46)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
t_49 = v_8.f_0.clone();
t_50 = v_8.f_1.clone();
t_51 = Tstd_Tuple2_b7ab344a { f_0: t_49, f_1: t_50 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_51)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_52 = __f0.clone();
t_53 = v_8.f_0.clone();
t_54 = v_8.f_1.clone();
t_55 = Tstd_Tuple2_b7ab344a { f_0: t_53, f_1: t_54 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_55)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_56 = __f0.clone();
t_57 = v_8.f_0.clone();
t_58 = v_8.f_1.clone();
t_59 = Tstd_Tuple2_b7ab344a { f_0: t_57, f_1: t_58 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_59)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_60 = __f0.clone();
t_61 = v_8.f_0.clone();
t_62 = v_8.f_1.clone();
t_63 = Tstd_Tuple2_b7ab344a { f_0: t_61, f_1: t_62 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_63)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_64 = __f0.clone();
t_65 = v_8.f_0.clone();
t_66 = v_8.f_1.clone();
t_67 = Tstd_Tuple2_b7ab344a { f_0: t_65, f_1: t_66 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_67)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_68 = __f0.clone();
t_69 = v_8.f_0.clone();
t_70 = v_8.f_1.clone();
t_71 = Tstd_Tuple2_b7ab344a { f_0: t_69, f_1: t_70 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_71)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_72 = __f0.clone();
t_73 = v_8.f_0.clone();
t_74 = v_8.f_1.clone();
t_75 = Tstd_Tuple2_b7ab344a { f_0: t_73, f_1: t_74 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_75)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_76 = __f0.clone();
t_77 = v_8.f_0.clone();
t_78 = v_8.f_1.clone();
t_79 = Tstd_Tuple2_b7ab344a { f_0: t_77, f_1: t_78 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_80 = __f0.clone();
t_81 = v_8.f_0.clone();
t_82 = v_8.f_1.clone();
t_83 = Tstd_Tuple2_b7ab344a { f_0: t_81, f_1: t_82 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_83)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_84 = __f0.clone();
t_85 = v_8.f_0.clone();
t_86 = v_8.f_1.clone();
t_87 = Tstd_Tuple2_b7ab344a { f_0: t_85, f_1: t_86 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_87)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_88 = __f0.clone();
t_89 = v_8.f_0.clone();
t_90 = v_8.f_1.clone();
t_91 = Tstd_Tuple2_b7ab344a { f_0: t_89, f_1: t_90 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_91)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_92 = __f0.clone();
t_93 = v_8.f_0.clone();
t_94 = v_8.f_1.clone();
t_95 = Tstd_Tuple2_b7ab344a { f_0: t_93, f_1: t_94 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_95)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_96 = __f0.clone();
t_97 = v_8.f_0.clone();
t_98 = v_8.f_1.clone();
t_99 = Tstd_Tuple2_b7ab344a { f_0: t_97, f_1: t_98 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_99)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_100 = __f0.clone();
t_101 = v_8.f_0.clone();
t_102 = v_8.f_1.clone();
t_103 = Tstd_Tuple2_b7ab344a { f_0: t_101, f_1: t_102 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_103)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_104 = __f0.clone();
t_105 = v_8.f_0.clone();
t_106 = v_8.f_1.clone();
t_107 = Tstd_Tuple2_b7ab344a { f_0: t_105, f_1: t_106 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_107)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
t_110 = v_8.f_0.clone();
t_111 = v_8.f_1.clone();
t_112 = Tstd_Tuple2_b7ab344a { f_0: t_110, f_1: t_111 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_112)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
t_115 = v_8.f_0.clone();
t_116 = v_8.f_1.clone();
t_117 = Tstd_Tuple2_b7ab344a { f_0: t_115, f_1: t_116 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_117)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_118 = __f0.clone();
t_119 = v_8.f_0.clone();
t_120 = v_8.f_1.clone();
t_121 = Tstd_Tuple2_b7ab344a { f_0: t_119, f_1: t_120 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_121)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_122 = __f0.clone();
t_123 = v_8.f_0.clone();
t_124 = v_8.f_1.clone();
t_125 = Tstd_Tuple2_b7ab344a { f_0: t_123, f_1: t_124 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_125)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_126 = __f0.clone();
t_127 = v_8.f_0.clone();
t_128 = v_8.f_1.clone();
t_129 = Tstd_Tuple2_b7ab344a { f_0: t_127, f_1: t_128 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_129)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_130 = __f0.clone();
t_131 = v_8.f_0.clone();
t_132 = v_8.f_1.clone();
t_133 = Tstd_Tuple2_b7ab344a { f_0: t_131, f_1: t_132 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_133)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_134 = __f0.clone();
t_135 = v_8.f_0.clone();
t_136 = v_8.f_1.clone();
t_137 = Tstd_Tuple2_b7ab344a { f_0: t_135, f_1: t_136 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_137)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_138 = __f0.clone();
t_139 = v_8.f_0.clone();
t_140 = v_8.f_1.clone();
t_141 = Tstd_Tuple2_b7ab344a { f_0: t_139, f_1: t_140 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_141)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_142 = __f0.clone();
t_143 = v_142.f_1.clone();
{ let __nm_s = t_143;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_144 = v_8.f_0.clone();
t_145 = v_8.f_1.clone();
t_146 = Tstd_Tuple2_b7ab344a { f_0: t_144, f_1: t_145 };
r_257 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_146)) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_147 = __f0.clone();
t_148 = v_8.f_0.clone();
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
t_149 = a0.f_1.clone();
t_150 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
t_151 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_150)) };
t_152 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_149, t_151);
if (t_152) != 0 {
t_157 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_153(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_158 = a0.f_0.clone();
t_159 = t_158.f_9.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_164 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_160 = __f0.clone();
t_161 = v_160.f_2.clone();
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_163 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_162 = __f0.clone();
r_163 = v_162;
}
_ => {
__nm_trap();
}
}
}
r_164 = r_163;
}
_ => {
__nm_trap();
}
}
}
x_165 = k_std_array_filter_8eab7c17_u(t_157, r_164);
t_166 = v_142.f_6.clone();
x_167 = k_strata_kernel_ledger_scope_text_dc8db58d(t_166);
t_172 = { let __c0 = v_142.f_0.clone(); let __c1 = v_142.f_1.clone(); let __c2 = x_167.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_168(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_173 = k_std_array_any_b535d3c4_u(t_172, x_165.clone());
t_174 = ((x_173) ^ (1u8));
t_175 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_176 = __nm_bofu((((x_165.len() as u64)) as u128));
t_177 = __nm_ble(t_175, t_176);
x_178 = ((t_174) & (t_177));
if (x_178) != 0 {
t_179 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_180 = __nm_bdec(t_179);
t_181 = __nm_cat(&*(Arc::<str>::from("too-many: a tenant holds at most ")), &*(t_180));
x_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(" account limits")));
t_183 = v_8.f_1.clone();
t_184 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("ledger:too-many-limits"), x_182.clone());
x_185 = { let mut __t = t_183; let __v = t_184; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_186 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_187 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_188 = Tstrata_types_DomainError { f_0: t_186, f_1: x_182, f_2: x_185.clone(), f_3: t_187 };
t_189 = Tstd_Tuple2_9d685bf5 { f_0: t_188, f_1: x_185 };
r_206 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_189)) };
} else {
t_195 = { let __c0 = v_142.f_0.clone(); let __c1 = v_142.f_1.clone(); let __c2 = x_167; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_190(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_196 = k_std_array_filter_8eab7c17_u(t_195, x_165);
x_197 = { let mut __t = t_196; let __v = v_142; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_198 = v_8.f_1.clone();
t_199 = __nm_bofu((((x_197.len() as u64)) as u128));
t_200 = __nm_bdec(t_199);
t_201 = __nm_cat(&*(t_200), &*(Arc::<str>::from(" account limit(s) after the change")));
t_202 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:account-limits"), t_201);
x_203 = { let mut __t = t_198; let __v = t_202; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_204 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(x_197)) };
t_205 = Tstd_Tuple2_b7ab344a { f_0: t_204, f_1: x_203 };
r_206 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_205)) };
}
r_212 = r_206;
} else {
t_207 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
t_208 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_207)) };
t_209 = k_strata_kernel_rules_insufficient_f1fa08ec(t_208);
t_210 = v_8.f_1.clone();
t_211 = Tstd_Tuple2_9d685bf5 { f_0: t_209, f_1: t_210 };
r_212 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_211)) };
}
r_256 = r_212;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_213 = __f0.clone();
x_214 = v_213;
t_215 = v_142.f_6.clone();
x_216 = k_strata_kernel_ledger_scope_text_dc8db58d(t_215);
t_221 = { let __c0 = v_142.f_0.clone(); let __c1 = v_142.f_1.clone(); let __c2 = x_216.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_217(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_222 = k_std_array_any_b535d3c4_u(t_221, x_214.clone());
t_223 = ((x_222) ^ (1u8));
t_224 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_225 = __nm_bofu((((x_214.len() as u64)) as u128));
t_226 = __nm_ble(t_224, t_225);
x_227 = ((t_223) & (t_226));
if (x_227) != 0 {
t_228 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_229 = __nm_bdec(t_228);
t_230 = __nm_cat(&*(Arc::<str>::from("too-many: a tenant holds at most ")), &*(t_229));
x_231 = __nm_cat(&*(t_230), &*(Arc::<str>::from(" account limits")));
t_232 = v_8.f_1.clone();
t_233 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("ledger:too-many-limits"), x_231.clone());
x_234 = { let mut __t = t_232; let __v = t_233; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_235 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_236 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_237 = Tstrata_types_DomainError { f_0: t_235, f_1: x_231, f_2: x_234.clone(), f_3: t_236 };
t_238 = Tstd_Tuple2_9d685bf5 { f_0: t_237, f_1: x_234 };
r_255 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_238)) };
} else {
t_244 = { let __c0 = v_142.f_0.clone(); let __c1 = v_142.f_1.clone(); let __c2 = x_216; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_239(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_245 = k_std_array_filter_8eab7c17_u(t_244, x_214);
x_246 = { let mut __t = t_245; let __v = v_142; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_247 = v_8.f_1.clone();
t_248 = __nm_bofu((((x_246.len() as u64)) as u128));
t_249 = __nm_bdec(t_248);
t_250 = __nm_cat(&*(t_249), &*(Arc::<str>::from(" account limit(s) after the change")));
t_251 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:account-limits"), t_250);
x_252 = { let mut __t = t_247; let __v = t_251; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_253 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(x_246)) };
t_254 = Tstd_Tuple2_b7ab344a { f_0: t_253, f_1: x_252 };
r_255 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_254)) };
}
r_256 = r_255;
}
_ => {
__nm_trap();
}
}
}
r_257 = r_256;
}
_ => {
__nm_trap();
}
}
}
r_454 = r_257;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_258 = __f0.clone();
{ let __nm_s = v_258;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_259 = __f0.clone();
t_260 = v_8.f_0.clone();
t_261 = v_8.f_1.clone();
t_262 = Tstd_Tuple2_b7ab344a { f_0: t_260, f_1: t_261 };
r_316 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_262)) };
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_263 = __f0.clone();
t_264 = v_8.f_0.clone();
t_265 = v_8.f_1.clone();
t_266 = Tstd_Tuple2_b7ab344a { f_0: t_264, f_1: t_265 };
r_316 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_266)) };
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_267 = __f0.clone();
v_268 = __f1.clone();
v_269 = __f2.clone();
{ let __nm_s = v_268;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_270 = v_8.f_0.clone();
t_271 = v_8.f_1.clone();
t_272 = Tstd_Tuple2_b7ab344a { f_0: t_270, f_1: t_271 };
r_315 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_272)) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_273 = __f0.clone();
x_274 = k_strata_kernel_ledger_scope_text_dc8db58d(v_269);
t_275 = v_8.f_0.clone();
{ let __nm_s = t_275;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
t_276 = a0.f_1.clone();
t_277 = k_strata_kernel_ledger_scope_value_6b18bec3(x_274.clone());
t_278 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_273.clone(), v_267.clone(), t_277)) };
t_279 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_278)) };
t_280 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_276, t_279);
if (t_280) != 0 {
t_281 = a0.f_0.clone();
t_282 = k_strata_kernel_ledger_account_limit_3c970318_u(t_281, v_273, v_267.clone(), x_274);
{ let __nm_s = t_282;
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_283 = v_8.f_1.clone();
t_284 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u(v_267, t_283);
r_289 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_284)) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_285 = __f0.clone();
t_286 = v_8.f_0.clone();
t_287 = v_8.f_1.clone();
t_288 = Tstd_Tuple2_b7ab344a { f_0: t_286, f_1: t_287 };
r_289 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_288)) };
}
_ => {
__nm_trap();
}
}
}
r_296 = r_289;
} else {
t_290 = k_strata_kernel_ledger_scope_value_6b18bec3(x_274);
t_291 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_273, v_267, t_290)) };
t_292 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_291)) };
t_293 = k_strata_kernel_rules_insufficient_f1fa08ec(t_292);
t_294 = v_8.f_1.clone();
t_295 = Tstd_Tuple2_9d685bf5 { f_0: t_293, f_1: t_294 };
r_296 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_295)) };
}
r_314 = r_296;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_297 = __f0.clone();
x_298 = __nm_bofu((((v_297.len() as u64)) as u128));
t_304 = { let __c0 = v_273; let __c1 = v_267.clone(); let __c2 = x_274; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_299(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_305 = k_std_array_filter_8eab7c17_u(t_304, v_297);
t_306 = __nm_bofu((((x_305.len() as u64)) as u128));
t_307 = __nm_beq(t_306, x_298);
if (t_307) != 0 {
t_308 = v_8.f_1.clone();
t_309 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u(v_267, t_308);
r_313 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_309)) };
} else {
t_310 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(x_305)) };
t_311 = v_8.f_1.clone();
t_312 = Tstd_Tuple2_b7ab344a { f_0: t_310, f_1: t_311 };
r_313 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_312)) };
}
r_314 = r_313;
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
}
_ => {
__nm_trap();
}
}
}
r_454 = r_316;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_317 = __f0.clone();
v_318 = __f1.clone();
t_319 = v_8.f_0.clone();
t_320 = v_8.f_1.clone();
t_321 = Tstd_Tuple2_b7ab344a { f_0: t_319, f_1: t_320 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_321)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_322 = __f0.clone();
t_323 = v_8.f_0.clone();
t_324 = v_8.f_1.clone();
t_325 = Tstd_Tuple2_b7ab344a { f_0: t_323, f_1: t_324 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_325)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_326 = __f0.clone();
v_327 = __f1.clone();
t_328 = v_8.f_0.clone();
t_329 = v_8.f_1.clone();
t_330 = Tstd_Tuple2_b7ab344a { f_0: t_328, f_1: t_329 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_330)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_331 = __f0.clone();
t_332 = v_8.f_0.clone();
t_333 = v_8.f_1.clone();
t_334 = Tstd_Tuple2_b7ab344a { f_0: t_332, f_1: t_333 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_334)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_335 = __f0.clone();
v_336 = __f1.clone();
t_337 = v_8.f_0.clone();
t_338 = v_8.f_1.clone();
t_339 = Tstd_Tuple2_b7ab344a { f_0: t_337, f_1: t_338 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_339)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_340 = __f0.clone();
t_341 = v_8.f_0.clone();
t_342 = v_8.f_1.clone();
t_343 = Tstd_Tuple2_b7ab344a { f_0: t_341, f_1: t_342 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_343)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_344 = __f0.clone();
v_345 = __f1.clone();
t_346 = v_8.f_0.clone();
t_347 = v_8.f_1.clone();
t_348 = Tstd_Tuple2_b7ab344a { f_0: t_346, f_1: t_347 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_348)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_349 = __f0.clone();
t_350 = v_8.f_0.clone();
t_351 = v_8.f_1.clone();
t_352 = Tstd_Tuple2_b7ab344a { f_0: t_350, f_1: t_351 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_352)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_353 = __f0.clone();
v_354 = __f1.clone();
t_355 = v_8.f_0.clone();
t_356 = v_8.f_1.clone();
t_357 = Tstd_Tuple2_b7ab344a { f_0: t_355, f_1: t_356 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_357)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_358 = __f0.clone();
t_359 = v_8.f_0.clone();
t_360 = v_8.f_1.clone();
t_361 = Tstd_Tuple2_b7ab344a { f_0: t_359, f_1: t_360 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_361)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_362 = __f0.clone();
t_363 = v_8.f_0.clone();
t_364 = v_8.f_1.clone();
t_365 = Tstd_Tuple2_b7ab344a { f_0: t_363, f_1: t_364 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_365)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_366 = __f0.clone();
t_367 = v_8.f_0.clone();
t_368 = v_8.f_1.clone();
t_369 = Tstd_Tuple2_b7ab344a { f_0: t_367, f_1: t_368 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_369)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_370 = __f0.clone();
t_371 = v_8.f_0.clone();
t_372 = v_8.f_1.clone();
t_373 = Tstd_Tuple2_b7ab344a { f_0: t_371, f_1: t_372 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_373)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_374 = __f0.clone();
t_375 = v_8.f_0.clone();
t_376 = v_8.f_1.clone();
t_377 = Tstd_Tuple2_b7ab344a { f_0: t_375, f_1: t_376 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_377)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_378 = __f0.clone();
t_379 = v_8.f_0.clone();
t_380 = v_8.f_1.clone();
t_381 = Tstd_Tuple2_b7ab344a { f_0: t_379, f_1: t_380 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_381)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_382 = __f0.clone();
t_383 = v_8.f_0.clone();
t_384 = v_8.f_1.clone();
t_385 = Tstd_Tuple2_b7ab344a { f_0: t_383, f_1: t_384 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_385)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_386 = __f0.clone();
t_387 = v_8.f_0.clone();
t_388 = v_8.f_1.clone();
t_389 = Tstd_Tuple2_b7ab344a { f_0: t_387, f_1: t_388 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_389)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_390 = __f0.clone();
t_391 = v_8.f_0.clone();
t_392 = v_8.f_1.clone();
t_393 = Tstd_Tuple2_b7ab344a { f_0: t_391, f_1: t_392 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_393)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_394 = __f0.clone();
v_395 = __f1.clone();
t_396 = v_8.f_0.clone();
t_397 = v_8.f_1.clone();
t_398 = Tstd_Tuple2_b7ab344a { f_0: t_396, f_1: t_397 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_398)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_399 = __f0.clone();
t_400 = v_8.f_0.clone();
t_401 = v_8.f_1.clone();
t_402 = Tstd_Tuple2_b7ab344a { f_0: t_400, f_1: t_401 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_402)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_403 = __f0.clone();
t_404 = v_8.f_0.clone();
t_405 = v_8.f_1.clone();
t_406 = Tstd_Tuple2_b7ab344a { f_0: t_404, f_1: t_405 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_406)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_407 = __f0.clone();
v_408 = __f1.clone();
v_409 = __f2.clone();
t_410 = v_8.f_0.clone();
t_411 = v_8.f_1.clone();
t_412 = Tstd_Tuple2_b7ab344a { f_0: t_410, f_1: t_411 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_412)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_413 = __f0.clone();
v_414 = __f1.clone();
v_415 = __f2.clone();
v_416 = __f3.clone();
t_417 = v_8.f_0.clone();
t_418 = v_8.f_1.clone();
t_419 = Tstd_Tuple2_b7ab344a { f_0: t_417, f_1: t_418 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_419)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_420 = __f0.clone();
v_421 = __f1.clone();
v_422 = __f2.clone();
v_423 = __f3.clone();
v_424 = __f4.clone();
v_425 = __f5.clone();
t_426 = v_8.f_0.clone();
t_427 = v_8.f_1.clone();
t_428 = Tstd_Tuple2_b7ab344a { f_0: t_426, f_1: t_427 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_428)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_429 = __f0.clone();
v_430 = __f1.clone();
t_431 = v_8.f_0.clone();
t_432 = v_8.f_1.clone();
t_433 = Tstd_Tuple2_b7ab344a { f_0: t_431, f_1: t_432 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_433)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_434 = __f0.clone();
t_435 = v_8.f_0.clone();
t_436 = v_8.f_1.clone();
t_437 = Tstd_Tuple2_b7ab344a { f_0: t_435, f_1: t_436 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_437)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_438 = __f0.clone();
t_439 = v_8.f_0.clone();
t_440 = v_8.f_1.clone();
t_441 = Tstd_Tuple2_b7ab344a { f_0: t_439, f_1: t_440 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_441)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_442 = __f0.clone();
t_443 = v_8.f_0.clone();
t_444 = v_8.f_1.clone();
t_445 = Tstd_Tuple2_b7ab344a { f_0: t_443, f_1: t_444 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_445)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_446 = __f0.clone();
t_447 = v_8.f_0.clone();
t_448 = v_8.f_1.clone();
t_449 = Tstd_Tuple2_b7ab344a { f_0: t_447, f_1: t_448 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_449)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_450 = __f0.clone();
t_451 = v_8.f_0.clone();
t_452 = v_8.f_1.clone();
t_453 = Tstd_Tuple2_b7ab344a { f_0: t_451, f_1: t_452 };
r_454 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_453)) };
}
_ => {
__nm_trap();
}
}
}
r_456 = r_454;
}
__nm_Tstrata_types_Result_0f72eef0::C1(__f0) => {
v_455 = __f0.clone();
r_456 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_456;
t_5 = (t_5).wrapping_add(1u64);
}
x_457 = t_3;
{ let __nm_s = x_457;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0f72eef0::C0(__f0) => {
v_458 = __f0.clone();
t_459 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_460 = v_458.f_1.clone();
r_465 = Tstd_Tuple2_4e3a805f { f_0: t_459, f_1: t_460 };
}
__nm_Tstrata_types_Result_0f72eef0::C1(__f0) => {
v_461 = __f0.clone();
t_462 = v_461.f_0.clone();
t_463 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_462)) };
t_464 = v_461.f_1.clone();
r_465 = Tstd_Tuple2_4e3a805f { f_0: t_463, f_1: t_464 };
}
_ => {
__nm_trap();
}
}
}
return r_465;
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_153(mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_154: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_155: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_156: u8 = 0u8;
t_154 = a0.f_1.clone();
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_156 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_155 = __f0.clone();
r_156 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_156;
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_168(mut cp_169: Tstrata_types_LedgerUnit, mut cp_170: Tstd_Option_fa0a2375, mut cp_171: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_169, cp_170, cp_171);
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_190(mut cp_191: Tstrata_types_LedgerUnit, mut cp_192: Tstd_Option_fa0a2375, mut cp_193: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_194: u8 = 0u8;
t_194 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_191, cp_192, cp_193);
return ((t_194) ^ (1u8));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_217(mut cp_218: Tstrata_types_LedgerUnit, mut cp_219: Tstd_Option_fa0a2375, mut cp_220: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_218, cp_219, cp_220);
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_239(mut cp_240: Tstrata_types_LedgerUnit, mut cp_241: Tstd_Option_fa0a2375, mut cp_242: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_243: u8 = 0u8;
t_243 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_240, cp_241, cp_242);
return ((t_243) ^ (1u8));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_299(mut cp_300: Tstrata_types_LedgerOwner, mut cp_301: Tstrata_types_LedgerUnit, mut cp_302: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_303: u8 = 0u8;
t_303 = k_strata_kernel_ledger_is_account_limit_446384ee_u(a0, cp_300, cp_301, cp_302);
return ((t_303) ^ (1u8));
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut x_0: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_1: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_5: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_6: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_20: u8 = 0u8;
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_27: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_28: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_31: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_32: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_34: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_35: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_36: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_37: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_38: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_39: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_40: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_41: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_42: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_48: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_49: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_50: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_51: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_53: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_54: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_55: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_61: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_63: u8 = 0u8;
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut x_65: Arc<str> = Arc::<str>::from("");
let mut x_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_68: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_69: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_72: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_73: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_74: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_76: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_80: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_81: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_82: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_83: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_84: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_85: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_86: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_95: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_96: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_98: u8 = 0u8;
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut x_100: Arc<str> = Arc::<str>::from("");
let mut x_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_103: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_104: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_107: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_108: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_109: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_110: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_111: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_115: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_116: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_117: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_119: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_120: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_121: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_122: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_123: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut r_124: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_138: u8 = 0u8;
let mut v_139: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_140: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_141: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_142: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_143: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_144: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_145: Arc<str> = Arc::<str>::from("");
let mut v_146: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_147: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_154: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_158: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_160: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_161: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_164: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_165: Arc<str> = Arc::<str>::from("");
let mut v_166: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_167: Arc<str> = Arc::<str>::from("");
let mut v_168: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_169: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_170: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_171: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_172: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_173: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_174: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut x_175: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_176: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_178: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_179: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_180: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_182: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_184: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_186: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
x_0 = k_strata_kernel_ledger_check_limits_91c5303a_u(a0.clone(), a1.clone(), a2);
t_1 = x_0.f_0.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_2 = __f0.clone();
t_3 = x_0.f_1.clone();
t_4 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(t_3)) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.ledger.check_removals");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ed3f608f::C0(__f0) => {
v_10 = __f0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
v_17 = __f2.clone();
v_18 = __f3.clone();
v_19 = __f4.clone();
v_20 = __f5.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_27 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_30 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_31 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_32 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_34 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_35 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_36 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_37 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_38 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_39 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_40 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_41 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_42 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_43 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_48 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_49 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_50 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_51 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_52 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_53 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_54 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_55 = __f0.clone();
{ let __nm_s = v_55;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_56 = __f0.clone();
t_60 = { let __c0 = v_56.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_check_removals_83422f78_u_l_57(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_61 = a0.f_0.clone();
t_62 = k_strata_kernel_ledger_accounts_of_61d914fc(t_61);
x_63 = k_std_array_any_c42d920b_u(t_60, t_62);
t_64 = v_56.f_0.clone();
x_65 = __nm_cat(&*(Arc::<str>::from("ledger unit ")), &*(t_64));
x_66 = __nm_cat(&*(x_65.clone()), &*(Arc::<str>::from(" is named by an account and is not removed")));
t_67 = a0.f_1.clone();
t_68 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C4(v_56.clone())) };
t_69 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_68)) };
t_70 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_67, t_69);
if (t_70) != 0 {
if (x_63) != 0 {
t_71 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("ledger:in-use"), x_66.clone());
x_72 = { let mut __t = v_10; let __v = t_71; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
t_73 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C14) };
t_74 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_75 = Tstrata_types_DomainError { f_0: t_73, f_1: x_66, f_2: x_72.clone(), f_3: t_74 };
t_76 = Tstd_Tuple2_9d685bf5 { f_0: t_75, f_1: x_72 };
r_80 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_76)) };
} else {
t_77 = __nm_cat(&*(Arc::<str>::from("no account names ")), &*(x_65));
t_78 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:in-use"), t_77);
t_79 = { let mut __t = v_10; let __v = t_78; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
r_80 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(t_79)) };
}
r_85 = r_80;
} else {
t_81 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C4(v_56)) };
t_82 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_81)) };
t_83 = k_strata_kernel_rules_insufficient_f1fa08ec(t_82);
t_84 = Tstd_Tuple2_9d685bf5 { f_0: t_83, f_1: v_10 };
r_85 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_84)) };
}
r_124 = r_85;
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_86 = __f0.clone();
t_95 = { let __c0 = v_86.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_check_removals_83422f78_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_96 = a0.f_0.clone();
t_97 = k_strata_kernel_ledger_accounts_of_61d914fc(t_96);
x_98 = k_std_array_any_c42d920b_u(t_95, t_97);
t_99 = v_86.f_0.clone();
x_100 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_99));
x_101 = __nm_cat(&*(x_100.clone()), &*(Arc::<str>::from(" is named by an account and is not removed")));
t_102 = a0.f_1.clone();
t_103 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C5(v_86.clone())) };
t_104 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_103)) };
t_105 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_102, t_104);
if (t_105) != 0 {
if (x_98) != 0 {
t_106 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("ledger:in-use"), x_101.clone());
x_107 = { let mut __t = v_10; let __v = t_106; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
t_108 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C14) };
t_109 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_110 = Tstrata_types_DomainError { f_0: t_108, f_1: x_101, f_2: x_107.clone(), f_3: t_109 };
t_111 = Tstd_Tuple2_9d685bf5 { f_0: t_110, f_1: x_107 };
r_115 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_111)) };
} else {
t_112 = __nm_cat(&*(Arc::<str>::from("no account names ")), &*(x_100));
t_113 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:in-use"), t_112);
t_114 = { let mut __t = v_10; let __v = t_113; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
r_115 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(t_114)) };
}
r_120 = r_115;
} else {
t_116 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C5(v_86)) };
t_117 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_116)) };
t_118 = k_strata_kernel_rules_insufficient_f1fa08ec(t_117);
t_119 = Tstd_Tuple2_9d685bf5 { f_0: t_118, f_1: v_10 };
r_120 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_119)) };
}
r_124 = r_120;
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
r_124 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_172 = r_124;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_127 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_130 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_133 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_136 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_137 = __f0.clone();
v_138 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_139 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_140 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_141 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_142 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_143 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_144 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_145 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_146 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_147 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_150 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_151 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_155 = __f0.clone();
v_156 = __f1.clone();
v_157 = __f2.clone();
v_158 = __f3.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
v_161 = __f2.clone();
v_162 = __f3.clone();
v_163 = __f4.clone();
v_164 = __f5.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_167 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_168 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_169 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_170 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_171 = __f0.clone();
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_ed3f608f::C1(__f0) => {
v_173 = __f0.clone();
r_174 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_174;
t_7 = (t_7).wrapping_add(1u64);
}
x_175 = t_5;
{ let __nm_s = x_175;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ed3f608f::C0(__f0) => {
v_176 = __f0.clone();
t_177 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_182 = Tstd_Tuple2_4e3a805f { f_0: t_177, f_1: v_176 };
}
__nm_Tstrata_types_Result_ed3f608f::C1(__f0) => {
v_178 = __f0.clone();
t_179 = v_178.f_0.clone();
t_180 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_179)) };
t_181 = v_178.f_1.clone();
r_182 = Tstd_Tuple2_4e3a805f { f_0: t_180, f_1: t_181 };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_182;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_183 = __f0.clone();
t_184 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_183)) };
t_185 = x_0.f_1.clone();
r_186 = Tstd_Tuple2_4e3a805f { f_0: t_184, f_1: t_185 };
}
_ => {
__nm_trap();
}
}
}
return r_186;
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_l_57(mut cp_59: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_58: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
t_58 = a0.f_2.clone();
return k_strata_types_LedgerUnit_eq_f08e7539_u(t_58, cp_59);
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_l_87(mut cp_92: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_88: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_89: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_90: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_91: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_93: u8 = 0u8;
let mut r_94: u8 = 0u8;
t_88 = a0.f_1.clone();
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_89 = __f0.clone();
{ let __nm_s = v_89;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_90 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_91 = __f0.clone();
r_93 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_91, cp_92);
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
return r_94;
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

pub fn k_strata_kernel_ledger_is_account_limit_446384ee_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_4: u8 = 0u8;
let mut t_5: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_0, a2);
t_2 = a0.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(v_3, a1);
}
_ => {
__nm_trap();
}
}
}
t_5 = a0.f_6.clone();
t_6 = k_strata_kernel_ledger_scope_text_dc8db58d(t_5);
t_7 = __nm_seq(&*(t_6), &*(a3));
t_8 = ((r_4) & (t_7));
return ((t_1) & (t_8));
}

pub fn k_strata_kernel_ledger_is_ledger_change_bd215d0d(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_92 = 1u8;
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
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

pub fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_9d685bf5 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = __nm_cat(&*(Arc::<str>::from("no such limit of ledger unit ")), &*(t_0));
t_2 = Tstrata_types_Check { f_0: Arc::<str>::from("ledger:limit-exists"), f_1: 0u8, f_2: x_1.clone() };
x_3 = { let mut __t = a1; let __v = t_2; __nm_push("strata.kernel.ledger.no_such_limit", &mut __t, __v); __t };
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_5 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_6 = Tstrata_types_DomainError { f_0: t_4, f_1: x_1, f_2: x_3.clone(), f_3: t_5 };
return Tstd_Tuple2_9d685bf5 { f_0: t_6, f_1: x_3 };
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

pub fn k_strata_kernel_rules_describe_grant_4372d5a7(mut a0: Tstrata_types_Grant) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_0 = __f0.clone();
r_6 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(v_0));
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = v_1.f_0.clone();
{ let __nm_s = v_2;
match &*__nm_s.v {
__nm_Tstrata_types_ObjectAction::C0 => {
r_4 = Arc::<str>::from("read");
}
__nm_Tstrata_types_ObjectAction::C1 => {
r_4 = Arc::<str>::from("create");
}
__nm_Tstrata_types_ObjectAction::C2 => {
r_4 = Arc::<str>::from("update");
}
__nm_Tstrata_types_ObjectAction::C3 => {
r_4 = Arc::<str>::from("delete");
}
_ => {
__nm_trap();
}
}
}
t_5 = __nm_cat(&*(Arc::<str>::from(":")), &*(r_4));
r_6 = __nm_cat(&*(t_3), &*(t_5));
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_rules_describe_role_power_cffebf7f(mut a0: Tstrata_kernel_rules_RolePower) -> Arc<str> {
let mut v_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut v_1: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_2: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut v_3: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_4: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_rules_RolePower::C0(__f0) => {
v_0 = __f0.clone();
r_12 = k_strata_kernel_rules_describe_grant_4372d5a7(v_0);
}
__nm_Tstrata_kernel_rules_RolePower::C1(__f0, __f1, __f2, __f3) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
v_4 = __f3.clone();
x_5 = v_1.f_0.clone();
t_6 = k_strata_kernel_debug_types_Action_c1269c7d(v_2);
t_7 = k_strata_kernel_debug_types_Resource_2b5dfc2e(v_3);
t_8 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_7));
t_9 = __nm_cat(&*(t_6), &*(t_8));
t_10 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_9));
t_11 = __nm_cat(&*(x_5), &*(t_10));
r_12 = __nm_cat(&*(Arc::<str>::from("policy ")), &*(t_11));
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_rules_holds_policy_power_6059967a_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource, mut a4: Tstd_Option_28e54c83) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_6: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_8: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_9: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_10: u8 = 0u8;
let mut v_11: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_35: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut r_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_1, x_0.clone(), t_2);
if (t_3) != 0 {
r_38 = 1u8;
} else {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_bdfa7315::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0.clone(), a1);
t_9 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_4, v_6)) };
r_10 = k_std_set_has_81408bc7_u(t_7, t_8, t_9);
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Resource::C1 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_11 = __f0.clone();
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_12) != 0 {
r_37 = 1u8;
} else {
t_13 = a0.f_5.clone();
t_34 = { let __c0 = x_0; let __c1 = a2; let __c2 = a3; let __c3 = a4; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_holds_policy_power_6059967a_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_35 = t_13.f_6.clone();
t_36 = k_std_map_values_8f64977d(t_35);
r_37 = k_std_array_any_44989b9c_u(t_34, t_36);
}
r_38 = r_37;
}
return r_38;
}

pub fn k_strata_kernel_rules_holds_policy_power_6059967a_u_l_14(mut cp_16: Tstd_Set_a4e5261e, mut cp_21: Tstrata_types_Action, mut cp_24: Tstrata_types_Resource, mut cp_30: Tstd_Option_28e54c83, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_20: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_29: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_17 = a0.f_1.clone();
t_18 = k_std_set_has_4580e789_u(t_15, cp_16, t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_20 = a0.f_3.clone();
t_22 = k_std_set_has_996aac9e_u(t_19, t_20, cp_21);
t_23 = a0.f_2.clone();
t_25 = k_strata_kernel_rules_resource_covers_f6c63b48_u(t_23, cp_24);
t_26 = a0.f_4.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_29 = a0.f_4.clone();
r_31 = k_std_Option_eq_bcc6a724_u(t_28, t_29, cp_30);
}
_ => {
__nm_trap();
}
}
}
t_32 = ((t_25) & (r_31));
t_33 = ((t_22) & (t_32));
return ((t_18) & (t_33));
}

pub fn k_strata_kernel_rules_holds_power_ba340abd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return k_strata_kernel_rules_holds_policy_power_6059967a_u(a0, a1, a2, a3, t_0);
}

pub fn k_strata_kernel_rules_holds_role_power_b4350241_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_rules_RolePower) -> u8 {
let mut v_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_3: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_6: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_7: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut r_8: u8 = 0u8;
let mut v_9: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_10: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut v_11: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_13: u8 = 0u8;
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_kernel_rules_RolePower::C0(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = v_0;
match &*__nm_s.v {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_1)) };
t_3 = k_std_set_singleton_448112f6(t_2);
r_8 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_3);
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_6 = k_strata_kernel_schema_ObjectAction_action_977fa07f(v_5);
t_7 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_4)) };
r_8 = k_strata_kernel_rules_holds_power_ba340abd_u(a0, a1, t_6, t_7);
}
_ => {
__nm_trap();
}
}
}
r_13 = r_8;
}
__nm_Tstrata_kernel_rules_RolePower::C1(__f0, __f1, __f2, __f3) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
r_13 = k_strata_kernel_rules_holds_policy_power_6059967a_u(a0, a1, v_10, v_11, v_12);
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_RoleId) -> Tstrata_types_Check {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut r_8: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_11: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut x_12: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<str>>);
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Big = Big::default();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_51: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: u8 = 0u8;
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut r_68: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_69: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_70: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
t_0 = a2.f_0.clone();
x_1 = __nm_cat(&*(Arc::<str>::from("permission:confer:")), &*(t_0));
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_2);
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a1);
t_6 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_7 = k_std_set_has_4580e789_u(t_4, t_5, t_6);
if (t_7) != 0 {
r_8 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_1, Arc::<str>::from("an owner confers owner"));
} else {
r_8 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_1, Arc::<str>::from("only an owner confers the owner role"));
}
r_70 = r_8;
} else {
t_9 = a0.f_5.clone();
x_10 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(t_9, a2.clone());
t_11 = k_strata_kernel_rules_missing_policy_power_4c70fa41_u(a0.clone(), a1.clone(), a2.clone());
x_12 = k_strata_kernel_rules_missing_grants_892c1137_u(a0, a1, x_10.clone());
t_13 = k_std_set_size_39a57594(x_10.clone());
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
t_16 = t_11.f_0.clone();
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
t_19 = ((t_15) & (t_18));
if (t_19) != 0 {
t_20 = a2.f_0.clone();
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" grants no permission")));
t_22 = __nm_cat(&*(Arc::<str>::from("role ")), &*(t_21));
r_69 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_1, t_22);
} else {
t_23 = k_std_set_size_39a57594(x_12.clone());
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
t_26 = t_11.f_1.clone();
t_27 = __nm_bofu((((t_26.len() as u64)) as u128));
t_28 = Big::S(0i64);
t_29 = __nm_beq(t_27, t_28);
t_30 = ((t_25) & (t_29));
if (t_30) != 0 {
t_31 = a2.f_0.clone();
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" grants")));
t_33 = __nm_cat(&*(Arc::<str>::from("holds every permission that role ")), &*(t_32));
r_68 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_1, t_33);
} else {
t_34 = k_std_set_elements_900ebbb8(x_12);
t_36 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<str> { k_strata_kernel_rules_may_confer_3bddaea8_u_l_35(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<str>>) };
t_37 = Arc::new(Vec::<Arc<str>>::new());
t_38 = 0u64;
t_39 = (t_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.rules.may_confer");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
{ let __v = (&*(t_36.clone()))(t_34[__nm_ix(t_38)].clone()); __nm_push("strata.kernel.rules.may_confer", &mut t_37, __v); }
t_38 = (t_38).wrapping_add(1u64);
}
t_41 = t_11.f_1.clone();
x_42 = k_std_array_concat_2da9cacc_u(t_37, t_41);
t_43 = __nm_bofu((((x_42.len() as u64)) as u128));
t_44 = __nm_bdec(t_43);
t_45 = k_std_set_size_39a57594(x_10);
t_46 = t_11.f_0.clone();
t_47 = __nm_badd(t_45, t_46);
t_48 = __nm_bdec(t_47);
t_49 = a2.f_0.clone();
t_50 = Tstd_Tuple2_18786e56 { f_0: 1u8, f_1: Arc::<str>::from("") };
t_51 = t_50;
t_53 = 0u64;
t_54 = (x_42.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.rules.may_confer");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = x_42[__nm_ix(t_53)].clone();
t_56 = t_51.f_0.clone();
if (t_56) != 0 {
r_59 = t_52;
} else {
t_57 = t_51.f_1.clone();
t_58 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_52));
r_59 = __nm_cat(&*(t_57), &*(t_58));
}
t_51 = Tstd_Tuple2_18786e56 { f_0: 0u8, f_1: r_59 };
t_53 = (t_53).wrapping_add(1u64);
}
t_60 = t_51.f_1.clone();
t_61 = __nm_cat(&*(Arc::<str>::from(" grants: ")), &*(t_60));
t_62 = __nm_cat(&*(t_49), &*(t_61));
t_63 = __nm_cat(&*(Arc::<str>::from(" permissions that role ")), &*(t_62));
t_64 = __nm_cat(&*(t_48), &*(t_63));
t_65 = __nm_cat(&*(Arc::<str>::from(" of the ")), &*(t_64));
t_66 = __nm_cat(&*(t_44), &*(t_65));
t_67 = __nm_cat(&*(Arc::<str>::from("lacks ")), &*(t_66));
r_68 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_1, t_67);
}
r_69 = r_68;
}
r_70 = r_69;
}
return r_70;
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_l_35(mut a0: Tstrata_types_Grant) -> Arc<str> {
return k_strata_kernel_rules_describe_grant_4372d5a7(a0);
}

pub fn k_strata_kernel_rules_missing_grants_892c1137_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_1aa56dfa) -> Tstd_Set_1aa56dfa {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_6: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_1, x_0, t_2);
if (t_3) != 0 {
r_6 = k_std_set_empty_8023d987();
} else {
t_4 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a1);
r_6 = k_std_set_diff_3a92a483_u(t_4, a2, t_5);
}
return r_6;
}

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_RoleId) -> Tstd_Tuple2_a25700ba {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut x_2: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut x_7: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut t_11: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut t_12: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut t_19: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut x_25: Big = Big::default();
let mut t_26: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_27: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_42: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = t_0.f_6.clone();
x_2 = k_std_map_values_8f64977d(t_1);
t_6 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_missing_policy_power_4c70fa41_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
x_7 = k_std_array_filter_9aff1004_u(t_6, x_2);
t_8 = Big::S(0i64);
t_9 = Arc::new(Vec::<Arc<str>>::new());
t_10 = Tstd_Tuple2_a25700ba { f_0: t_8, f_1: t_9 };
t_11 = t_10;
t_13 = 0u64;
t_14 = (x_7.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.rules.missing_policy_powers");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = x_7[__nm_ix(t_13)].clone();
t_16 = t_12.f_3.clone();
x_17 = k_std_set_elements_39aac489(t_16);
t_18 = t_11;
t_20 = 0u64;
t_21 = (x_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.rules.missing_policy_powers");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = x_17[__nm_ix(t_20)].clone();
t_23 = t_18.f_0.clone();
t_24 = Big::S(1i64);
x_25 = __nm_badd(t_23, t_24);
t_26 = t_12.f_2.clone();
t_27 = t_12.f_4.clone();
t_28 = k_strata_kernel_rules_holds_policy_power_6059967a_u(a0.clone(), a1.clone(), t_19.clone(), t_26, t_27);
if (t_28) != 0 {
t_29 = t_18.f_1.clone();
r_42 = Tstd_Tuple2_a25700ba { f_0: x_25, f_1: t_29 };
} else {
t_30 = t_18.f_1.clone();
t_31 = t_12.f_0.clone();
t_32 = t_31.f_0.clone();
t_33 = k_strata_kernel_debug_types_Action_c1269c7d(t_19);
t_34 = t_12.f_2.clone();
t_35 = k_strata_kernel_debug_types_Resource_2b5dfc2e(t_34);
t_36 = __nm_cat(&*(Arc::<str>::from(" on ")), &*(t_35));
t_37 = __nm_cat(&*(t_33), &*(t_36));
t_38 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_37));
t_39 = __nm_cat(&*(t_32), &*(t_38));
t_40 = __nm_cat(&*(Arc::<str>::from("policy ")), &*(t_39));
t_41 = { let mut __t = t_30; let __v = t_40; __nm_push("strata.kernel.rules.missing_policy_powers", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_a25700ba { f_0: x_25, f_1: t_41 };
}
t_18 = r_42;
t_20 = (t_20).wrapping_add(1u64);
}
t_11 = t_18;
t_13 = (t_13).wrapping_add(1u64);
}
return t_11;
}

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_l_3(mut cp_5: Tstrata_types_RoleId, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
t_4 = a0.f_1.clone();
return k_strata_types_RoleId_eq_72a603d0_u(t_4, cp_5);
}

pub fn k_strata_kernel_rules_powers_added_d2e25d20_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Arc<Vec<Tstd_Tuple2_4313eb96>> {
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
let mut t_19: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut x_23: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_24: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_kernel_rules_RolePower = Tstrata_kernel_rules_RolePower::__nm_zero();
let mut t_40: Tstd_Tuple2_4313eb96 = Tstd_Tuple2_4313eb96::__nm_zero();
let mut r_41: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_45: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_46: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut x_47: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_Action) -> u8> = (Arc::new(|_p0: Tstrata_types_Action| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> u8>);
let mut t_68: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut x_70: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_77: Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Tuple2_4313eb96> = (Arc::new(|_p0: Tstrata_types_Action| -> Tstd_Tuple2_4313eb96 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Tuple2_4313eb96>);
let mut t_78: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut v_82: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_83: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_84: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_85: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_86: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_87: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_88: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_89: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_90: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_91: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_92: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_93: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_94: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_99: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_100: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_101: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_102: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_103: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_104: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_105: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_106: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_110: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_111: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_113: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_114: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_115: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: u8 = 0u8;
let mut v_121: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_122: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_123: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_124: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_125: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_126: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_127: Arc<str> = Arc::<str>::from("");
let mut v_128: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_129: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_138: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_143: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_146: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_147: Arc<str> = Arc::<str>::from("");
let mut v_148: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_149: Arc<str> = Arc::<str>::from("");
let mut v_150: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_151: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_152: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_153: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_154: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_20 = a0.f_2.clone();
t_21 = k_std_map_has_17017063_u(t_19, t_20, v_17.clone());
t_22 = ((t_21) ^ (1u8));
if (t_22) != 0 {
r_42 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
} else {
x_23 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0, v_17.clone());
t_24 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
t_25 = t_24;
t_27 = 0u64;
t_28 = (v_18.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.rules.powers_added");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = v_18[__nm_ix(t_27)].clone();
t_30 = k_strata_kernel_schema_Permission_grants_2675fc16(t_26);
t_31 = t_25;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.rules.powers_added");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_37 = k_std_set_has_81408bc7_u(t_36, x_23.clone(), t_32.clone());
t_38 = ((t_37) ^ (1u8));
if (t_38) != 0 {
t_39 = Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C0(t_32)) };
t_40 = Tstd_Tuple2_4313eb96 { f_0: v_17.clone(), f_1: t_39 };
r_41 = { let mut __t = t_31; let __v = t_40; __nm_push("strata.kernel.rules.powers_added", &mut __t, __v); __t };
} else {
r_41 = t_31;
}
t_31 = r_41;
t_33 = (t_33).wrapping_add(1u64);
}
t_25 = t_31;
t_27 = (t_27).wrapping_add(1u64);
}
r_42 = t_25;
}
r_154 = r_42;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_43 = __f0.clone();
t_44 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_45 = a0.f_6.clone();
t_46 = v_43.f_0.clone();
x_47 = k_std_map_get_6d22c7d4_u(t_44, t_45, t_46);
t_67 = { let __c0 = x_47; let __c1 = v_43.f_1.clone(); let __c2 = v_43.f_2.clone(); let __c3 = v_43.f_4.clone(); (Arc::new(move |_a0: Tstrata_types_Action| -> u8 { k_strata_kernel_rules_powers_added_d2e25d20_u_l_48(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> u8>) };
t_68 = v_43.f_3.clone();
t_69 = k_std_set_elements_39aac489(t_68);
x_70 = k_std_array_filter_2c14c909_u(t_67, t_69);
t_77 = { let __c0 = v_43.f_1.clone(); let __c1 = v_43.f_0.clone(); let __c2 = v_43.f_2.clone(); let __c3 = v_43.f_4.clone(); (Arc::new(move |_a0: Tstrata_types_Action| -> Tstd_Tuple2_4313eb96 { k_strata_kernel_rules_powers_added_d2e25d20_u_l_71(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Tuple2_4313eb96>) };
t_78 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
t_79 = 0u64;
t_80 = (x_70.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.rules.powers_added");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
{ let __v = (&*(t_77.clone()))(x_70[__nm_ix(t_79)].clone()); __nm_push("strata.kernel.rules.powers_added", &mut t_78, __v); }
t_79 = (t_79).wrapping_add(1u64);
}
r_154 = t_78;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_82 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_83 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_84 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_85 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_86 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_87 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_88 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_89 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_90 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_91 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_92 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_93 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_94 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_99 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_100 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_101 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_102 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_103 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_104 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_105 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_106 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_109 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_112 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_115 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_118 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_121 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_122 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_123 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_124 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_125 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_126 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_127 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_128 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_129 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_132 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_133 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_137 = __f0.clone();
v_138 = __f1.clone();
v_139 = __f2.clone();
v_140 = __f3.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
v_143 = __f2.clone();
v_144 = __f3.clone();
v_145 = __f4.clone();
v_146 = __f5.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_149 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_150 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_151 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_152 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_153 = __f0.clone();
r_154 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}
_ => {
__nm_trap();
}
}
}
return r_154;
}

pub fn k_strata_kernel_rules_powers_added_d2e25d20_u_l_48(mut cp_49: Tstd_Option_827ff9e5, mut cp_52: Tstrata_types_RoleId, mut cp_55: Tstrata_types_Resource, mut cp_59: Tstd_Option_28e54c83, mut a0: Tstrata_types_Action) -> u8 {
let mut v_50: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_51: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_58: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_62: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut r_66: u8 = 0u8;
{ let __nm_s = cp_49;
match &*__nm_s.v {
__nm_Tstd_Option_827ff9e5::C0 => {
r_66 = 0u8;
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_50 = __f0.clone();
t_51 = v_50.f_1.clone();
t_53 = k_strata_types_RoleId_eq_72a603d0_u(t_51, cp_52);
t_54 = v_50.f_2.clone();
t_56 = k_strata_types_Resource_eq_ea274497_u(t_54, cp_55);
t_57 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_58 = v_50.f_4.clone();
t_60 = k_std_Option_eq_bcc6a724_u(t_57, t_58, cp_59);
t_61 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_62 = v_50.f_3.clone();
t_63 = k_std_set_has_996aac9e_u(t_61, t_62, a0);
t_64 = ((t_60) & (t_63));
t_65 = ((t_56) & (t_64));
r_66 = ((t_53) & (t_65));
}
_ => {
__nm_trap();
}
}
}
return ((r_66) ^ (1u8));
}

pub fn k_strata_kernel_rules_powers_added_d2e25d20_u_l_71(mut cp_72: Tstrata_types_RoleId, mut cp_73: Tstrata_types_PolicyId, mut cp_74: Tstrata_types_Resource, mut cp_75: Tstd_Option_28e54c83, mut a0: Tstrata_types_Action) -> Tstd_Tuple2_4313eb96 {
let mut t_76: Tstrata_kernel_rules_RolePower = Tstrata_kernel_rules_RolePower::__nm_zero();
t_76 = Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C1(cp_73, a0, cp_74, cp_75)) };
return Tstd_Tuple2_4313eb96 { f_0: cp_72, f_1: t_76 };
}

pub fn k_strata_kernel_rules_resource_covers_f6c63b48_u(mut a0: Tstrata_types_Resource, mut a1: Tstrata_types_Resource) -> u8 {
let mut t_0: u8 = 0u8;
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_4: u8 = 0u8;
let mut v_5: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = k_strata_types_Resource_eq_ea274497_u(a0.clone(), a1.clone());
if (t_0) != 0 {
r_7 = 1u8;
} else {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_2 = __f0.clone();
r_4 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_4 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_4;
}
__nm_Tstrata_types_Resource::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
return r_7;
}

pub fn k_strata_kernel_schema_ObjectAction_action_977fa07f(mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Action {
let mut r_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ObjectAction::C0 => {
r_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}
__nm_Tstrata_types_ObjectAction::C1 => {
r_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}
__nm_Tstrata_types_ObjectAction::C2 => {
r_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}
__nm_Tstrata_types_ObjectAction::C3 => {
r_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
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

pub fn k_strata_kernel_settings_is_setting_change_2af0567c(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_92 = 1u8;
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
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

pub fn k_strata_kernel_transition_effective_owner_2b882dbe_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_3: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_10: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_16: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_22: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_23: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_24: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_25: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_31: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_34: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_0 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_1 = k_std_map_keys_3a6562bb(a0.clone());
t_2 = k_std_set_empty_f826041f();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.effective_owners");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_3 = k_std_set_insert_76d61f50_u(t_8, t_3, t_4);
t_5 = (t_5).wrapping_add(1u64);
}
t_9 = t_3;
t_11 = 0u64;
t_12 = (t_0.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.transition.effective_owners");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_0[__nm_ix(t_11)].clone();
t_14 = t_10.f_2.clone();
t_15 = k_std_set_elements_46e3272e(t_14);
t_16 = t_9;
t_18 = 0u64;
t_19 = (t_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.transition.effective_owners");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_15[__nm_ix(t_18)].clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_16 = k_std_set_insert_76d61f50_u(t_21, t_16, t_17);
t_18 = (t_18).wrapping_add(1u64);
}
t_9 = t_16;
t_11 = (t_11).wrapping_add(1u64);
}
t_22 = k_std_set_elements_46e3272e(t_9);
t_23 = k_std_set_empty_f826041f();
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.transition.effective_owners");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0.clone(), a1.clone(), t_25.clone());
t_31 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_32 = k_std_set_has_4580e789_u(t_29, t_30, t_31);
if (t_32) != 0 {
t_33 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_34 = k_std_set_insert_76d61f50_u(t_33, t_24, t_25);
} else {
r_34 = t_24;
}
t_24 = r_34;
t_26 = (t_26).wrapping_add(1u64);
}
return t_24;
}

pub fn k_strata_kernel_transition_require_capabil_46260479_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<str>) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_4: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_5: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_6: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_13: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_24: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_25: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = t_1.f_1.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_4 = k_std_set_empty_8023d987();
t_5 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a1.clone())) };
t_6 = k_std_set_insert_1ab7fcf5_u(t_3, t_4, t_5);
t_7 = k_strata_kernel_rules_holds_any_eacfda35_u(t_0, t_2, t_6);
if (t_7) != 0 {
t_8 = a0.f_6.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(a1.clone()));
t_10 = __nm_cat(&*(Arc::<str>::from("holds ")), &*(a1));
t_11 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_9, t_10);
t_12 = { let mut __t = t_8; let __v = t_11; __nm_push("strata.kernel.transition.require_capability", &mut __t, __v); __t };
x_13 = Tstrata_kernel_transition_Draft { f_6: t_12, ..a0 };
t_14 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_25 = Tstd_Tuple2_3701589a { f_0: t_14, f_1: x_13 };
} else {
t_15 = a0.f_6.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(a1.clone()));
t_17 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(a1.clone()));
t_18 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_16, t_17);
t_19 = { let mut __t = t_15; let __v = t_18; __nm_push("strata.kernel.transition.require_capability", &mut __t, __v); __t };
x_20 = Tstrata_kernel_transition_Draft { f_6: t_19, ..a0 };
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_22 = __nm_cat(&*(Arc::<str>::from("the change needs the capability ")), &*(a1));
t_23 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_20.clone(), t_21, t_22);
t_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_23)) };
r_25 = Tstd_Tuple2_3701589a { f_0: t_24, f_1: x_20 };
}
return r_25;
}

pub fn k_strata_kernel_transition_require_conferr_c2af8fb6_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<Vec<Tstrata_types_RoleId>>) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_1: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_2: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_3: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_8: u8 = 0u8;
let mut t_9: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_12: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_13: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_14: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_15: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_18: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_29: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_31: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_32: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_33: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_1 = Tstd_Tuple2_3701589a { f_0: t_0, f_1: a0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.transition.require_conferrable");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_2.f_1.clone();
t_10 = t_9.f_0.clone();
t_11 = t_2.f_1.clone();
t_12 = t_11.f_1.clone();
t_13 = t_12.f_1.clone();
x_14 = k_strata_kernel_rules_may_confer_3bddaea8_u(t_10, t_13, t_3.clone());
t_15 = t_2.f_1.clone();
t_16 = t_15.f_6.clone();
t_17 = { let mut __t = t_16; let __v = x_14.clone(); __nm_push("strata.kernel.transition.require_conferrable", &mut __t, __v); __t };
x_18 = Tstrata_kernel_transition_Draft { f_6: t_17, ..t_15 };
t_19 = x_14.f_1.clone();
if (t_19) != 0 {
t_20 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_29 = Tstd_Tuple2_3701589a { f_0: t_20, f_1: x_18 };
} else {
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_22 = t_3.f_0.clone();
t_23 = __nm_cat(&*(Arc::<str>::from("may not confer role ")), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(": ")));
t_25 = x_14.f_2.clone();
t_26 = __nm_cat(&*(t_24), &*(t_25));
t_27 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_18.clone(), t_21, t_26);
t_28 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_27)) };
r_29 = Tstd_Tuple2_3701589a { f_0: t_28, f_1: x_18 };
}
r_33 = r_29;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_30)) };
t_32 = t_2.f_1.clone();
r_33 = Tstd_Tuple2_3701589a { f_0: t_31, f_1: t_32 };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_33;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Tuple2_3701589a {
let mut t_94: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_95: u8 = 0u8;
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_98: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_99: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_100: u8 = 0u8;
let mut t_102: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_103: u8 = 0u8;
let mut t_104: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_107: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_108: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_109: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_110: u8 = 0u8;
let mut t_112: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_113: u8 = 0u8;
let mut t_114: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_117: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_118: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_119: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_120: u8 = 0u8;
let mut t_122: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_123: u8 = 0u8;
let mut t_124: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_127: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_128: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_129: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_130: u8 = 0u8;
let mut t_132: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_133: u8 = 0u8;
let mut t_134: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_137: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_138: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_139: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_140: u8 = 0u8;
let mut t_142: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_143: u8 = 0u8;
let mut t_144: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_147: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_148: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_149: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_150: u8 = 0u8;
let mut t_151: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_152: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_153: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_154: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_155: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_156: u64 = 0u64;
let mut t_157: u64 = 0u64;
let mut t_159: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_160: u8 = 0u8;
let mut v_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_164: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_167: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_168: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_171: Arc<str> = Arc::<str>::from("");
let mut v_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_173: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_174: u8 = 0u8;
let mut t_175: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_176: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_179: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_180: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_181: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_182: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_183: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_184: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_185: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_186: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_187: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_188: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_189: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_190: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_191: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_192: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_193: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_194: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_195: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_196: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_197: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_198: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_199: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_200: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_201: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_202: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_203: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_204: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_205: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_206: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_207: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_208: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_209: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_210: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_211: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_212: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_213: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_214: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_215: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_216: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_217: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_218: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_219: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_220: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_221: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_222: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_223: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_224: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_225: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_226: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_227: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_228: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_229: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_230: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut v_231: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_232: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_233: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_234: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_235: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_236: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_237: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_238: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_239: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_240: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_241: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_242: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_244: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_245: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_246: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_247: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_248: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_249: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_250: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_251: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_252: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_253: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_254: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_255: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_256: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_257: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_258: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_259: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_260: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_261: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_262: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_263: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_264: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_265: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_266: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_267: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_268: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_269: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_270: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_271: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_272: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_273: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_274: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_275: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_276: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_277: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_279: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_280: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_281: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_282: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_283: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_284: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_285: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_286: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_287: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_288: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_289: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_290: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_291: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_292: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_293: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_294: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_295: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_296: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_297: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_298: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_299: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_300: u8 = 0u8;
let mut t_301: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_302: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_303: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_304: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_305: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_306: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_307: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_308: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_309: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_310: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_311: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_312: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_313: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_314: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_315: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_316: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_317: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_318: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_319: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_320: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_323: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_324: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_325: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_326: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_327: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_328: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_329: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_330: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_331: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_332: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_333: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_334: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_335: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_336: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_337: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_338: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_339: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_340: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_341: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_342: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_343: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_344: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_345: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_346: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_347: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_348: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_349: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_350: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_351: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_352: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_353: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_354: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_355: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_356: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_357: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_358: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_359: Arc<str> = Arc::<str>::from("");
let mut v_360: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_361: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_362: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_365: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_366: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_367: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_368: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_369: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_370: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_371: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_372: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_373: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_374: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_375: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_376: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_377: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_378: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_379: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_380: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_381: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_382: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_383: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_384: u8 = 0u8;
let mut t_385: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_386: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_387: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_388: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_389: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_390: u64 = 0u64;
let mut t_391: u64 = 0u64;
let mut t_393: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_394: u8 = 0u8;
let mut t_395: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_396: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_397: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_398: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_399: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_400: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_401: u8 = 0u8;
let mut t_402: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_403: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_404: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_405: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_406: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_407: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_408: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_409: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_410: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_411: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_412: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_413: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_414: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_415: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_416: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_417: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_418: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_419: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_420: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_421: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_422: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_423: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_424: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_425: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_426: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_427: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_428: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_429: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_430: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_431: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_432: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_433: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_434: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_435: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_94 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_95 = k_std_array_any_fdb59c1b_u(t_94, a1.clone());
if (t_95) != 0 {
t_96 = k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(0u8);
r_98 = k_strata_kernel_transition_require_capabil_46260479_u(a0, t_96);
} else {
t_97 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_98 = Tstd_Tuple2_3701589a { f_0: t_97, f_1: a0 };
}
t_99 = r_98.f_0.clone();
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_100 = __f0.clone();
t_102 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_101(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_103 = k_std_array_any_fdb59c1b_u(t_102, a1.clone());
if (t_103) != 0 {
t_104 = r_98.f_1.clone();
t_105 = k_strata_kernel_settings_SETTING_DEFINE_338b7429(0u8);
r_108 = k_strata_kernel_transition_require_capabil_46260479_u(t_104, t_105);
} else {
t_106 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_107 = r_98.f_1.clone();
r_108 = Tstd_Tuple2_3701589a { f_0: t_106, f_1: t_107 };
}
t_109 = r_108.f_0.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_110 = __f0.clone();
t_112 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_111(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_113 = k_std_array_any_fdb59c1b_u(t_112, a1.clone());
if (t_113) != 0 {
t_114 = r_108.f_1.clone();
t_115 = k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(0u8);
r_118 = k_strata_kernel_transition_require_capabil_46260479_u(t_114, t_115);
} else {
t_116 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_117 = r_108.f_1.clone();
r_118 = Tstd_Tuple2_3701589a { f_0: t_116, f_1: t_117 };
}
t_119 = r_118.f_0.clone();
{ let __nm_s = t_119;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_120 = __f0.clone();
t_122 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_121(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_123 = k_std_array_any_fdb59c1b_u(t_122, a1.clone());
if (t_123) != 0 {
t_124 = r_118.f_1.clone();
t_125 = k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5(0u8);
r_128 = k_strata_kernel_transition_require_capabil_46260479_u(t_124, t_125);
} else {
t_126 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_127 = r_118.f_1.clone();
r_128 = Tstd_Tuple2_3701589a { f_0: t_126, f_1: t_127 };
}
t_129 = r_128.f_0.clone();
{ let __nm_s = t_129;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_130 = __f0.clone();
t_132 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_131(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_133 = k_std_array_any_fdb59c1b_u(t_132, a1.clone());
if (t_133) != 0 {
t_134 = r_128.f_1.clone();
t_135 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
r_138 = k_strata_kernel_transition_require_capabil_46260479_u(t_134, t_135);
} else {
t_136 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_137 = r_128.f_1.clone();
r_138 = Tstd_Tuple2_3701589a { f_0: t_136, f_1: t_137 };
}
t_139 = r_138.f_0.clone();
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_140 = __f0.clone();
t_142 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_141(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_143 = k_std_array_any_fdb59c1b_u(t_142, a1.clone());
if (t_143) != 0 {
t_144 = r_138.f_1.clone();
t_145 = k_strata_kernel_products_BUNDLE_INSTALL_83de7545(0u8);
r_148 = k_strata_kernel_transition_require_capabil_46260479_u(t_144, t_145);
} else {
t_146 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_147 = r_138.f_1.clone();
r_148 = Tstd_Tuple2_3701589a { f_0: t_146, f_1: t_147 };
}
t_149 = r_148.f_0.clone();
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_150 = __f0.clone();
t_151 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_152 = r_148.f_1.clone();
t_153 = Tstd_Tuple2_3701589a { f_0: t_151, f_1: t_152 };
t_154 = t_153;
t_156 = 0u64;
t_157 = (a1.len() as u64);
'l_L_158: loop {
__nm_tick("strata.kernel.transition.require_definition_authority");
if ((((t_156) >= (t_157)) as u8)) != 0 {
break 'l_L_158;
} else {
}
t_155 = a1[__nm_ix(t_156)].clone();
t_159 = t_154.f_0.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_160 = __f0.clone();
{ let __nm_s = t_155;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_161 = __f0.clone();
v_162 = __f1.clone();
t_163 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_164 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_163, f_1: t_164 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
t_167 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_168 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_167, f_1: t_168 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_169 = __f0.clone();
v_170 = __f1.clone();
v_171 = __f2.clone();
v_172 = __f3.clone();
v_173 = __f4.clone();
v_174 = __f5.clone();
t_175 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_176 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_175, f_1: t_176 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
t_179 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_180 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_179, f_1: t_180 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_181 = __f0.clone();
v_182 = __f1.clone();
t_183 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_184 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_183, f_1: t_184 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_185 = __f0.clone();
v_186 = __f1.clone();
t_187 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_188 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_187, f_1: t_188 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_189 = __f0.clone();
t_190 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_191 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_190, f_1: t_191 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_192 = __f0.clone();
v_193 = __f1.clone();
t_194 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_195 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_194, f_1: t_195 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_196 = __f0.clone();
t_197 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_198 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_197, f_1: t_198 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_199 = __f0.clone();
t_200 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_201 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_200, f_1: t_201 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_202 = __f0.clone();
t_203 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_204 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_203, f_1: t_204 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_205 = __f0.clone();
t_206 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_207 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_206, f_1: t_207 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_208 = __f0.clone();
t_209 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_210 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_209, f_1: t_210 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_211 = __f0.clone();
t_212 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_213 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_212, f_1: t_213 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_214 = __f0.clone();
t_215 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_216 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_215, f_1: t_216 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_217 = __f0.clone();
t_218 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_219 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_218, f_1: t_219 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_220 = __f0.clone();
t_221 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_222 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_221, f_1: t_222 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_223 = __f0.clone();
t_224 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_225 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_224, f_1: t_225 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_226 = __f0.clone();
t_227 = t_154.f_1.clone();
t_228 = v_226.f_2.clone();
t_229 = t_228.f_0.clone();
t_230 = k_std_set_elements_7ed4fff1(t_229);
r_378 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_227, t_230);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_231 = __f0.clone();
t_232 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_233 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_232, f_1: t_233 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_234 = __f0.clone();
t_235 = t_154.f_1.clone();
r_378 = k_strata_kernel_transition_require_operati_3c25290c_u(t_235, v_234);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_236 = __f0.clone();
t_237 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_238 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_237, f_1: t_238 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_239 = __f0.clone();
v_240 = __f1.clone();
t_241 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_242 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_241, f_1: t_242 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_243 = __f0.clone();
v_244 = __f1.clone();
t_245 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_246 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_245, f_1: t_246 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_247 = __f0.clone();
t_248 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_249 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_248, f_1: t_249 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_250 = __f0.clone();
t_251 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_252 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_251, f_1: t_252 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_253 = __f0.clone();
t_254 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_255 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_254, f_1: t_255 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_256 = __f0.clone();
t_257 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_258 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_257, f_1: t_258 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_259 = __f0.clone();
t_260 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_261 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_260, f_1: t_261 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_262 = __f0.clone();
t_263 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_264 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_263, f_1: t_264 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_265 = __f0.clone();
t_266 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_267 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_266, f_1: t_267 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_268 = __f0.clone();
t_269 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_270 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_269, f_1: t_270 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_271 = __f0.clone();
v_272 = __f1.clone();
t_273 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_274 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_273, f_1: t_274 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_275 = __f0.clone();
t_276 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_277 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_276, f_1: t_277 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_278 = __f0.clone();
v_279 = __f1.clone();
t_280 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_281 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_280, f_1: t_281 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_282 = __f0.clone();
t_283 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_284 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_283, f_1: t_284 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_285 = __f0.clone();
v_286 = __f1.clone();
t_287 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_288 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_287, f_1: t_288 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_289 = __f0.clone();
t_290 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_291 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_290, f_1: t_291 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_292 = __f0.clone();
v_293 = __f1.clone();
t_294 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_295 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_294, f_1: t_295 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_296 = __f0.clone();
t_297 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_298 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_297, f_1: t_298 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_299 = __f0.clone();
v_300 = __f1.clone();
t_301 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_302 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_301, f_1: t_302 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_303 = __f0.clone();
t_304 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_305 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_304, f_1: t_305 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_306 = __f0.clone();
t_307 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_308 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_307, f_1: t_308 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_309 = __f0.clone();
t_310 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_311 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_310, f_1: t_311 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_312 = __f0.clone();
t_313 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_314 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_313, f_1: t_314 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_315 = __f0.clone();
t_316 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_317 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_316, f_1: t_317 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_318 = __f0.clone();
t_319 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_320 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_319, f_1: t_320 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_321 = __f0.clone();
t_322 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_323 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_322, f_1: t_323 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_324 = __f0.clone();
t_325 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_326 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_325, f_1: t_326 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_327 = __f0.clone();
t_328 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_329 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_328, f_1: t_329 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_330 = __f0.clone();
v_331 = __f1.clone();
t_332 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_333 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_332, f_1: t_333 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_334 = __f0.clone();
t_335 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_336 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_335, f_1: t_336 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_337 = __f0.clone();
t_338 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_339 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_338, f_1: t_339 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_340 = __f0.clone();
v_341 = __f1.clone();
v_342 = __f2.clone();
t_343 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_344 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_343, f_1: t_344 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_345 = __f0.clone();
v_346 = __f1.clone();
v_347 = __f2.clone();
v_348 = __f3.clone();
t_349 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_350 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_349, f_1: t_350 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_351 = __f0.clone();
v_352 = __f1.clone();
v_353 = __f2.clone();
v_354 = __f3.clone();
v_355 = __f4.clone();
v_356 = __f5.clone();
t_357 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_358 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_357, f_1: t_358 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_359 = __f0.clone();
v_360 = __f1.clone();
t_361 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_362 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_361, f_1: t_362 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_363 = __f0.clone();
t_364 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_365 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_364, f_1: t_365 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_366 = __f0.clone();
t_367 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_368 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_367, f_1: t_368 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_369 = __f0.clone();
t_370 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_371 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_370, f_1: t_371 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_372 = __f0.clone();
t_373 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_374 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_373, f_1: t_374 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_375 = __f0.clone();
t_376 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_377 = t_154.f_1.clone();
r_378 = Tstd_Tuple2_3701589a { f_0: t_376, f_1: t_377 };
}
_ => {
__nm_trap();
}
}
}
r_382 = r_378;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_379 = __f0.clone();
t_380 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_379)) };
t_381 = t_154.f_1.clone();
r_382 = Tstd_Tuple2_3701589a { f_0: t_380, f_1: t_381 };
}
_ => {
__nm_trap();
}
}
}
t_154 = r_382;
t_156 = (t_156).wrapping_add(1u64);
}
t_383 = t_154.f_0.clone();
{ let __nm_s = t_383;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_384 = __f0.clone();
t_385 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_386 = t_154.f_1.clone();
t_387 = Tstd_Tuple2_3701589a { f_0: t_385, f_1: t_386 };
t_388 = t_387;
t_390 = 0u64;
t_391 = (a1.len() as u64);
'l_L_392: loop {
__nm_tick("strata.kernel.transition.require_definition_authority");
if ((((t_390) >= (t_391)) as u8)) != 0 {
break 'l_L_392;
} else {
}
t_389 = a1[__nm_ix(t_390)].clone();
t_393 = t_388.f_0.clone();
{ let __nm_s = t_393;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_394 = __f0.clone();
t_395 = t_388.f_1.clone();
r_399 = k_strata_kernel_transition_require_powers__f94a5882_u(t_395, t_389);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_396 = __f0.clone();
t_397 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_396)) };
t_398 = t_388.f_1.clone();
r_399 = Tstd_Tuple2_3701589a { f_0: t_397, f_1: t_398 };
}
_ => {
__nm_trap();
}
}
}
t_388 = r_399;
t_390 = (t_390).wrapping_add(1u64);
}
t_400 = t_388.f_0.clone();
{ let __nm_s = t_400;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_401 = __f0.clone();
t_402 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_403 = t_388.f_1.clone();
r_407 = Tstd_Tuple2_3701589a { f_0: t_402, f_1: t_403 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_404 = __f0.clone();
t_405 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_404)) };
t_406 = t_388.f_1.clone();
r_407 = Tstd_Tuple2_3701589a { f_0: t_405, f_1: t_406 };
}
_ => {
__nm_trap();
}
}
}
r_411 = r_407;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_408 = __f0.clone();
t_409 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_408)) };
t_410 = t_154.f_1.clone();
r_411 = Tstd_Tuple2_3701589a { f_0: t_409, f_1: t_410 };
}
_ => {
__nm_trap();
}
}
}
r_415 = r_411;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_412 = __f0.clone();
t_413 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_412)) };
t_414 = r_148.f_1.clone();
r_415 = Tstd_Tuple2_3701589a { f_0: t_413, f_1: t_414 };
}
_ => {
__nm_trap();
}
}
}
r_419 = r_415;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_416 = __f0.clone();
t_417 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_416)) };
t_418 = r_138.f_1.clone();
r_419 = Tstd_Tuple2_3701589a { f_0: t_417, f_1: t_418 };
}
_ => {
__nm_trap();
}
}
}
r_423 = r_419;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_420 = __f0.clone();
t_421 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_420)) };
t_422 = r_128.f_1.clone();
r_423 = Tstd_Tuple2_3701589a { f_0: t_421, f_1: t_422 };
}
_ => {
__nm_trap();
}
}
}
r_427 = r_423;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_424 = __f0.clone();
t_425 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_424)) };
t_426 = r_118.f_1.clone();
r_427 = Tstd_Tuple2_3701589a { f_0: t_425, f_1: t_426 };
}
_ => {
__nm_trap();
}
}
}
r_431 = r_427;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_428 = __f0.clone();
t_429 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_428)) };
t_430 = r_108.f_1.clone();
r_431 = Tstd_Tuple2_3701589a { f_0: t_429, f_1: t_430 };
}
_ => {
__nm_trap();
}
}
}
r_435 = r_431;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_432 = __f0.clone();
t_433 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_432)) };
t_434 = r_98.f_1.clone();
r_435 = Tstd_Tuple2_3701589a { f_0: t_433, f_1: t_434 };
}
_ => {
__nm_trap();
}
}
}
return r_435;
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_0(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_17: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_20: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_21: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_22: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_23: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_24: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_25: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_26: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_27: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_28: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_29: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_30: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_31: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_32: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_33: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_38: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_39: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_40: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_41: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_42: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_43: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_44: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_45: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: u8 = 0u8;
let mut v_60: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_61: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_62: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_63: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_64: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_65: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut v_67: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_68: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_86: Arc<str> = Arc::<str>::from("");
let mut v_87: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut v_89: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_90: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_91: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_92: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_93: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
v_8 = __f3.clone();
v_9 = __f4.clone();
v_10 = __f5.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_17 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_20 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_21 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_22 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_23 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_24 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_25 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_26 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_27 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_28 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_29 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_30 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_31 = __f0.clone();
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_32 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_33 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_38 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_39 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_40 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_41 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_42 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_43 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_44 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_45 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_48 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_51 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_54 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_57 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_60 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_61 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_62 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_63 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_64 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_65 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_66 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_67 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_68 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_71 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_72 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
v_75 = __f2.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
v_79 = __f3.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
v_83 = __f3.clone();
v_84 = __f4.clone();
v_85 = __f5.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_88 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_89 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_90 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_91 = __f0.clone();
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_92 = __f0.clone();
r_93 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_101(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_settings_is_setting_change_2af0567c(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_111(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_holds_is_hold_change_cdab3f1e(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_121(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_duties_is_separation_chang_11fa8cec(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_131(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_ledger_is_ledger_change_bd215d0d(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_141(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_products_is_product_change_25453d2b(a0);
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_3: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_14: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_25: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Grant> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Grant>);
let mut t_29: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut x_33: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_34: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_35: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_36: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut r_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut x_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_56: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_58: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_59: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_60: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_61: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_64: u64 = 0u64;
let mut t_65: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_67: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut r_75: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_76: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut r_78: Arc<str> = Arc::<str>::from("");
let mut x_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_82: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_83: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_84: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_85: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_86: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_89: u64 = 0u64;
let mut x_90: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_91: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_96: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_97: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = a1.f_0.clone();
x_1 = t_0.f_0.clone();
x_2 = k_strata_kernel_definitions_operation_powe_04f6f68e(a1);
t_3 = a0.f_1.clone();
t_4 = x_2.f_0.clone();
t_5 = Arc::new(Vec::<Arc<str>>::new());
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = a0.f_0.clone();
t_12 = t_3.f_1.clone();
t_13 = t_7.f_0.clone();
t_14 = t_7.f_1.clone();
t_15 = k_strata_kernel_rules_holds_power_ba340abd_u(t_11, t_12, t_13, t_14);
if (t_15) != 0 {
r_22 = t_6;
} else {
t_16 = t_7.f_0.clone();
t_17 = k_strata_kernel_debug_types_Action_c1269c7d(t_16);
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" on ")));
t_19 = t_7.f_1.clone();
t_20 = k_strata_kernel_debug_types_Resource_2b5dfc2e(t_19);
t_21 = __nm_cat(&*(t_18), &*(t_20));
r_22 = { let mut __t = t_6; let __v = t_21; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
}
t_6 = r_22;
t_8 = (t_8).wrapping_add(1u64);
}
x_23 = t_6;
t_24 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_25 = x_2.f_1.clone();
t_26 = k_std_set_elements_d9bfcab4(t_25);
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Grant { k_strata_kernel_transition_require_operati_3c25290c_u_l_27(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Grant>) };
t_29 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
{ let __v = (&*(t_28.clone()))(t_26[__nm_ix(t_30)].clone()); __nm_push("strata.kernel.transition.require_operation_powers", &mut t_29, __v); }
t_30 = (t_30).wrapping_add(1u64);
}
x_33 = k_std_set_of_array_893d8d87_u(t_24, t_29);
t_34 = a0.f_0.clone();
t_35 = t_3.f_1.clone();
x_36 = k_strata_kernel_rules_missing_grants_892c1137_u(t_34, t_35, x_33);
t_37 = k_std_set_elements_900ebbb8(x_36);
t_38 = x_23;
t_40 = 0u64;
t_41 = (t_37.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = t_37[__nm_ix(t_40)].clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_43 = __f0.clone();
t_44 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(v_43));
r_47 = { let mut __t = t_38; let __v = t_44; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_47 = t_38;
}
_ => {
__nm_trap();
}
}
}
t_38 = r_47;
t_40 = (t_40).wrapping_add(1u64);
}
x_48 = t_38;
t_49 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(x_1.clone()));
x_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(":definer_powers")));
t_51 = __nm_bofu((((x_48.len() as u64)) as u128));
t_52 = Big::S(0i64);
t_53 = __nm_beq(t_51, t_52);
if (t_53) != 0 {
t_54 = a0.f_6.clone();
t_55 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_50, Arc::<str>::from("the definer holds every power the steps use"));
x_56 = { let mut __t = t_54; let __v = t_55; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
t_57 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_58 = a0.f_0.clone();
t_59 = a0.f_1.clone();
t_60 = a0.f_2.clone();
t_61 = a0.f_3.clone();
t_62 = a0.f_4.clone();
t_63 = a0.f_5.clone();
t_64 = a0.f_7.clone();
t_65 = Tstrata_kernel_transition_Draft { f_0: t_58, f_1: t_59, f_2: t_60, f_3: t_61, f_4: t_62, f_5: t_63, f_6: x_56, f_7: t_64 };
r_97 = Tstd_Tuple2_3701589a { f_0: t_57, f_1: t_65 };
} else {
t_66 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_67 = t_66;
t_69 = 0u64;
t_70 = (x_48.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = x_48[__nm_ix(t_69)].clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_68)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_72 = __f0.clone();
t_73 = __nm_cat(&*(v_72), &*(Arc::<str>::from(", ")));
t_74 = __nm_cat(&*(t_73), &*(t_68));
r_75 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
t_67 = r_75;
t_69 = (t_69).wrapping_add(1u64);
}
x_76 = t_67;
{ let __nm_s = x_76;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_78 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_77 = __f0.clone();
r_78 = v_77;
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
t_80 = a0.f_6.clone();
t_81 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_50, x_79.clone());
x_82 = { let mut __t = t_80; let __v = t_81; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
t_83 = a0.f_0.clone();
t_84 = a0.f_1.clone();
t_85 = a0.f_2.clone();
t_86 = a0.f_3.clone();
t_87 = a0.f_4.clone();
t_88 = a0.f_5.clone();
t_89 = a0.f_7.clone();
x_90 = Tstrata_kernel_transition_Draft { f_0: t_83, f_1: t_84, f_2: t_85, f_3: t_86, f_4: t_87, f_5: t_88, f_6: x_82, f_7: t_89 };
t_91 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_92 = __nm_cat(&*(Arc::<str>::from("may not define operation ")), &*(x_1));
t_93 = __nm_cat(&*(Arc::<str>::from(": lacks ")), &*(x_79));
t_94 = __nm_cat(&*(t_92), &*(t_93));
t_95 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_90.clone(), t_91, t_94);
t_96 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_95)) };
r_97 = Tstd_Tuple2_3701589a { f_0: t_96, f_1: x_90 };
}
return r_97;
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_l_27(mut a0: Arc<str>) -> Tstrata_types_Grant {
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a0)) };
}

pub fn k_strata_kernel_transition_require_owner_r_6df2385b_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_bf6b37d9 {
let mut t_97: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_98: u8 = 0u8;
let mut t_99: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_100: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_101: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_102: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_103: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_110: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_111: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_97 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_owner_r_6df2385b_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_98 = k_std_array_any_fdb59c1b_u(t_97, a1);
t_99 = a0.f_0.clone();
t_100 = t_99.f_6.clone();
t_101 = a0.f_0.clone();
t_102 = t_101.f_5.clone();
t_103 = k_strata_kernel_transition_effective_owner_2b882dbe_u(t_100, t_102);
t_104 = k_std_set_size_fe7323d7(t_103);
t_105 = Big::S(0i64);
t_106 = __nm_beq(t_104, t_105);
t_107 = ((t_106) ^ (1u8));
t_108 = ((t_98) & (t_107));
if (t_108) != 0 {
t_109 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C26) };
t_110 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_109, Arc::<str>::from("a tenant keeps at least one owner: the owner role is not redefined or removed"));
r_111 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_110)) };
} else {
r_111 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
return r_111;
}

pub fn k_strata_kernel_transition_require_owner_r_6df2385b_u_l_0(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_17: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_22: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_23: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_24: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_25: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_26: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_27: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_28: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_29: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_30: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_31: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_32: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_34: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_35: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_40: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_41: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_42: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_43: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_44: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_45: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_46: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_47: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: u8 = 0u8;
let mut v_62: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_63: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_64: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_65: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_66: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_67: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_68: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut v_70: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_71: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_85: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_91: Arc<str> = Arc::<str>::from("");
let mut v_92: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_93: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_94: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_95: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_96: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
v_8 = __f3.clone();
v_9 = __f4.clone();
v_10 = __f5.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_17 = __f0.clone();
t_18 = v_17.f_0.clone();
t_19 = k_strata_kernel_types_owner_role_01c29659(0u8);
r_96 = k_strata_types_RoleId_eq_72a603d0_u(t_18, t_19);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_22 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_23 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_24 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_25 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_26 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_27 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_28 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_29 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_30 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_31 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_32 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_33 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_34 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_35 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_40 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_41 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_42 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_43 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_44 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_45 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_46 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_47 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_50 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_53 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_56 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_59 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_62 = __f0.clone();
t_63 = k_strata_kernel_types_owner_role_01c29659(0u8);
r_96 = k_strata_types_RoleId_eq_72a603d0_u(v_62, t_63);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_64 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_65 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_66 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_67 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_68 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_69 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_70 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_71 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_74 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_75 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
v_86 = __f3.clone();
v_87 = __f4.clone();
v_88 = __f5.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_91 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_92 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_93 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_94 = __f0.clone();
r_96 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_95 = __f0.clone();
r_96 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_96;
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_4: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_5: Tstd_Tuple2_4313eb96 = Tstd_Tuple2_4313eb96::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_11: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut x_12: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_13: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_16: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_17: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_20: Tstd_Tuple2_4313eb96 = Tstd_Tuple2_4313eb96::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_25: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_26: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_27: Tstrata_kernel_rules_RolePower = Tstrata_kernel_rules_RolePower::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_kernel_rules_RolePower = Tstrata_kernel_rules_RolePower::__nm_zero();
let mut x_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_35: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_44: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_45: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_52: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_53: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_59: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_60: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_61: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
t_2 = k_strata_kernel_rules_powers_added_d2e25d20_u(t_1, a1.clone());
t_3 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.transition.require_powers_held");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_9 = t_5.f_0.clone();
r_11 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C1(t_9)) };
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_10 = __f0.clone();
r_11 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_11;
t_6 = (t_6).wrapping_add(1u64);
}
x_12 = t_4;
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_13 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_61 = Tstd_Tuple2_3701589a { f_0: t_13, f_1: a0 };
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_14 = __f0.clone();
t_15 = a0.f_0.clone();
t_16 = t_15.f_5.clone();
t_17 = k_strata_kernel_rules_powers_added_d2e25d20_u(t_16, a1);
t_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.transition.require_powers_held");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
t_24 = a0.f_0.clone();
t_25 = a0.f_1.clone();
t_26 = t_25.f_1.clone();
t_27 = t_20.f_1.clone();
t_28 = k_strata_kernel_rules_holds_role_power_b4350241_u(t_24, t_26, t_27);
if (t_28) != 0 {
r_35 = t_19;
} else {
t_29 = t_20.f_1.clone();
x_30 = k_strata_kernel_rules_describe_role_power_cffebf7f(t_29);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_30)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_31 = __f0.clone();
t_32 = __nm_cat(&*(v_31), &*(Arc::<str>::from(", ")));
t_33 = __nm_cat(&*(t_32), &*(x_30));
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_33)) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
t_19 = r_35;
t_21 = (t_21).wrapping_add(1u64);
}
x_36 = t_19;
{ let __nm_s = x_36;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_37 = a0.f_6.clone();
t_38 = v_14.f_0.clone();
t_39 = __nm_cat(&*(Arc::<str>::from("permission:widen:")), &*(t_38));
t_40 = v_14.f_0.clone();
t_41 = __nm_cat(&*(Arc::<str>::from("holds every power the change adds to role ")), &*(t_40));
t_42 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_39, t_41);
t_43 = { let mut __t = t_37; let __v = t_42; __nm_push("strata.kernel.transition.require_powers_held", &mut __t, __v); __t };
x_44 = Tstrata_kernel_transition_Draft { f_6: t_43, ..a0 };
t_45 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_60 = Tstd_Tuple2_3701589a { f_0: t_45, f_1: x_44 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_46 = __f0.clone();
t_47 = a0.f_6.clone();
t_48 = v_14.f_0.clone();
t_49 = __nm_cat(&*(Arc::<str>::from("permission:widen:")), &*(t_48));
t_50 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_49, v_46.clone());
t_51 = { let mut __t = t_47; let __v = t_50; __nm_push("strata.kernel.transition.require_powers_held", &mut __t, __v); __t };
x_52 = Tstrata_kernel_transition_Draft { f_6: t_51, ..a0 };
t_53 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_54 = v_14.f_0.clone();
t_55 = __nm_cat(&*(Arc::<str>::from("may not widen role ")), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(": lacks ")));
t_57 = __nm_cat(&*(t_56), &*(v_46));
t_58 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_52.clone(), t_53, t_57);
t_59 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_58)) };
r_60 = Tstd_Tuple2_3701589a { f_0: t_59, f_1: x_52 };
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
return r_61;
}

