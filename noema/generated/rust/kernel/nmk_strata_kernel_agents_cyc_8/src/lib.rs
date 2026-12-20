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
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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
pub struct Tstd_Tuple2_32d9ac6b {
pub f_0: Tstrata_kernel_ledger_Anonymised,
pub f_1: Tstrata_types_LedgerState,
}

impl Tstd_Tuple2_32d9ac6b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_32d9ac6b { f_0: Tstrata_kernel_ledger_Anonymised { f_0: 0u64, f_1: 0u64 }, f_1: Tstrata_types_LedgerState { f_0: Tstd_Map_6a04d885 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_928d38c4 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) } } } }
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
pub struct Tstd_Tuple2_800c42c3 {
pub f_0: Tstrata_kernel_computed_Recomputed,
pub f_1: u64,
}

impl Tstd_Tuple2_800c42c3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_800c42c3 { f_0: Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: 0u64 } }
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

pub fn k_std_array_bsearch_5987092e_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_ec0dc7fe_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_ec0dc7fe_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>, mut a2: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a3: Arc<Vec<Tstrata_types_Value>>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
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

pub fn k_std_array_concat_f118d8b3_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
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

pub fn k_std_array_filter_778c3f36_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_5136176b>>) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_778c3f36_u_k8affa752();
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

fn k_std_array_filter_778c3f36_u_k8affa752__nm_init() -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
}

pub fn k_std_array_filter_778c3f36_u_k8affa752() -> Arc<Vec<Tstd_Tuple2_5136176b>> { __nm_konst(13500020670133093899u64, "k_std_array_filter_778c3f36_u_k8affa752", k_std_array_filter_778c3f36_u_k8affa752__nm_init) }

pub fn k_std_array_insert_at_3af9d128_u(mut a0: Arc<Vec<Tstd_Tuple2_5136176b>>, mut a1: Big, mut a2: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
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

pub fn k_std_fst_bbfb9977(mut a0: Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>> {
return a0.f_0;
}

fn k_std_map_empty_dce0a4cc__nm_init() -> Tstd_Map_70813393 {
return k_std_map_empty_dce0a4cc_k8a86f1f5();
}

pub fn k_std_map_empty_dce0a4cc() -> Tstd_Map_70813393 { __nm_konst(2588874292376350614u64, "k_std_map_empty_dce0a4cc", k_std_map_empty_dce0a4cc__nm_init) }

fn k_std_map_empty_dce0a4cc_k8a86f1f5__nm_init() -> Tstd_Map_70813393 {
let mut t_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_5136176b>::new());
return Tstd_Map_70813393 { f_0: t_0 };
}

pub fn k_std_map_empty_dce0a4cc_k8a86f1f5() -> Tstd_Map_70813393 { __nm_konst(11527204088322661292u64, "k_std_map_empty_dce0a4cc_k8a86f1f5", k_std_map_empty_dce0a4cc_k8a86f1f5__nm_init) }

pub fn k_std_map_entries_3d74ce94(mut a0: Tstd_Map_70813393) -> Arc<Vec<Tstd_Tuple2_5136176b>> {
return a0.f_0;
}

pub fn k_std_map_get_22c543c1_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>) -> Tstd_Option_f4e30456 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut r_6: Tstd_Option_f4e30456 = Tstd_Option_f4e30456::__nm_zero();
x_0 = k_std_map_search_1e9c4c68_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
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

pub fn k_std_map_get_or_543c7d50_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstd_Map_59c400e5) -> Tstd_Map_59c400e5 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut r_6: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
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
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_a86fbae0_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_0cc4fda7_u(mut a0: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>, mut a1: Tstd_Map_70813393, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_kernel_summary_Acc) -> Tstd_Map_70813393 {
let mut x_0: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_5136176b = Tstd_Tuple2_5136176b::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_3d74ce94(a1.clone());
x_1 = k_std_map_search_1e9c4c68_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_5136176b { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_3af9d128_u(x_0, t_8, t_9);
}
return Tstd_Map_70813393 { f_0: r_10 };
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
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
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

pub fn k_std_map_keys_de534487(mut a0: Tstd_Map_e838bb02) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_adeac801| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_adeac801) -> Arc<String>>);
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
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
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_5136176b| -> Arc<Vec<Tstrata_types_Value>> { k_std_fst_bbfb9977(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Arc<Vec<Tstrata_types_Value>>>) };
t_1 = k_std_map_entries_3d74ce94(a1);
return k_std_array_bsearch_5987092e_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_69493af4(mut a0: Tstd_Map_e838bb02) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_0733fae9(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_union_d34b2283_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstd_Set_af8caed9) -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_2: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_elements_1e0e2f82(a2);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.union");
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
let mut t_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<String> = Arc::new(String::new());
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), a1.clone());
t_1 = k_std_set_elements_d9bfcab4(t_0);
t_2 = k_strata_kernel_agents_recheck_7d5b1f0e_u_kd81f5ab9();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.recheck");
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
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_11: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: u32 = 0u32;
let mut t_28: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut x_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_41: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_42: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut x_43: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_44: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut t_45: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut t_46: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut v_50: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut t_51: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_52: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_57: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_58: u8 = 0u8;
let mut t_59: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut x_60: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_61: u64 = 0u64;
let mut x_62: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_63: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_64: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_65: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_67: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_68: u8 = 0u8;
let mut t_69: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_70: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_71: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_74: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_76: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut v_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_80: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_81: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_82: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut r_83: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_84: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_85: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut x_88: Tstrata_types_Result_1a555407 = Tstrata_types_Result_1a555407::__nm_zero();
let mut v_89: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
let mut t_90: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_91: Tstrata_kernel_computed_Refresh = Tstrata_kernel_computed_Refresh::__nm_zero();
let mut v_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut r_96: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut r_97: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut t_98: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_110: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_111: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_122: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_123: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a1.f_1.clone(), a3.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k11f3b7d9();
t_3 = k_strata_kernel_computed_decide_refresh_04657cd8_u_ke33edb83();
t_4 = __nm_cat(t_3, &*{a3.f_0});
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_2, t_4);
r_97 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_computed_decide_refresh_04657cd8_u_l_7(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_11 = k_std_map_values_e3472a93(v_6.f_2.clone());
t_12 = k_std_array_any_8517e7e8_u(t_10, t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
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
v_29 = __f0;
t_30 = __nm_bofu((((v_29.len() as u64)) as u128));
t_31 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_32 = __nm_beq(t_30, t_31);
if (x_32) != 0 {
t_33 = __nm_bofu((((v_29.len() as u64)) as u128));
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
r_41 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kc84f6889();
} else {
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
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = v_29[__nm_ix(t_47)].clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a555407::C0(__f0) => {
v_50 = __f0;
t_51 = k_strata_kernel_computed_values_d7eb0ede_u(a0.clone(), v_6.clone(), t_46.clone(), a2.f_1.clone(), x_25.clone(), a2.f_3.clone());
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_52 = __f0;
t_56 = { let __c0 = t_46.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_computed_decide_refresh_04657cd8_u_l_53(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_57 = k_std_map_entries_53c3aff2(v_52.clone());
t_58 = k_std_array_all_ed145705_u(t_56, t_57);
if (t_58) != 0 {
t_59 = Tstd_Tuple2_800c42c3 { f_0: v_50.f_0, f_1: v_50.f_1 };
r_83 = Tstrata_types_Result_1a555407 { v: Arc::new(__nm_Tstrata_types_Result_1a555407::C0(t_59)) };
} else {
x_60 = k_strata_kernel_computed_store_9b29c6db_u(t_46.clone(), v_52);
t_61 = (t_46.f_2.clone()).wrapping_add(1u64);
x_62 = Tstrata_types_Record { f_0: x_60.f_0, f_1: x_60.f_1, f_2: t_61, f_3: x_60.f_3, f_4: x_60.f_4, f_5: a2.f_3.clone(), f_6: x_60.f_6 };
t_63 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_46.clone())) };
t_64 = k_strata_kernel_rules_validate_record_0aafab07_u(a0.clone(), a1.clone(), v_6.clone(), x_62.clone(), t_63, a2.f_1.clone(), a2.f_3.clone());
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_65 = __f0;
t_66 = v_50.f_0.f_2.clone();
t_67 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_65, t_66);
{ let __nm_s = t_67.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_68 = __f0;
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
v_89 = __f0;
t_90 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C6(v_89.f_1, x_32, x_43)) };
t_91 = Tstrata_kernel_computed_Refresh { f_0: v_89.f_0, f_1: t_90 };
r_93 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C0(t_91)) };
}
__nm_Tstrata_types_Result_1a555407::C1(__f0) => {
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
}
__nm_Tstrata_types_Principal::C1 => {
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
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_110 = __f0.clone();
t_111 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k65e2cae9();
t_112 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k0a958084();
t_113 = k_strata_kernel_intent_DomainError_new_996df661_u(t_111, t_112);
t_114 = k_strata_kernel_computed_decide_refresh_04657cd8_u_k4157a459();
t_115 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kedbd4f56();
t_116 = k_strata_kernel_debug_types_Principal_e782b42d(a2.f_1);
t_117 = k_strata_kernel_computed_decide_refresh_04657cd8_u_kde3e93e6();
t_118 = __nm_cat(t_117, &*{a3.f_0});
t_119 = __nm_cat(t_116, &*{t_118});
t_120 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_115, t_119);
t_121 = { let mut __t = t_114; let __v = t_120; __nm_push("strata.kernel.computed.decide_refresh", &mut __t, __v); __t };
t_122 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_113, t_121);
r_123 = Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C1(t_122)) };
}
_ => {
__nm_trap();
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
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_4: Tstd_Tuple2_800c42c3 = Tstd_Tuple2_800c42c3::__nm_zero();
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
let mut t_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_55 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_54, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_55, a0.f_1);
}

pub fn k_strata_kernel_computed_decide_refresh_04657cd8_u_l_7(mut a0: Tstrata_types_FieldDef) -> u8 {
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_9: u8 = 0u8;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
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

pub fn k_strata_kernel_computed_reads_now_5ee80c17(mut a0: Tstrata_types_Expr) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_computed_reads_now_5ee80c17_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_3 = k_strata_kernel_computed_nodes_bcc8bc0d(a0);
return k_std_array_any_69022441_u(t_2, t_3);
}

fn k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
}

pub fn k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa() -> Tstrata_types_Expr { __nm_konst(3993123628073819760u64, "k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa", k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa__nm_init) }

pub fn k_strata_kernel_computed_reads_now_5ee80c17_l_0(mut a0: Tstrata_types_Expr) -> u8 {
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_1 = k_strata_kernel_computed_reads_now_5ee80c17_k341a51fa();
return k_strata_types_Expr_eq_d8adcf0d_u(a0, t_1);
}

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_43: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_43 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(a0.f_6);
return k_std_array_any_ffc70134_u(t_43, t_44);
}

pub fn k_strata_kernel_definitions_posts_ledger_t_a4030f28_l_0(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_14: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Arc<String> = Arc::new(String::new());
let mut v_35: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_37: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_38: Arc<String> = Arc::new(String::new());
let mut v_39: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_40: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_42: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_1 = __f0;
v_2 = __f1;
v_3 = __f2;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
v_16 = __f5;
v_17 = __f6;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_22 = __f0;
v_23 = __f1;
v_24 = __f2;
v_25 = __f3;
r_42 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_26 = __f0;
v_27 = __f1;
v_28 = __f2;
v_29 = __f3;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
v_33 = __f3;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
v_37 = __f3;
r_42 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
v_41 = __f3;
r_42 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_dependencies_DependencyGra_3bfc424f_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_8f02d251) -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_2: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_3: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut r_14: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_0 = k_std_map_entries_1e9d8282(a0.f_0);
t_1 = k_std_set_empty_d71be67b();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.readers_of");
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
let mut t_0: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
let mut v_1: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut r_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = k_strata_kernel_erasure_erase_record_8cf12002_u(a0, a1, a2, a3);
{ let __nm_s = t_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1f42cbea::C0 => {
r_2 = k_strata_kernel_erasure_erase_archived_3fddb9a2_u_k8a815cb5();
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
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
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1 = k_std_map_insert_e3fee5f9_u(t_0, a0.f_1, a1, a2);
return Tstrata_kernel_evolution_PinBook { f_0: a0.f_0, f_1: t_1, f_2: a0.f_2 };
}

pub fn k_strata_kernel_evolution_PinBook_pin_f7786a8c_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstrata_types_TenantSchema) -> Tstrata_kernel_evolution_PinBook {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_3: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_8: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Tstd_Tuple2_8c5ecf16 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Tuple2_8c5ecf16>);
let mut t_13: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut r_17: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut x_18: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2);
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_38f59e90_u(t_1, x_0.f_0, a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_17 = k_std_map_empty_8547e1e9();
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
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
let mut t_11: u64 = 0u64;
t_11 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_10, a0.clone());
return Tstd_Tuple2_8c5ecf16 { f_0: a0, f_1: t_11 };
}

pub fn k_strata_kernel_evolution_Touch_of_70ecbf44_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut a1: Tstrata_kernel_dependencies_DependencyGraph) -> Tstrata_kernel_evolution_Touch {
let mut t_0: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_2: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_3: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_4: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_5: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_6: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_18: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_19: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_20: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_21: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_24: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_28: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_29: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_30: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_32: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_33: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_38: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_39: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_42: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_43: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut r_44: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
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
let mut t_0: Big = Big::default();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_21: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_37: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_38: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_39: u8 = 0u8;
let mut t_43: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_44: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_45: u8 = 0u8;
let mut r_46: u8 = 0u8;
let mut r_47: u8 = 0u8;
let mut r_48: u8 = 0u8;
let mut r_49: u8 = 0u8;
let mut r_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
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
t_24 = Big::S(0i64);
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_set_inter_dbadedf4_u(t_25, a0.f_1.clone(), a1.f_1.clone());
t_27 = k_std_set_size_6b6855a1(t_26);
t_28 = __nm_blt(t_24, t_27);
if (t_28) != 0 {
r_49 = 1u8;
} else {
t_29 = Big::S(0i64);
t_30 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_31 = k_std_set_inter_0cc153b5_u(t_30, a0.f_2, a1.f_2);
t_32 = k_std_set_size_103f45ab(t_31);
t_33 = __nm_blt(t_29, t_32);
if (t_33) != 0 {
r_48 = 1u8;
} else {
t_37 = { let __c0 = a0.f_1; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_Touch_overlaps_546de260_u_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_38 = k_std_set_elements_e635f88a(a1.f_0);
t_39 = k_std_array_any_d95f9cce_u(t_37, t_38);
if (t_39) != 0 {
r_47 = 1u8;
} else {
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
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_35, cp_36, a0.f_0);
}

pub fn k_strata_kernel_evolution_Touch_overlaps_546de260_u_l_40(mut cp_42: Tstd_Set_ea0251ef, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_41, cp_42, a0.f_0);
}

pub fn k_strata_kernel_evolution_apply_all_bebcbee5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_8f3e5139 {
let mut t_0: Tstrata_types_Result_8f3e5139 = Tstrata_types_Result_8f3e5139::__nm_zero();
let mut t_1: Tstrata_types_Result_8f3e5139 = Tstrata_types_Result_8f3e5139::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstrata_types_Result_8f3e5139 = Tstrata_types_Result_8f3e5139::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstrata_types_Result_8f3e5139 = Tstrata_types_Result_8f3e5139::__nm_zero();
t_0 = Tstrata_types_Result_8f3e5139 { v: Arc::new(__nm_Tstrata_types_Result_8f3e5139::C0(a0)) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.evolution.apply_all");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8f3e5139::C0(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_transition_apply_change_fec3a354_u(v_6, t_2);
{ let __nm_s = t_7.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_8 = __f0;
r_10 = Tstrata_types_Result_8f3e5139 { v: Arc::new(__nm_Tstrata_types_Result_8f3e5139::C0(t_7.f_1)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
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
v_11 = __f0.clone();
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
let mut t_0: Tstrata_types_Result_8f3e5139 = Tstrata_types_Result_8f3e5139::__nm_zero();
let mut v_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_3: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_14: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut r_15: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut r_16: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut r_18: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
t_0 = k_strata_kernel_evolution_apply_all_bebcbee5_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8f3e5139::C0(__f0) => {
v_1 = __f0;
x_2 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(v_1.clone());
x_3 = k_strata_kernel_transition_assess_changes_d7975aed_u(a0, a1.clone(), v_1.clone());
t_4 = Big::S(0i64);
t_5 = __nm_bofu((((x_2.len() as u64)) as u128));
t_6 = __nm_blt(t_4, t_5);
if (t_6) != 0 {
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.assess_on", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_9 = {x_2}[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_16 = Tstrata_types_Result_c073088e { v: Arc::new(__nm_Tstrata_types_Result_c073088e::C1(t_9)) };
} else {
t_10 = __nm_bofu((((x_3.len() as u64)) as u128));
t_11 = __nm_bofu(((({a1}.len() as u64)) as u128));
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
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
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_Footprint>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
let mut t_2: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
let mut t_3: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut x_8: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_kernel_dependencies_Footprint>> = Arc::new(Vec::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: u8 = 0u8;
let mut r_13: Tstd_Tuple3_dba5dd4e = Tstd_Tuple3_dba5dd4e::__nm_zero();
t_0 = k_strata_kernel_evolution_footprints_6ec2ac2e_u_kb19d9a75();
t_1 = Tstd_Tuple3_dba5dd4e { f_0: a0, f_1: t_0, f_2: 0u8 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.evolution.footprints");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
if (t_2.f_2.clone()) != 0 {
r_13 = t_2;
} else {
x_7 = k_strata_kernel_dependencies_footprint_f71459f1_u(t_3.clone(), t_2.f_0.clone());
x_8 = k_strata_kernel_transition_apply_change_fec3a354_u(t_2.f_0, t_3);
t_9 = { let mut __t = t_2.f_1; let __v = x_7; __nm_push("strata.kernel.evolution.footprints", &mut __t, __v); __t };
{ let __nm_s = x_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_10 = __f0;
r_12 = 0u8;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_11 = __f0;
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
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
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
let mut v_65: Arc<String> = Arc::new(String::new());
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
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
v_8 = __f4;
v_9 = __f5;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0;
v_69 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
v_82 = __f3;
v_83 = __f4;
v_84 = __f5;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0;
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_evolution_project_record_2a5c76da_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_bf4937ee {
let mut t_0: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_d518395d>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut t_3: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut t_4: Tstd_Tuple2_d518395d = Tstd_Tuple2_d518395d::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u64 = 0u64;
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_22: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut t_23: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_26: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_27: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_28: Big = Big::default();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut v_32: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_38: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_45: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut v_59: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut v_60: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_61: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut r_75: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut r_76: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut r_78: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_80: u8 = 0u8;
let mut t_81: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_84: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_85: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut v_86: Arc<String> = Arc::new(String::new());
let mut r_87: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut r_88: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
let mut v_89: Arc<String> = Arc::new(String::new());
let mut r_90: Tstrata_types_Result_bf4937ee = Tstrata_types_Result_bf4937ee::__nm_zero();
t_0 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(a0.clone(), a1.clone());
t_1 = k_std_map_entries_ef1a3783(t_0);
t_2 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(a2.clone())) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.evolution.project_record");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf4937ee::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_4.f_0.f_0.clone();
t_10 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_9, a2.f_1.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
r_88 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_8)) };
} else {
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
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_23[__nm_ix(t_29)].clone();
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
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
v_59 = __f0;
{ let __nm_s = v_59.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_63 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_60 = __f0;
t_61 = k_strata_types_Timestamp_cmp_e930263a_u(v_60, a3.clone());
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_62 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_62 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_62 = 0u8;
}
_ => {
__nm_trap();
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
v_79 = __f0;
t_80 = k_strata_kernel_types_Value_is_null_1f043704(v_79.clone());
if (t_80) != 0 {
r_85 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(v_8)) };
} else {
t_81 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_82 = t_4.f_0.f_1;
t_83 = k_std_map_insert_a112722b_u(t_81, v_8.f_6, t_82, v_79);
t_84 = Tstrata_types_Record { f_0: v_8.f_0, f_1: v_8.f_1, f_2: v_8.f_2, f_3: v_8.f_3, f_4: v_8.f_4, f_5: v_8.f_5, f_6: t_83 };
r_85 = Tstrata_types_Result_bf4937ee { v: Arc::new(__nm_Tstrata_types_Result_bf4937ee::C0(t_84)) };
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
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
v_89 = __f0.clone();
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
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
t_19 = __nm_bofu(((cp_18) as u128));
t_20 = Big::S(1i64);
t_21 = __nm_bsub(t_19, t_20);
return __nm_bsub(t_21, a0);
}

pub fn k_strata_kernel_evolution_rebase_f0bb5111_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema, mut a3: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_kernel_evolution_Rebase {
let mut x_0: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut x_1: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut x_2: Tstrata_types_Result_c073088e = Tstrata_types_Result_c073088e::__nm_zero();
let mut v_3: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_4: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut t_5: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_6: Tstrata_kernel_evolution_Touch = Tstrata_kernel_evolution_Touch::__nm_zero();
let mut t_7: u8 = 0u8;
let mut v_8: Arc<String> = Arc::new(String::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: u8 = 0u8;
let mut x_12: u8 = 0u8;
let mut v_13: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_14: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_17: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut r_19: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_20: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut r_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_23: Tstrata_kernel_evolution_Rebase = Tstrata_kernel_evolution_Rebase::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_28: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut v_31: Tstd_Tuple2_dd4faec6 = Tstd_Tuple2_dd4faec6::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut r_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_34: Tstrata_kernel_evolution_Rebase = Tstrata_kernel_evolution_Rebase::__nm_zero();
x_0 = k_strata_kernel_evolution_assess_on_133d72a0_u(a0.clone(), a3.clone());
x_1 = k_strata_kernel_evolution_assess_on_133d72a0_u(a0, a1);
x_2 = k_strata_kernel_evolution_assess_on_133d72a0_u(a2, a3);
{ let __nm_s = x_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(v_3.f_0, v_3.f_1);
t_6 = k_strata_kernel_evolution_Touch_of_70ecbf44_u(v_4.f_0, v_4.f_1);
t_7 = k_strata_kernel_evolution_Touch_overlaps_546de260_u(t_5, t_6);
r_9 = ((t_7) ^ (1u8));
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_8 = __f0;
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
v_10 = __f0.clone();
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
v_13 = __f0.clone();
if (x_12) != 0 {
r_23 = Tstrata_kernel_evolution_Rebase { v: Arc::new(__nm_Tstrata_kernel_evolution_Rebase::C0(v_13.f_0)) };
} else {
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_14 = __f0;
r_16 = v_14.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_15 = __f0;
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
v_17 = __f0.clone();
r_19 = v_17.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_18 = __f0.clone();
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
v_20 = __f0;
r_22 = k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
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
v_24 = __f0.clone();
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c073088e::C0(__f0) => {
v_25 = __f0;
r_27 = v_25.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_26 = __f0;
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
v_28 = __f0.clone();
r_30 = v_28.f_0;
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
v_29 = __f0.clone();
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
v_31 = __f0;
r_33 = k_strata_kernel_evolution_rebase_f0bb5111_u_kfd4fc2b3();
}
__nm_Tstrata_types_Result_c073088e::C1(__f0) => {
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
let mut x_0: u64 = 0u64;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Big = Big::default();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_16: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_17: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut v_22: u8 = 0u8;
let mut v_23: u8 = 0u8;
let mut v_24: i64 = 0i64;
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: i64 = 0i64;
let mut v_27: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_28: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_36: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut v_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut x_46: u64 = 0u64;
let mut x_47: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_49: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_53: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_55: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Big = Big::default();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut v_63: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut r_64: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_65: Arc<String> = Arc::new(String::new());
let mut r_66: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_67: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_73: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_74: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut t_75: Big = Big::default();
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut v_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut x_82: u64 = 0u64;
let mut x_83: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_84: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_85: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_86: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_87: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_88: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_89: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_91: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut r_92: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_93: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut r_94: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_95: Arc<String> = Arc::new(String::new());
let mut r_96: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_97: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_98: u8 = 0u8;
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Big = Big::default();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut r_118: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_119: Arc<String> = Arc::new(String::new());
let mut r_120: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_121: Arc<String> = Arc::new(String::new());
let mut r_122: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_123: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_124: Arc<String> = Arc::new(String::new());
let mut r_125: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_126: u8 = 0u8;
let mut t_127: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_129: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_130: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_131: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_132: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_133: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_134: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_135: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_136: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_137: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_138: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut v_139: Arc<String> = Arc::new(String::new());
let mut t_140: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_141: Tstd_Tuple2_9a28deb4 = Tstd_Tuple2_9a28deb4::__nm_zero();
let mut r_142: Tstd_Tuple2_9a28deb4 = Tstd_Tuple2_9a28deb4::__nm_zero();
x_0 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(a0.clone(), a2.clone());
t_1 = a2.f_0.f_0.clone();
t_2 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke685004c();
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = a2.f_1.f_0.clone();
x_5 = __nm_cat(t_3, &*{t_4});
t_6 = (((a3) < (x_0)) as u8);
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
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
t_16 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d();
t_17 = t_16;
t_19 = 0u64;
t_20 = (a4.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.evolution.switch_back");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = a4[__nm_ix(t_19)].clone();
{ let __nm_s = t_17.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_22 = __f0.clone();
{ let __nm_s = t_18.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_29 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_24 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_26 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_27 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_28 = __f0.clone();
r_29 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
r_123 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d();
} else {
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
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_34[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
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
v_65 = __f0.clone();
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
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
t_75 = t_72[__nm_ix(t_76)].clone();
{ let __nm_s = t_74.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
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
__nm_fail("strata.kernel.evolution.switch_back", &*{Arc::new(String::from("projection missing although the backward pass found it"))});
r_94 = r_92;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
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
v_95 = __f0.clone();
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
v_97 = __f0;
t_98 = k_strata_types_Value_eq_f48447d0_u(v_97, t_18.clone());
if (t_98) != 0 {
r_118 = k_strata_kernel_evolution_switch_back_fc89d129_u_ke1020d8d();
} else {
t_99 = k_strata_kernel_dependencies_DependentId_d_e324a192(a1.clone());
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
t_115 = __nm_cat(t_114, &*{x_5.clone()});
t_116 = k_strata_kernel_evolution_switch_back_fc89d129_u_kd7a9ca83();
t_117 = __nm_cat(t_115, &*{t_116});
r_118 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_117)) };
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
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
v_121 = __f0;
r_122 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
r_125 = r_123;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_124 = __f0.clone();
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
v_126 = __f0;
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
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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

pub fn k_strata_kernel_holds_decide_2123c8c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a6: u64, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_1: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut x_4: Tstd_Option_e85340a8 = Tstd_Option_e85340a8::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_11: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut r_25: u8 = 0u8;
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut r_28: u8 = 0u8;
let mut v_29: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut r_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_39: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_44: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_45: u8 = 0u8;
let mut r_46: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_47: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_52: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_54: u8 = 0u8;
let mut v_55: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_68: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_69: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Big = Big::default();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Big = Big::default();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Big = Big::default();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_96: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_97: i64 = 0i64;
let mut t_98: Big = Big::default();
let mut t_99: i64 = 0i64;
let mut t_100: Big = Big::default();
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: i64 = 0i64;
let mut t_106: Big = Big::default();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: i64 = 0i64;
let mut t_113: Big = Big::default();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_116: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_117: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_118: u8 = 0u8;
let mut v_119: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_120: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_122: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_124: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_125: u8 = 0u8;
let mut v_126: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_129: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_130: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_131: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_132: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut t_133: u8 = 0u8;
let mut t_134: u64 = 0u64;
let mut t_135: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_136: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_137: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_138: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_139: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_140: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_141: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_142: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_143: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_144: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_145: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_146: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_147: u64 = 0u64;
let mut t_148: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_149: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_150: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_151: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_152: Arc<String> = Arc::new(String::new());
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_164: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_166: Tstd_Option_a1cfebd0 = Tstd_Option_a1cfebd0::__nm_zero();
let mut x_167: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_168: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_169: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_170: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_173: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_174: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_175: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut x_176: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut x_177: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_181: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_182: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_183: Big = Big::default();
let mut t_184: u64 = 0u64;
let mut t_185: u64 = 0u64;
let mut t_187: Big = Big::default();
let mut t_188: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_189: Arc<String> = Arc::new(String::new());
let mut v_190: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_191: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_192: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_193: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_196: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_197: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_198: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_199: Arc<String> = Arc::new(String::new());
let mut v_200: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_201: u64 = 0u64;
let mut v_202: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_203: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_204: u8 = 0u8;
let mut r_205: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_206: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut t_207: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_208: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_209: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_210: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_211: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_212: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_213: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_214: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_215: Big = Big::default();
let mut t_216: Big = Big::default();
let mut t_217: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_218: Arc<String> = Arc::new(String::new());
let mut t_219: Big = Big::default();
let mut v_220: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_221: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut v_222: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_223: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_224: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_225: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_226: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_227: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_228: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_229: Big = Big::default();
let mut v_230: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_231: Big = Big::default();
let mut v_232: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_233: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_234: Big = Big::default();
let mut v_235: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_236: Big = Big::default();
let mut v_237: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_238: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_239: Arc<String> = Arc::new(String::new());
let mut t_240: Big = Big::default();
let mut v_241: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_242: u64 = 0u64;
let mut t_243: Big = Big::default();
let mut v_244: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_245: Big = Big::default();
let mut v_246: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_247: Big = Big::default();
let mut r_248: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_249: Big = Big::default();
let mut r_250: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_251: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_252: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_253: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_254: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_255: u64 = 0u64;
let mut t_256: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_257: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_258: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_259: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_260: u8 = 0u8;
let mut t_261: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_266: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_275: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_276: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_277: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_278: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_279: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_280: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_281: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_282: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_283: Arc<String> = Arc::new(String::new());
let mut t_284: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_290: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_291: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_292: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_293: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_294: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_295: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_296: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_297: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut t_298: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_307: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut t_308: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_309: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_313: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_314: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_315: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = a1.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_3 = k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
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
t_5 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_6 = k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2();
t_7 = k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45();
t_8 = k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3();
t_9 = __nm_cat(t_8, &*{a4.f_0});
t_10 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_5, t_6, t_7, t_9);
r_315 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
v_11 = __f0;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_12 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_13 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_14 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_15 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_16 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_12, t_13, t_14, t_15);
r_314 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_16)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_17 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_18 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_19 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_20 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_21 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_17, t_18, t_19, t_20);
r_314 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_21)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_automation_automation_name_41922c09(v_22.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0;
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
v_27 = __f0;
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
v_29 = __f0.clone();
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
t_33 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_34 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_34, v_22.f_0.clone());
x_36 = { let mut __t = t_33; let __v = t_35; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_37 = v_11.f_2.f_0.clone();
t_38 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_37)) };
t_39 = k_std_set_singleton_448112f6(t_38);
t_40 = k_strata_kernel_rules_holds_any_eacfda35_u(a1.clone(), a2.f_1.clone(), t_39);
if (t_40) != 0 {
t_41 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_42 = v_11.f_2.f_0.clone();
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_41, t_42);
x_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_45 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_45) != 0 {
r_46 = k_strata_kernel_ledger_transaction_approva_8343325b_u(a2.f_1, v_11.f_4.clone(), v_11.f_5.clone());
} else {
r_46 = k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_48 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_48) != 0 {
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
} else {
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
t_111 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_112 = v_11.f_7.f_0.clone();
t_113 = __nm_bofs(((t_112) as i128));
t_114 = __nm_bdec(t_113);
t_115 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_111, t_114);
x_116 = { let mut __t = x_96; let __v = t_115; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_117 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_118 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_117);
if (t_118) != 0 {
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_121 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
t_124 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_125 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_124);
if (t_125) != 0 {
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_129 = x_116;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
} else {
t_150 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2.clone() };
t_151 = k_strata_kernel_holds_input_hash_829adf54_u(t_150, v_11.f_3.clone());
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_152 = __f0;
t_153 = __nm_seq(&*{v_152}, &*{v_11.f_8.clone()});
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
t_155 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_156 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_157 = k_strata_kernel_holds_decide_2123c8c5_u_k5398562b();
t_158 = k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46();
t_159 = __nm_cat(a4.f_0, &*{t_158});
t_160 = __nm_cat(t_157, &*{t_159});
t_161 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_131, t_155, t_156, t_160);
r_279 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_161)) };
} else {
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
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_189 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_190 = __f0;
r_204 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_191 = __f0;
v_192 = __f1;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_193 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_194 = __f0;
v_195 = __f1;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_196 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_197 = __f0;
v_198 = __f1;
v_199 = __f2;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_200 = __f0;
v_201 = __f1;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_202 = __f0;
r_204 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_203 = __f0;
r_204 = 0u8;
}
_ => {
__nm_trap();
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
t_207 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_208 = a1.f_5.f_23.clone();
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_210 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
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
v_215 = __f0;
t_216 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_216, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_217 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
{ let __nm_s = t_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_218 = __f0;
t_219 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_219, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_220 = __f0;
t_221 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
{ let __nm_s = v_220.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_223 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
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
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_227 = __f0;
v_228 = __f1;
t_229 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_229, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_230 = __f0;
t_231 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_231, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_232 = __f0;
v_233 = __f1;
t_234 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_234, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_235 = __f0;
t_236 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_236, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_237 = __f0;
v_238 = __f1;
v_239 = __f2;
t_240 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_240, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_241 = __f0;
v_242 = __f1;
t_243 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_243, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_244 = __f0;
t_245 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_245, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_246 = __f0;
t_247 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_247, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
_ => {
__nm_trap();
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
v_258 = __f0;
t_259 = k_strata_kernel_holds_decide_2123c8c5_u_k23b35884();
t_260 = k_strata_types_ErrorKind_eq_2f326402_u(v_258.f_0.clone(), t_259);
if (t_260) != 0 {
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_258)) };
} else {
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
}
r_281 = r_279;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_280 = __f0;
r_281 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_280)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
}
r_290 = r_282;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
}
r_292 = r_291;
}
r_293 = r_292;
}
r_297 = r_293;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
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
} else {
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
} else {
t_308 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_309 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_310 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_311 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_312 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_308, t_309, t_310, t_311);
r_313 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_312)) };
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

pub fn k_strata_kernel_holds_file_a8909d19_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldChange, mut a5: Tstrata_types_CapabilityName, mut a6: Tstd_Option_f944c8a9, mut a7: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut v_0: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut r_1: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_2: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_22: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>);
let mut t_28: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut x_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_38: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_39: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_40: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut x_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_43: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_46: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut r_47: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut x_48: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_HeldOperationId>> = Arc::new(Vec::new());
let mut t_50: u64 = 0u64;
let mut t_51: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut x_55: u64 = 0u64;
let mut t_56: u8 = 0u8;
let mut r_57: u64 = 0u64;
let mut x_58: u64 = 0u64;
let mut t_59: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>);
let mut t_79: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut x_81: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: u64 = 0u64;
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Tstrata_types_Result_07e2054f = Tstrata_types_Result_07e2054f::__nm_zero();
let mut v_88: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_89: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_90: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut r_91: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut x_92: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut t_93: i64 = 0i64;
let mut t_94: Big = Big::default();
let mut t_95: i64 = 0i64;
let mut t_96: Big = Big::default();
let mut x_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: u8 = 0u8;
let mut t_100: Big = Big::default();
let mut t_101: u8 = 0u8;
let mut r_102: Big = Big::default();
let mut r_103: Big = Big::default();
let mut x_104: Big = Big::default();
let mut t_105: i64 = 0i64;
let mut x_106: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Big = Big::default();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_124: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_125: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_126: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_127: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_128: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_129: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_130: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_131: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_132: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_133: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_135: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_136: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_137: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_138: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_139: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_140: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_141: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_142: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_143: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_144: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_145: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_150: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_151: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_1 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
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
__nm_Tstrata_types_Principal::C0 => {
t_3 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_4 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_5 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_6 = k_strata_kernel_holds_file_a8909d19_u_k28a4d935();
t_7 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_3, t_4, t_5, t_6);
r_151 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_8 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_9 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_10 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_11 = k_strata_kernel_holds_file_a8909d19_u_k28a4d935();
t_12 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_8, t_9, t_10, t_11);
r_151 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_12)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0.clone();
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
v_18 = __f0.clone();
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
t_21 = a1.f_5.f_23.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_23 = k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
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
t_32 = k_strata_kernel_holds_file_a8909d19_u_k333c4262();
t_33 = k_strata_kernel_holds_file_a8909d19_u_ka3a622f3();
t_34 = __nm_bdec(x_29);
t_35 = k_strata_kernel_holds_file_a8909d19_u_k198988e5();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_32, t_33, t_36);
r_145 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_37)) };
} else {
t_38 = k_strata_kernel_holds_intent_of_c57e0e9d(a4.clone());
t_39 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0.clone(), t_38, a2.clone(), a3);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_40 = __f0;
x_41 = k_std_array_concat_a022c4f7_u(x_17, v_40.f_3);
t_42 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2 };
t_43 = k_strata_kernel_holds_input_hash_829adf54_u(t_42, a4.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_44 = __f0;
t_45 = a1.f_5.f_23.clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_47 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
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
v_88 = __f0;
r_91 = v_88;
}
__nm_Tstrata_types_Result_07e2054f::C1(__f0) => {
v_89 = __f0;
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
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_126 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_125 = __f0.clone();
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
v_143 = __f0;
r_144 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
}
r_150 = r_145;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
}
_ => {
__nm_trap();
}
}
}
return r_151;
}

pub fn k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_HeldChange) -> u8 {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_4: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_7: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_14: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_16: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_25: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_26: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_27: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_28: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_29: u64 = 0u64;
let mut r_30: u8 = 0u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
t_3 = a0.f_5.f_12;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_086d788b_u(t_5, v_4, v_0);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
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
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_30 = 0u8;
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_30 = 0u8;
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_30 = 0u8;
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_30 = 0u8;
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_30 = 0u8;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_30 = 0u8;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_22 = __f0;
v_23 = __f1;
v_24 = __f2;
r_30 = 0u8;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
v_29 = __f4;
r_30 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

pub fn k_strata_kernel_holds_pending_for_0743032f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_HeldOperation>> {
let mut t_0: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_1: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>);
let mut t_24: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstrata_types_HeldOperation>> = Arc::new(Vec::new());
t_0 = a0.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_25 = k_strata_kernel_holds_pending_for_0743032f_u_kc7eadf43();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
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
let mut t_3: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_6: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_11: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_14: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
t_3 = k_strata_kernel_holds_pending_for_0743032f_u_kad29be3f();
t_4 = k_strata_types_HoldState_eq_953db6cf_u(a0.f_10, t_3);
t_6 = k_strata_types_Timestamp_cmp_e930263a_u(cp_5, a0.f_7);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_7 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_7 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_7 = 0u8;
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_u(mut a0: Tstrata_kernel_ledger_Replay, mut a1: i64, mut a2: u64) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut v_2: u64 = 0u64;
let mut r_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
t_0 = (((a0.f_0) == (a1)) as u8);
t_1 = (((a0.f_1) == (a2)) as u8);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_3 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_2 = __f0;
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
let mut t_0: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut t_1: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_12: i64 = 0i64;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_22: i64 = 0i64;
let mut t_23: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_24: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut r_25: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut v_26: u64 = 0u64;
let mut r_27: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.ledger.Replay.feed");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __nm_s = t_0.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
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
t_11 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_8)) };
r_25 = Tstrata_kernel_ledger_Replay { f_0: t_0.f_0, f_1: t_0.f_1, f_2: t_11, f_3: t_0.f_3 };
} else {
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
t_21 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_8)) };
r_24 = Tstrata_kernel_ledger_Replay { f_0: t_0.f_0, f_1: t_0.f_1, f_2: t_21, f_3: 1u8 };
} else {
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
v_26 = __f0.clone();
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
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3() -> Big { __nm_konst(10147012015776476911u64, "k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3", k_strata_kernel_ledger_Replay_feed_c7d8f452_u_kd220d0e3__nm_init) }

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b {
let mut x_0: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut x_1: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>);
let mut t_11: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut x_13: u64 = 0u64;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Tstd_Tuple2_9239d91d = Tstd_Tuple2_9239d91d::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_24: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_25: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_26: Big = Big::default();
let mut x_27: Big = Big::default();
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>);
let mut t_49: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut x_53: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d> = (Arc::new(|_p0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>);
let mut t_68: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut x_72: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_81: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_82: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_83: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_84: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: Tstrata_kernel_ledger_Anonymised = Tstrata_kernel_ledger_Anonymised::__nm_zero();
let mut t_87: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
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
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_4: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
t_3 = a0.f_1.f_1;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_4 = __f0;
{ let __nm_s = v_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_5 = __f0;
r_8 = k_strata_types_PrincipalId_eq_f32e258b_u(v_5, cp_6);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_7 = __f0;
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
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: u8 = 0u8;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
let mut t_30: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_31: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_32: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_33: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_35: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut r_38: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_39: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_40: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_41: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_45: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
t_30 = a0.f_1.f_0.clone();
t_31 = a0.f_1.f_1.clone();
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_37 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_32 = __f0;
{ let __nm_s = v_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_33 = __f0;
r_36 = k_strata_types_PrincipalId_eq_f32e258b_u(v_33, cp_34);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_35 = __f0;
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
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>);
let mut t_63: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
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
let mut v_57: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_59: u8 = 0u8;
let mut r_60: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
{ let __nm_s = a0.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
let mut v_75: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_78: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_79: u8 = 0u8;
let mut r_80: u8 = 0u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_80 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_75 = __f0;
{ let __nm_s = v_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_76 = __f0;
r_79 = k_strata_types_PrincipalId_eq_f32e258b_u(v_76, cp_77);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_78 = __f0;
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
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_2: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_3: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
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

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_LedgerPostingRequest>>, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut x_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_15: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Big = Big::default();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Big = Big::default();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_38: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut t_39: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut t_40: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut t_41: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut v_45: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut t_46: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_47: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_52: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut x_59: Tstrata_types_Result_4e089ef6 = Tstrata_types_Result_4e089ef6::__nm_zero();
let mut v_60: Tstd_Tuple4_fa92821b = Tstd_Tuple4_fa92821b::__nm_zero();
let mut t_61: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_62: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_65: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_66: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_77: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_78: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_79: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kdbf2fcc0();
t_1 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_ke5fcc0de();
t_2 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_k68110684();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_79 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_ledger_decide_intent_5ed19a96_u_kaa2a25aa();
t_6 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
x_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_9 = k_strata_kernel_ledger_holds_d112e576_u(v_4, a2.f_1.clone(), t_8);
if (t_9) != 0 {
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
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = a1[__nm_ix(t_42)].clone();
{ let __nm_s = t_40.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_4e089ef6::C0(__f0) => {
v_45 = __f0.clone();
t_46 = k_strata_kernel_ledger_post_after_999b81e7_u(a0.clone(), v_45.f_0.clone(), t_41, a2.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e2eba7b7::C0(__f0) => {
v_47 = __f0;
t_48 = k_std_array_concat_a6e108f0_u(v_45.f_0, v_47.f_0);
t_49 = k_std_array_concat_9aadabf5_u(v_45.f_1, v_47.f_1);
t_50 = k_std_array_concat_a022c4f7_u(v_45.f_2, v_47.f_3);
t_51 = { let mut __t = v_45.f_3; let __v = v_47.f_2; __nm_push("strata.kernel.ledger.decide_intent", &mut __t, __v); __t };
t_52 = Tstd_Tuple4_fa92821b { f_0: t_48, f_1: t_49, f_2: t_50, f_3: t_51 };
r_56 = Tstrata_types_Result_4e089ef6 { v: Arc::new(__nm_Tstrata_types_Result_4e089ef6::C0(t_52)) };
}
__nm_Tstrata_types_Result_e2eba7b7::C1(__f0) => {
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
v_57 = __f0.clone();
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
v_60 = __f0;
t_61 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C9(v_60.f_3)) };
t_62 = Tstrata_kernel_ledger_Decided { f_0: v_60.f_0, f_1: v_60.f_1, f_2: v_60.f_2, f_3: t_61 };
r_64 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_62)) };
}
__nm_Tstrata_types_Result_4e089ef6::C1(__f0) => {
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

pub fn k_strata_kernel_ledger_declarations_91c22ab5(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_LedgerDeclarations {
let mut v_0: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut r_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_1 = k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5();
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

fn k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5__nm_init() -> Tstrata_types_LedgerDeclarations {
let mut t_0: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_1: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
t_0 = k_std_map_empty_51f5c724();
t_1 = k_std_map_empty_80467b7b();
t_2 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
return Tstrata_types_LedgerDeclarations { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5() -> Tstrata_types_LedgerDeclarations { __nm_konst(13370446059208605495u64, "k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5", k_strata_kernel_ledger_declarations_91c22ab5_kc5a9dfd5__nm_init) }

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_0: u32 = 0u32;
let mut t_1: u32 = 0u32;
let mut t_2: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_3: u32 = 0u32;
let mut x_4: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_5: u32 = 0u32;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_8: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_11: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_0 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_1 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_2 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_0, t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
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
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_1 = k_strata_kernel_ledger_entries_of_8fb5aec8_u_k9dc1f81d();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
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

pub fn k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(mut a0: u8) -> i64 {
return (86400000u64 as i64);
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
let mut t_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
t_0 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a0.f_0.clone(), a1);
t_1 = ((a0.f_1) as i64);
t_2 = ((0u64 as i64)).wrapping_sub(t_1);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(a0.f_0, t_0, t_2);
}

pub fn k_strata_kernel_ledger_expiry_decide_3899c10b_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_14: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut x_15: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_16: i64 = 0i64;
let mut x_17: i64 = 0i64;
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Big = Big::default();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_31: u32 = 0u32;
let mut x_32: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_33: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_34: u8 = 0u8;
let mut v_35: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_36: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_38: u32 = 0u32;
let mut t_39: Big = Big::default();
let mut x_40: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Big = Big::default();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Big = Big::default();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut x_49: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_50: Tstd_Tuple3_801ba4cc = Tstd_Tuple3_801ba4cc::__nm_zero();
let mut t_51: Tstd_Tuple3_801ba4cc = Tstd_Tuple3_801ba4cc::__nm_zero();
let mut t_52: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut v_56: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerBucket) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerBucket| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerBucket) -> u8>);
let mut r_63: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_65: Tstd_Tuple4_e7ca5142 = Tstd_Tuple4_e7ca5142::__nm_zero();
let mut t_66: Tstd_Tuple4_e7ca5142 = Tstd_Tuple4_e7ca5142::__nm_zero();
let mut t_67: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_71: i64 = 0i64;
let mut x_72: i64 = 0i64;
let mut t_73: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_74: i64 = 0i64;
let mut x_75: i64 = 0i64;
let mut t_76: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_77: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_78: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_80: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_81: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_82: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_83: Arc<String> = Arc::new(String::new());
let mut t_84: u64 = 0u64;
let mut x_85: u64 = 0u64;
let mut x_86: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_87: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_88: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_89: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_90: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_94: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_95: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_96: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_98: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_99: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_100: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_101: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_102: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_103: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_104: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_105: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_106: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut x_107: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_108: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_109: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_110: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_111: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut r_114: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_115: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_116: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_117: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut x_118: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_119: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_120: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_122: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_123: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut x_124: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_125: Tstd_Tuple4_e7ca5142 = Tstd_Tuple4_e7ca5142::__nm_zero();
let mut x_126: Tstd_Tuple3_801ba4cc = Tstd_Tuple3_801ba4cc::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Big = Big::default();
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut x_132: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_133: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_135: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_136: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_137: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_138: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_140: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_141: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_142: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_143: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_148: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_156: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_157: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_158: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_159: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k614ec020();
t_1 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k206cf379();
t_2 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k13ebe046();
t_3 = k_strata_kernel_ledger_expiry_refuse_with_db919004_u(t_0, t_1, t_2);
r_159 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_ledger_expiry_may_expire_f039dac1_u(v_4.clone(), a3.f_1);
if (t_5) != 0 {
t_6 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u(v_4.f_5, a1.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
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
v_14 = __f0;
x_15 = k_strata_kernel_ledger_expiry_cutoff_598e452d_u(v_14.clone(), a3.f_3.clone());
x_16 = x_15.f_0;
x_17 = a2.f_0.clone();
t_18 = (((x_16) < (x_17)) as u8);
if (t_18) != 0 {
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
} else {
t_31 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
x_32 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C8(a1.clone(), x_17, t_31)) };
t_33 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(x_32.clone())) };
t_34 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_33);
if (t_34) != 0 {
{ let __nm_s = v_4.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_36 = k_strata_kernel_ledger_expiry_decide_3899c10b_u_k4a1707a7();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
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
} else {
t_138 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(x_32)) };
t_139 = k_strata_kernel_rules_insufficient_f1fa08ec(t_138);
r_140 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_139)) };
}
r_141 = r_140;
}
r_142 = r_141;
}
_ => {
__nm_trap();
}
}
}
r_158 = r_142;
} else {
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
}
_ => {
__nm_trap();
}
}
}
return r_159;
}

fn k_strata_kernel_ledger_expiry_decide_3899c10b_u_k03891537__nm_init() -> Tstd_Tuple3_801ba4cc {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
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
let mut t_58: i64 = 0i64;
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
t_58 = a0.f_0.f_0;
t_60 = (((t_58) <= (cp_59)) as u8);
t_61 = (((0u64) < (a0.f_1)) as u8);
return ((t_60) & (t_61));
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(mut a0: Arc<Vec<Tstrata_types_LedgerAccount>>, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut t_7: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut r_11: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_12: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_13: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut x_27: i64 = 0i64;
let mut x_28: i64 = 0i64;
let mut x_29: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_30: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_34: u8 = 0u8;
let mut r_35: u8 = 0u8;
let mut r_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut r_38: Big = Big::default();
let mut x_39: Big = Big::default();
let mut x_40: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut r_43: Big = Big::default();
let mut x_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut x_47: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_49: Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount> = (Arc::new(|_p0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>);
let mut t_50: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
t_0 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_k39d57fc5();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_2.f_2.clone(), a1.clone());
if (t_6) != 0 {
t_7 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(t_2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_12 = t_1;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_8 = __f0;
t_9 = (((v_8.f_0.clone()) <= (a2.f_0.clone())) as u8);
if (t_9) != 0 {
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
t_32 = (((x_28) < (x_27)) as u8);
if (t_32) != 0 {
r_35 = 0u8;
} else {
t_33 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(x_29, x_30);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_34 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_34 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_34 = 0u8;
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
if (r_36) != 0 {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_1 = __nm_bofs(((a0.f_0) as i128));
t_2 = __nm_bdec(t_1);
return __nm_cat(t_0, &*{t_2});
}

pub fn k_strata_kernel_ledger_expiry_may_expire_f039dac1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_2: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut x_3: u8 = 0u8;
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_5: u8 = 0u8;
t_0 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_1 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_0)) };
t_2 = k_std_set_singleton_448112f6(t_1);
x_3 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1.clone(), t_2);
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_5 = x_3;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_4 = __f0;
r_5 = x_3;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_b2614e51 {
let mut v_0: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut r_7: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_8: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b775134::C0 => {
r_8 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d();
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_0 = __f0;
t_1 = __nm_bofu((((v_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_7 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5_k02edd43d();
} else {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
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
let mut t_0: i64 = 0i64;
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: Big = Big::default();
let mut t_11: i64 = 0i64;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut x_14: i64 = 0i64;
let mut x_15: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut x_19: i64 = 0i64;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut x_23: i64 = 0i64;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: i64 = 0i64;
let mut x_28: i64 = 0i64;
let mut t_29: i64 = 0i64;
let mut t_30: i64 = 0i64;
let mut t_31: i64 = 0i64;
let mut r_32: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
t_0 = k_strata_kernel_ledger_expiry_HOUR_MS_77d697b1(0u8);
t_1 = (a2).wrapping_mul(t_0);
t_2 = (a1.f_0).wrapping_add(t_1);
r_32 = Tstrata_types_Timestamp { f_0: t_2 };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
t_3 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_4 = (a2).wrapping_mul(t_3);
t_5 = (a1.f_0).wrapping_add(t_4);
r_32 = Tstrata_types_Timestamp { f_0: t_5 };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
t_6 = (a2).wrapping_mul((7u64 as i64));
t_7 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_8 = (t_6).wrapping_mul(t_7);
t_9 = (a1.f_0).wrapping_add(t_8);
r_32 = Tstrata_types_Timestamp { f_0: t_9 };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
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

pub fn k_strata_kernel_ledger_header_of_0af356f5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_1: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_1 = k_strata_kernel_ledger_header_of_0af356f5_u_k1d549843();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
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

pub fn k_strata_kernel_ledger_holds_d112e576_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_u(mut a0: Tstrata_types_TenantId, mut a1: Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_9: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_strata_kernel_ledger_intent_needs_b95cc166_u_kd1f820c5();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.intent_needs");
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
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_1: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_2: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_4: u8 = 0u8;
let mut v_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_6: u8 = 0u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3.clone())) };
t_1 = k_strata_kernel_ledger_may_read_98ad4855_u(a0.clone(), a1.clone(), t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_4 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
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

pub fn k_strata_kernel_ledger_may_read_98ad4855_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Option_fa0a2375) -> Tstrata_types_Result_691c0f6f {
let mut x_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_4: u8 = 0u8;
let mut r_5: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut r_6: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut r_7: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
x_0 = k_strata_kernel_ledger_policy_bounded_285f5a72_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_2 = k_strata_kernel_ledger_holds_d112e576_u(a0, a1.clone(), t_1);
if (t_2) != 0 {
if (x_0) != 0 {
r_3 = k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de();
} else {
r_3 = k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5();
}
r_7 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(r_3)) };
} else {
if (x_0) != 0 {
r_6 = k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a();
} else {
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
let mut t_0: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
t_0 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3() -> Tstrata_types_Result_691c0f6f { __nm_konst(14712566402968681144u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3", k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5() -> Tstrata_kernel_ledger_Reach { __nm_konst(868762527646771696u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5", k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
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
let mut t_0: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
t_0 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a() -> Tstrata_types_Result_691c0f6f { __nm_konst(16170728760046858104u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a", k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a__nm_init) }

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_LedgerOwner) -> u8 {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_1: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_2: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut v_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a2)) };
t_1 = k_strata_kernel_ledger_may_read_98ad4855_u(a0, a1, t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_2 = __f0;
r_4 = 1u8;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_3 = __f0;
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_own_owner_6b1aac48(mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3847f1f4 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_2: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_2 = k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9();
}
__nm_Tstrata_types_Principal::C1 => {
r_2 = k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
t_1 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_0)) };
r_2 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_1)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_ledger_own_owner_6b1aac48_kad1cbbc9__nm_init() -> Tstrata_types_Result_3847f1f4 {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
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
let mut v_0: u32 = 0u32;
let mut r_1: u32 = 0u32;
let mut x_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Big = Big::default();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_18: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut r_19: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_1 = a1;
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
x_2 = r_1;
t_3 = (((x_2) == (0u32)) as u8);
if (t_3) != 0 {
t_4 = k_strata_kernel_ledger_page_d6bef7f7_u_k9e530cf6();
t_5 = k_strata_kernel_ledger_page_d6bef7f7_u_k83076c0c();
t_6 = k_strata_kernel_ledger_page_d6bef7f7_u_k15c222fd();
t_7 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_4, t_5, t_6);
r_19 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_7)) };
} else {
t_8 = (((a2) < (x_2)) as u8);
if (t_8) != 0 {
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
let mut t_109: u8 = 0u8;
t_109 = (((cp_108.f_1) < (a0.f_1)) as u8);
return ((t_109) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_115(mut cp_116: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_117: u8 = 0u8;
let mut t_118: u8 = 0u8;
t_117 = (((cp_116.f_1) < (a0.f_1)) as u8);
t_118 = ((t_117) ^ (1u8));
return ((t_118) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_128(mut cp_129: Tstrata_types_LedgerUnit, mut cp_131: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_130: u8 = 0u8;
let mut t_132: u8 = 0u8;
t_130 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_2, cp_129);
t_132 = k_strata_types_LedgerScope_eq_0e7e183a_u(a0.f_3, cp_131);
return ((t_130) & (t_132));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_142(mut cp_143: Tstrata_types_LedgerOrder, mut cp_144: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_145: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_146: u8 = 0u8;
t_145 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_143, a0, cp_144);
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_146 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_146 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_146 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_146;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_152(mut cp_153: Tstrata_types_LedgerOrder, mut cp_154: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_155: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_156: u8 = 0u8;
t_155 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_153, a0, cp_154);
{ let __nm_s = t_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_156 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_156 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_156 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_156) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_236(mut cp_237: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_237);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_247(mut cp_248: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_249: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_250: u8 = 0u8;
t_249 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_248);
{ let __nm_s = t_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_250 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_250 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_250 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_250;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_256(mut cp_257: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_258: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_259: u8 = 0u8;
t_258 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_257);
{ let __nm_s = t_258;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_259 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_259 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_259 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_259) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_275(mut cp_276: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_276);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_286(mut cp_287: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_288: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_289: u8 = 0u8;
t_288 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_287);
{ let __nm_s = t_288;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_289 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_289 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_289 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_289;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_295(mut cp_296: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_297: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_298: u8 = 0u8;
t_297 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_296);
{ let __nm_s = t_297;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_298 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_298 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_298 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_298) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_35(mut cp_36: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return (((a0.f_1) == (cp_36.f_1)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_46(mut cp_47: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_48: u8 = 0u8;
t_48 = (((cp_47.f_1) < (a0.f_1)) as u8);
return ((t_48) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_54(mut cp_55: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
t_56 = (((cp_55.f_1) < (a0.f_1)) as u8);
t_57 = ((t_56) ^ (1u8));
return ((t_57) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_72(mut cp_73: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_74: u64 = 0u64;
let mut r_75: u8 = 0u8;
{ let __nm_s = cp_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_75 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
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

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83();
}

fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger"));
}

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83() -> Arc<String> { __nm_konst(4619643640481265423u64, "k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83", k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab_ke7b03d83__nm_init) }

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_fa0a2375, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
let mut v_0: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_0 = __f0.clone();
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
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_13: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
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
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_2 = __f0;
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0;
r_4 = 1u8;
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_u(mut a0: Tstrata_types_Principal, mut a1: Tstd_Option_fa0a2375) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_2 = __f0;
r_4 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0, v_2);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_3 = __f0;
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
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerUnit, mut a4: Tstrata_types_Record) -> u8 {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_2: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_3: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_6: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
let mut t_7: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_8: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_9: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_10: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_11: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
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
let mut t_0: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
t_0 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C0) };
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_0)) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464() -> Tstrata_types_Resource { __nm_konst(501351454029019671u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464", k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464__nm_init) }

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac() -> Tstd_Option_af2ab5ca { __nm_konst(8107343232937582068u64, "k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac", k_strata_kernel_ledger_policy_permitted_b49f4633_u_kfae456ac__nm_init) }

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(mut a0: Tstd_Option_fa0a2375, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<String>, mut a3: Tstd_Option_7a827052) -> Tstrata_types_Record {
let mut t_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_4: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_20: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_26: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: i64 = 0i64;
let mut t_40: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_44: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_46: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_47: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_49: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_50: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_51: i64 = 0i64;
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_53: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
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
v_12 = __f0.clone();
{ let __nm_s = v_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_13 = __f0;
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_13.f_0)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_14 = __f0;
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
v_20 = __f0;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_21 = __f0;
r_23 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k73c1a128();
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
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
let mut v_0: Arc<String> = Arc::new(String::new());
let mut r_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1 = k_strata_kernel_ledger_policy_text_or_null_20ec376e_k95427b46();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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

pub fn k_strata_kernel_ledger_posting_needs_ea575041_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut x_1: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_4: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_7: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_10: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_11: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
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

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_u(mut a0: Tstrata_types_LedgerOrder, mut a1: Tstrata_types_LedgerAccount, mut a2: Tstrata_types_LedgerAccount) -> Tstd_Ordering {
let mut r_0: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>);
let mut t_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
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

pub fn k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040();
}

fn k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger_max_transaction_legs"));
}

pub fn k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040() -> Arc<String> { __nm_konst(525229090378082263u64, "k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040", k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4_kb0c4f040__nm_init) }

pub fn k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f();
}

fn k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f__nm_init() -> Arc<String> {
return Arc::new(String::from("transfer"));
}

pub fn k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f() -> Arc<String> { __nm_konst(1712377295300515633u64, "k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f", k_strata_kernel_ledger_transaction_TRANSFE_fbb90de0_k2d46208f__nm_init) }

pub fn k_strata_kernel_ledger_transaction_approva_8343325b_u(mut a0: Tstrata_types_Principal, mut a1: Tstrata_types_PrincipalId, mut a2: Tstd_Option_1e1b3699) -> Tstd_Option_6699705b {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_3: u8 = 0u8;
let mut x_4: u8 = 0u8;
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_9: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_10: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_10 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4();
}
__nm_Tstrata_types_Principal::C1 => {
r_10 = k_strata_kernel_ledger_transaction_approva_8343325b_u_kdcd3b8a4();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
t_1 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0.clone(), a1);
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
__nm_trap();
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
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut x_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_24: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_25: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_33: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_36: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_37: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k4af353d3();
t_1 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k41e3e29e();
t_2 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kd2b89649();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_37 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_kc215f79e();
t_6 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
x_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_9 = k_strata_kernel_ledger_holds_d112e576_u(v_4, a2.f_1.clone(), t_8);
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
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
t_23 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u_k9386a8f5();
x_24 = k_strata_kernel_ledger_transaction_post_9fd77b34_u(a0, t_23, a1, a2);
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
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
let mut x_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut r_2: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_3: Big = Big::default();
let mut x_4: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_7: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
x_0 = __nm_bofu((((a0.f_4.len() as u64)) as u128));
t_1 = __nm_ble(x_0, a1.clone());
if (t_1) != 0 {
__nm_fail("strata.kernel.ledger_transaction.leg_request", &*{Arc::new(String::from("index out of bounds"))});
r_7 = r_2;
} else {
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
let mut x_0: Big = Big::default();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut x_2: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_4: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
let mut v_5: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut v_6: u8 = 0u8;
let mut v_7: i64 = 0i64;
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut r_10: Big = Big::default();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: i64 = 0i64;
let mut v_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_15: Big = Big::default();
let mut v_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Big = Big::default();
x_0 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_1 = k_strata_kernel_ledger_transaction_MAX_LEG_3b6b1af4(0u8);
x_2 = Tstrata_types_SettingId { f_0: t_1 };
t_3 = k_strata_kernel_ledger_transaction_max_leg_0f091deb_ka7620fdd();
x_4 = k_strata_kernel_settings_resolve_93b8e592_u(a0, t_3, x_2);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f4719800::C0(__f0) => {
v_5 = __f0;
{ let __nm_s = v_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_15 = x_0;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_6 = __f0;
r_15 = x_0;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_7 = __f0;
t_8 = ((((2u64 as i64)) <= (v_7)) as u8);
if (t_8) != 0 {
t_9 = __nm_bofs(((v_7) as i128));
r_10 = k_std_int_min_dc475d91_u(t_9, x_0);
} else {
r_10 = x_0;
}
r_15 = r_10;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_11 = __f0;
r_15 = x_0;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_12 = __f0;
r_15 = x_0;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_13 = __f0;
r_15 = x_0;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_14 = __f0;
r_15 = x_0;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_f4719800::C1(__f0) => {
v_16 = __f0;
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
let mut t_0: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ledger_transaction_post_9fd77b34_u_k660c0a9a();
return k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(a0, a1, a2, t_0, a3);
}

pub fn k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_5: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_7: u8 = 0u8;
let mut x_8: u8 = 0u8;
let mut x_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut x_16: u8 = 0u8;
let mut x_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut x_26: u8 = 0u8;
let mut x_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: u8 = 0u8;
let mut x_30: u8 = 0u8;
let mut t_31: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_34: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_37: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_40: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut x_43: Arc<Vec<Tstd_Tuple2_df812b3d>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_46: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut r_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut v_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut r_62: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_63: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_64: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_75: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_76: Big = Big::default();
let mut x_77: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_78: Big = Big::default();
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: u8 = 0u8;
let mut t_92: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_98: Tstd_Map_3b03a0d5 = Tstd_Map_3b03a0d5::__nm_zero();
let mut t_99: Tstd_Map_3b03a0d5 = Tstd_Map_3b03a0d5::__nm_zero();
let mut t_100: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_101: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_104: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_105: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_106: Big = Big::default();
let mut v_107: i128 = 0i128;
let mut r_108: i128 = 0i128;
let mut x_109: i128 = 0i128;
let mut t_110: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_111: i64 = 0i64;
let mut t_112: i128 = 0i128;
let mut t_113: i128 = 0i128;
let mut x_114: Tstd_Map_3b03a0d5 = Tstd_Map_3b03a0d5::__nm_zero();
let mut t_115: Arc<Vec<Tstd_Tuple2_ac3356df>> = Arc::new(Vec::new());
let mut t_116: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut t_117: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut t_118: Tstd_Tuple2_ac3356df = Tstd_Tuple2_ac3356df::__nm_zero();
let mut t_119: u64 = 0u64;
let mut t_120: u64 = 0u64;
let mut t_122: Big = Big::default();
let mut t_123: i128 = 0i128;
let mut t_124: u8 = 0u8;
let mut t_125: u8 = 0u8;
let mut r_126: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut v_127: Tstd_Tuple2_ac3356df = Tstd_Tuple2_ac3356df::__nm_zero();
let mut r_128: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut x_129: Tstd_Option_1f3dced6 = Tstd_Option_1f3dced6::__nm_zero();
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Big = Big::default();
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_140: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: u8 = 0u8;
let mut t_144: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_145: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut x_146: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_147: u8 = 0u8;
let mut x_148: Arc<String> = Arc::new(String::new());
let mut t_149: Big = Big::default();
let mut t_150: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_151: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_153: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_154: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_155: Tstd_Tuple2_ac3356df = Tstd_Tuple2_ac3356df::__nm_zero();
let mut t_156: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Big = Big::default();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_169: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_170: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_171: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_172: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut v_175: Arc<String> = Arc::new(String::new());
let mut r_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_179: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_180: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kae11c0bd();
t_1 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k7793f98b();
t_2 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd13a4699();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_180 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0.clone();
x_5 = a4.f_1.clone();
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_6 = __f0;
r_7 = 1u8;
}
_ => {
__nm_trap();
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
t_90 = Big::S(2i64);
t_91 = __nm_blt(x_78.clone(), t_90);
if (t_91) != 0 {
t_92 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k64e00645();
t_93 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k923dc2be();
t_94 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k3fb9164b();
t_95 = __nm_bdec(x_78);
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(x_75, t_92, t_93, t_96);
r_170 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_97)) };
} else {
t_98 = k_std_map_empty_b6f6ac35();
t_99 = t_98;
t_101 = 0u64;
t_102 = (x_77.len() as u64);
'l_L_103: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with");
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
t_106 = Big::S(0i64);
if (((__nm_blt(t_106.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_106.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_transaction.post_with", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_108 = ((__nm_btos(t_106)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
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
if ((((t_119) >= (t_120)) as u8)) != 0 {
break 'l_L_121;
} else {
}
t_118 = t_115[__nm_ix(t_119)].clone();
{ let __nm_s = t_117.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1f3dced6::C0 => {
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
v_127 = __f0.clone();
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
t_144 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4cdbf3df();
r_145 = Tstd_Tuple2_4e3a805f { f_0: t_144, f_1: x_140 };
}
x_146 = r_145;
{ let __nm_s = x_146.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_147 = __f0;
x_148 = k_strata_kernel_ledger_transaction_transac_cf4ff49c_u(v_4.f_0, a2.clone());
t_149 = Big::S(0i64);
t_150 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k38693182();
t_151 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k4df5468c();
t_152 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_ka1ae19af();
r_154 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u(x_148, x_78, x_17, a4, a3, a2, a1, a0, t_149, x_146.f_1, t_150, t_151, t_152);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
}
r_179 = r_171;
} else {
t_172 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k639fe1f7();
t_173 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_k00395eb4();
t_174 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kd1492448();
{ let __nm_s = x_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_176 = k_strata_kernel_ledger_transaction_post_wi_6fd4d606_u_kf686a9d9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
}
_ => {
__nm_trap();
}
}
}
return r_180;
}

pub fn k_strata_kernel_ledger_transaction_post_wi_722a3995_u(mut a0: Arc<String>, mut a1: Big, mut a2: Arc<String>, mut a3: Tstrata_types_Context, mut a4: Arc<Vec<Tstd_Option_dc91a3d8>>, mut a5: Tstrata_types_LedgerTransaction, mut a6: Arc<Vec<Tstrata_types_DeltaOp>>, mut a7: Tstrata_types_State, mut a8: Big, mut a9: Arc<Vec<Tstrata_types_Check>>, mut a10: Arc<Vec<Tstrata_types_DeltaOp>>, mut a11: Arc<Vec<Tstrata_types_EventBody>>, mut a12: Arc<Vec<Tstrata_types_LedgerPostingResult>>) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: u8 = 0u8;
let mut x_1: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut r_5: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_6: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_7: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut x_8: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_10: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_11: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut r_29: Big = Big::default();
let mut x_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut x_37: u8 = 0u8;
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_45: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_46: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut r_47: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_48: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Arc<String> = Arc::new(String::new());
let mut tcp_a3: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut tcp_a4: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
let mut tcp_a5: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut tcp_a6: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut tcp_a7: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut tcp_a8: Big = Big::default();
let mut tcp_a9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut tcp_a10: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut tcp_a11: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut tcp_a12: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with/loop0");
t_0 = __nm_blt(a8.clone(), a1.clone());
if (t_0) != 0 {
x_1 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a5.clone(), a8.clone());
t_2 = __nm_bofu((((a4.len() as u64)) as u128));
t_3 = __nm_blt(a8.clone(), t_2);
if (t_3) != 0 {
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
t_22 = Big::S(0i64);
t_23 = t_22;
t_25 = 0u64;
t_26 = (a12.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.ledger_transaction.post_with/loop0");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = a12[__nm_ix(t_25)].clone();
if (t_24.f_2) != 0 {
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
t_38 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e7989d8();
t_39 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6ade4874();
t_40 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_k6e9904e7();
t_41 = __nm_cat(t_40, &*{a2});
t_42 = k_strata_kernel_ledger_transaction_post_wi_722a3995_u_kd3c9f68e();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a9, t_38, t_39, t_43);
r_47 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_44)) };
} else {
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
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut x_3: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_4: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_5: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_15: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_19: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut x_22: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut x_26: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_35: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_36: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_39: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_40: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_41: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_42: Arc<String> = Arc::new(String::new());
let mut v_43: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_44: u64 = 0u64;
let mut v_45: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_46: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_47: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut v_50: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_51: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_53: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_54: u8 = 0u8;
let mut v_55: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_56: u8 = 0u8;
let mut r_57: u8 = 0u8;
let mut x_58: u8 = 0u8;
let mut x_59: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut x_62: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_63: u64 = 0u64;
let mut x_64: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_65: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_66: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut v_69: u64 = 0u64;
let mut r_70: u8 = 0u8;
let mut t_71: i64 = 0i64;
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut r_79: u8 = 0u8;
let mut x_80: u8 = 0u8;
let mut t_81: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Big = Big::default();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_99: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_100: Big = Big::default();
let mut t_113: Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg> = (Arc::new(|_p0: Big| -> Tstrata_types_LedgerLeg { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstrata_types_LedgerLeg>);
let mut t_114: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_115: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_117: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstd_Option_dc91a3d8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstd_Option_dc91a3d8>);
let mut t_118: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
let mut t_119: u64 = 0u64;
let mut t_120: u64 = 0u64;
let mut x_122: Arc<Vec<Tstd_Option_dc91a3d8>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_124: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_126: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut v_127: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_128: u8 = 0u8;
let mut t_129: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_130: u64 = 0u64;
let mut t_131: u64 = 0u64;
let mut t_133: u8 = 0u8;
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: u8 = 0u8;
let mut t_136: u8 = 0u8;
let mut x_137: u8 = 0u8;
let mut t_139: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_140: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_142: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_150: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_151: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_152: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_153: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_154: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut r_155: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<String> = Arc::new(String::new());
let mut tcp_a4: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut tcp_a5: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut tcp_a6: Arc<String> = Arc::new(String::new());
let mut tcp_a7: Arc<String> = Arc::new(String::new());
let mut tcp_a8: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut tcp_a9: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut tcp_a10: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut tcp_a11: Big = Big::default();
let mut tcp_a12: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
t_0 = __nm_blt(a11.clone(), a1.clone());
if (t_0) != 0 {
t_1 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(a8.clone(), a11.clone());
t_2 = k_strata_kernel_ledger_scope_text_dc8db58d(t_1.f_6);
x_3 = k_strata_kernel_ledger_account_id_baae09fe_u(a4.clone(), t_1.f_0, t_1.f_1, t_2);
x_4 = k_strata_kernel_ledger_entry_by_key_023798ef_u(a10.clone(), a9.clone(), x_3, t_1.f_3);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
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
x_22 = Tstrata_types_LedgerTransaction { f_0: a8.f_0.clone(), f_1: a7.clone(), f_2: a8.f_2, f_3: a8.f_3.clone(), f_4: a8.f_4 };
t_23 = Big::S(0i64);
t_24 = k_strata_kernel_ledger_transaction_leg_req_5228a446_u(x_22, t_23);
t_25 = k_strata_kernel_ledger_scope_text_dc8db58d(t_24.f_6);
x_26 = k_strata_kernel_ledger_account_id_baae09fe_u(a4, t_24.f_0, t_24.f_1, t_25);
t_27 = 0u8;
t_29 = 0u64;
t_30 = (a9.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = a9[__nm_ix(t_29)].clone();
if (t_27) != 0 {
r_57 = 1u8;
} else {
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_32 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_33 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_34 = __f0;
v_35 = __f1;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_36 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_39 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_46 = __f0;
r_54 = 0u8;
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_47 = __f0;
t_48 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_47.f_0, x_26.clone());
t_49 = __nm_seq(&*{v_47.f_3}, &*{t_24.f_3.clone()});
r_54 = ((t_48) & (t_49));
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_50 = __f0;
r_54 = 0u8;
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_51 = __f0;
v_52 = __f1;
v_53 = __f2;
r_54 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_55 = __f0;
r_56 = 0u8;
}
_ => {
__nm_trap();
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
v_65 = __f0;
{ let __nm_s = v_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_66 = __f0;
t_67 = ((x_58) ^ (1u8));
t_68 = __nm_seq(&*{v_66.f_4}, &*{a6.clone()});
{ let __nm_s = v_66.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_70 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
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
t_81 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka284d9c0();
t_82 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k69483649();
t_83 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_k54f0367f();
t_84 = __nm_cat(t_83, &*{a3});
t_85 = k_strata_kernel_ledger_transaction_reverse_814782e9_u_ka05c524c();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a0, t_81, t_82, t_86);
r_152 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_87)) };
} else {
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
v_124 = __f0;
t_125 = k_std_array_concat_a022c4f7_u(x_99, v_124.f_2);
t_126 = Tstrata_kernel_ledger_Decided { f_0: v_124.f_0, f_1: v_124.f_1, f_2: t_125, f_3: v_124.f_3 };
r_151 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(t_126)) };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
v_127 = __f0;
t_128 = 0u8;
t_130 = 0u64;
t_131 = (v_127.f_2.len() as u64);
'l_L_132: loop {
__nm_tick("strata.kernel.ledger_transaction.reverse_after/loop0");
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
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
v_153 = __f0;
r_154 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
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
let mut t_103: Big = Big::default();
let mut x_104: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_106: Big = Big::default();
let mut x_107: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_108: i64 = 0i64;
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: i64 = 0i64;
let mut t_112: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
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

pub fn k_strata_kernel_ledger_transaction_reverse_ee2962e6_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerTransaction, mut a3: Arc<String>, mut a4: Arc<String>, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_cbcfbeac {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_6: Arc<String> = Arc::new(String::new());
let mut x_7: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut x_8: Big = Big::default();
let mut x_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_12: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k30dca115();
t_1 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_k3aa021d3();
t_2 = k_strata_kernel_ledger_transaction_reverse_ee2962e6_u_ke8f8d462();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_12 = Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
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
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>);
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_4: Arc<dyn Fn(Tstrata_types_LedgerLeg) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerLeg| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLeg) -> Tstrata_types_Json>);
let mut t_5: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerLeg>>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_LedgerLeg>>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerLeg>>) -> Tstrata_types_Json>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstd_Tuple5_ded3a8a7 = Tstd_Tuple5_ded3a8a7::__nm_zero();
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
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
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut x_9: i64 = 0i64;
let mut x_10: u8 = 0u8;
let mut r_11: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut x_12: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut r_13: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut x_14: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut x_15: i64 = 0i64;
let mut x_16: i64 = 0i64;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_24: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>> = (Arc::new(|_p0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>>);
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_33: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut v_36: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_37: u8 = 0u8;
let mut t_38: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_39: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_41: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut v_42: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_43: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut r_44: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut x_45: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut v_46: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut v_47: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_48: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_49: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_50: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_51: Tstrata_types_LedgerTransferLimits = Tstrata_types_LedgerTransferLimits::__nm_zero();
let mut v_52: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_53: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_54: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_55: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_56: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Big = Big::default();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_66: i64 = 0i64;
let mut t_67: u8 = 0u8;
let mut t_68: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Big = Big::default();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Big = Big::default();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_80: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_81: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_91: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_92: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_93: i64 = 0i64;
let mut t_94: u8 = 0u8;
let mut t_95: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Big = Big::default();
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Big = Big::default();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_107: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_108: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Big = Big::default();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_117: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_118: i64 = 0i64;
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Big = Big::default();
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Big = Big::default();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_132: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_133: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Big = Big::default();
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_142: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_143: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_144: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_145: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_146: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_147: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_151: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_152: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_153: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_154: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_155: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Big = Big::default();
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_162: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_163: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
t_0 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_1 = Big::S(2i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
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
x_15 = x_12.f_2.f_0;
x_16 = x_14.f_2.f_0;
t_17 = ((((0u64 as i64)) <= (x_15)) as u8);
t_18 = (((x_16) <= ((0u64 as i64))) as u8);
t_19 = ((t_17) | (t_18));
if (t_19) != 0 {
t_20 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_21 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_22 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k7ccab8e9();
t_23 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_20, t_21, t_22);
t_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_23)) };
r_154 = Tstd_Tuple2_4e3a805f { f_0: t_24, f_1: a2 };
} else {
t_25 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(x_12.f_0, x_14.f_0.clone());
t_26 = { (Arc::new(move |_a0: Tstrata_types_LedgerScope| -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8> { k_strata_types_LedgerScope_eq_0e7e183a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerScope) -> Arc<dyn Fn(Tstrata_types_LedgerScope) -> u8>>) };
t_27 = k_std_Option_eq_bca0de28_u(t_26, x_12.f_3, x_14.f_3);
t_28 = ((t_25) & (t_27));
if (t_28) != 0 {
t_29 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_30 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_31 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kf83b8423();
t_32 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_29, t_30, t_31);
t_33 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_32)) };
r_153 = Tstd_Tuple2_4e3a805f { f_0: t_33, f_1: a2 };
} else {
{ let __nm_s = x_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_34 = __f0;
t_35 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_37 = k_std_map_has_364f4ccb_u(t_35, a0.f_6, v_34);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_36 = __f0;
r_37 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
t_38 = a0.f_5.f_15;
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_44 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b();
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_41 = k_std_map_get_45faa19e_u(t_40, v_39.f_0, x_14.f_1);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2aeaf5b::C0 => {
r_43 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_ke46bbf2b();
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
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
v_46 = __f0.clone();
{ let __nm_s = v_46.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_48 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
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
v_51 = __f0;
{ let __nm_s = v_51.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_53 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kcced1bd5();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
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
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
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
v_66 = __f0;
t_67 = (((v_66) < (x_16)) as u8);
if (t_67) != 0 {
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
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_93 = __f0;
t_94 = (((x_16) < (v_93)) as u8);
if (t_94) != 0 {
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
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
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
v_118 = __f0;
t_119 = (((v_118) < (x_16)) as u8);
if (t_119) != 0 {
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
}
_ => {
__nm_trap();
}
}
}
r_152 = r_146;
} else {
t_147 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kfe1b8cd4();
t_148 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_k6f2a8445();
t_149 = k_strata_kernel_ledger_transaction_transfe_95b95de9_u_kc7d8aecc();
t_150 = k_strata_kernel_ledger_transaction_refuse__b25948e7_u(a2.clone(), t_147, t_148, t_149);
t_151 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_150)) };
r_152 = Tstd_Tuple2_4e3a805f { f_0: t_151, f_1: a2 };
}
r_153 = r_152;
}
r_154 = r_153;
}
r_163 = r_154;
} else {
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

pub fn k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_kernel_ledger_Decided) -> Tstrata_kernel_operations_Run {
let mut v_0: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_3: u64 = 0u64;
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut v_7: u8 = 0u8;
let mut v_8: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut v_9: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u8 = 0u8;
let mut v_12: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_13: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_14: u64 = 0u64;
let mut v_15: u8 = 0u8;
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_18: u64 = 0u64;
let mut v_19: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_21: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_22: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_23: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry> = (Arc::new(|_p0: Tstrata_types_LedgerPostingResult| -> Tstrata_types_LedgerEntry { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPostingResult) -> Tstrata_types_LedgerEntry>);
let mut t_27: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_34: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_35: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_36: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_37: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_38: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_39: u64 = 0u64;
let mut r_40: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Output::C0 => {
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_0 = __f0;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C2 => {
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_1 = __f0;
v_2 = __f1;
v_3 = __f2;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
v_9 = __f3;
v_10 = __f4;
v_11 = __f5;
v_12 = __f6;
v_13 = __f7;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
v_22 = __f3;
v_23 = __f4;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C9(__f0) => {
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
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
r_40 = a0.f_16;
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
r_40 = a0.f_16;
}
_ => {
__nm_trap();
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
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_26: i64 = 0i64;
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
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
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_70: i64 = 0i64;
let mut t_71: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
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
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_92: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_94: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_115: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_116: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut r_120: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut x_121: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_122: u8 = 0u8;
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut r_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_137: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_138: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_140: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_141: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_142: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut v_146: u8 = 0u8;
let mut t_147: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_148: u8 = 0u8;
let mut t_149: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_150: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_153: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_154: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_155: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_156: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut x_157: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_158: u8 = 0u8;
let mut t_159: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_160: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_161: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_162: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_163: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_166: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_174: Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_21f6e423| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_21f6e423) -> u8>);
let mut t_175: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_176: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_177: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_178: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_179: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_180: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_183: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_184: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_185: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_186: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_187: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_188: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_189: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_190: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_191: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_192: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_193: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_194: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_ede6dc89_u(t_1, a0.f_7.clone(), v_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_116 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_3 = __f0;
{ let __nm_s = v_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_115 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka23af111();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_4 = __f0.clone();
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
__nm_Tstrata_types_Value::C2(__f0) => {
v_26 = __f0.clone();
t_27 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995();
t_28 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_29 = a0.f_2.f_0.clone();
t_30 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_31 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_32 = __nm_cat(a1.clone(), &*{t_31});
t_33 = __nm_cat(t_30, &*{t_32});
t_34 = __nm_cat(t_29, &*{t_33});
t_35 = __nm_cat(t_28, &*{t_34});
t_36 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351();
t_37 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871();
t_38 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3();
t_39 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_40 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = __nm_cat(t_38, &*{t_41});
t_43 = __nm_cat(v_0, &*{t_42});
t_44 = __nm_cat(t_37, &*{t_43});
t_45 = __nm_cat(a1.clone(), &*{t_44});
t_46 = __nm_cat(t_36, &*{t_45});
t_47 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_27, t_35, t_46);
r_115 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_47)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_48 = __f0.clone();
t_49 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995();
t_50 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_51 = a0.f_2.f_0.clone();
t_52 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_53 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_54 = __nm_cat(a1.clone(), &*{t_53});
t_55 = __nm_cat(t_52, &*{t_54});
t_56 = __nm_cat(t_51, &*{t_55});
t_57 = __nm_cat(t_50, &*{t_56});
t_58 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351();
t_59 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871();
t_60 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3();
t_61 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_62 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = __nm_cat(t_60, &*{t_63});
t_65 = __nm_cat(v_0, &*{t_64});
t_66 = __nm_cat(t_59, &*{t_65});
t_67 = __nm_cat(a1.clone(), &*{t_66});
t_68 = __nm_cat(t_58, &*{t_67});
t_69 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_49, t_57, t_68);
r_115 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_69)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_70 = __f0.clone();
t_71 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995();
t_72 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_73 = a0.f_2.f_0.clone();
t_74 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_75 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_76 = __nm_cat(a1.clone(), &*{t_75});
t_77 = __nm_cat(t_74, &*{t_76});
t_78 = __nm_cat(t_73, &*{t_77});
t_79 = __nm_cat(t_72, &*{t_78});
t_80 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351();
t_81 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871();
t_82 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3();
t_83 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_84 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1();
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = __nm_cat(t_82, &*{t_85});
t_87 = __nm_cat(v_0, &*{t_86});
t_88 = __nm_cat(t_81, &*{t_87});
t_89 = __nm_cat(a1.clone(), &*{t_88});
t_90 = __nm_cat(t_80, &*{t_89});
t_91 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_71, t_79, t_90);
r_115 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_91)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_92 = __f0.clone();
r_115 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k9fa5a7a8();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_93 = __f0.clone();
t_94 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k6c8ea995();
t_95 = k_strata_kernel_operations_Run_branch_92dcbb42_u_ka359e1ad();
t_96 = a0.f_2.f_0.clone();
t_97 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kab1850dc();
t_98 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kb046b052();
t_99 = __nm_cat(a1.clone(), &*{t_98});
t_100 = __nm_cat(t_97, &*{t_99});
t_101 = __nm_cat(t_96, &*{t_100});
t_102 = __nm_cat(t_95, &*{t_101});
t_103 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k08750351();
t_104 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k45e30871();
t_105 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k7eec2af3();
t_106 = k_strata_kernel_types_Value_kind_9a8444fc(v_3);
t_107 = k_strata_kernel_operations_Run_branch_92dcbb42_u_kd86257c1();
t_108 = __nm_cat(t_106, &*{t_107});
t_109 = __nm_cat(t_105, &*{t_108});
t_110 = __nm_cat(v_0, &*{t_109});
t_111 = __nm_cat(t_104, &*{t_110});
t_112 = __nm_cat(a1.clone(), &*{t_111});
t_113 = __nm_cat(t_103, &*{t_112});
t_114 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_94, t_102, t_113);
r_115 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_114)) };
}
_ => {
__nm_trap();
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
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = r_138[__nm_ix(t_143)].clone();
{ let __nm_s = t_141.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_146 = __f0.clone();
t_147 = k_strata_kernel_operations_Run_step_4a55c8be_u(t_141.f_1, t_142.clone());
{ let __nm_s = t_147.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_148 = __f0;
t_149 = k_strata_kernel_operations_Run_branch_92dcbb42_u_k1c8b141d();
r_154 = Tstd_Tuple2_5c75fa23 { f_0: t_149, f_1: t_147.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
v_155 = __f0.clone();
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
v_158 = __f0;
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
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_170: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_172: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_173: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_172 = k_std_map_keys_28cb092c(cp_171);
t_173 = k_std_set_of_array_7ceb5b19_u(t_170, t_172);
return k_std_set_has_d3ea80de_u(t_169, t_173, a0.f_0);
}

pub fn k_strata_kernel_operations_Run_find_493ed76d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_4: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_5: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: u8 = 0u8;
let mut v_8: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut t_10: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut t_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_17: u8 = 0u8;
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_20: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_21: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_22: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_23: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_24: u8 = 0u8;
let mut t_25: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut r_26: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_27: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_29: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_30: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_31: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_32: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_33: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut v_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut r_53: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_55: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_Result_ef3e8f43 = Tstrata_types_Result_ef3e8f43::__nm_zero();
let mut v_58: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_65: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_78: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_79: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_88: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_89: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_100: Big = Big::default();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_109: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_110: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Big = Big::default();
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_131: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_132: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_133: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_134: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_135: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_136: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_137: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_138: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_139: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_140: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_150: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_151: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
x_0 = a0.f_0.f_3.clone();
x_1 = a0.f_0.f_1.clone();
x_2 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
x_3 = a0.f_8.f_5.clone();
x_4 = x_3.f_1;
x_5 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(x_2.clone(), a2.clone());
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_has_603daa88_u(t_6, x_4, a2.clone());
if (t_7) != 0 {
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_operations_Run_find_493ed76d_u_k3d58a02a();
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.operations.Run.find");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ef3e8f43::C0(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_read_visible_in_a16c2a52_u(x_2.clone(), x_1.clone(), t_11.clone(), x_0.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_17 = __f0;
if (v_17) != 0 {
t_18 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_19 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_20 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_21 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2.clone())) };
t_22 = Tstrata_kernel_expr_Env { f_0: t_18, f_1: t_19, f_2: t_20, f_3: a0.f_7.clone(), f_4: x_0.clone(), f_5: x_1.clone(), f_6: a0.f_5.clone(), f_7: t_21 };
t_23 = k_strata_kernel_expr_holds_7b3c8b1f_u(a3.clone(), t_22);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_24 = __f0;
if (v_24) != 0 {
t_25 = { let mut __t = v_15; let __v = t_11.f_0; __nm_push("strata.kernel.operations.Run.find", &mut __t, __v); __t };
r_26 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(t_25)) };
} else {
r_26 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C0(v_15)) };
}
r_52 = r_26;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_27 = __f0;
t_28 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_29 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11.clone())) };
t_30 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_11)) };
t_31 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2.clone())) };
t_32 = Tstrata_kernel_expr_Env { f_0: t_28, f_1: t_29, f_2: t_30, f_3: a0.f_7.clone(), f_4: x_0.clone(), f_5: x_1.clone(), f_6: a0.f_5.clone(), f_7: t_31 };
t_33 = k_strata_kernel_rules_missing_error_4c4b271b_u(a3.clone(), t_32);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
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
t_44 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(a3.clone());
t_45 = k_strata_kernel_operations_Run_find_493ed76d_u_k91be2a11();
t_46 = __nm_cat(t_45, &*{v_27.f_0});
t_47 = __nm_cat(t_44, &*{t_46});
t_48 = __nm_cat(t_43, &*{t_47});
t_49 = __nm_cat(a1.clone(), &*{t_48});
r_51 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_34, t_42, t_49);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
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
v_54 = __f0;
r_55 = Tstrata_types_Result_ef3e8f43 { v: Arc::new(__nm_Tstrata_types_Result_ef3e8f43::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
v_56 = __f0.clone();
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
v_58 = __f0;
t_59 = __nm_bofu((((v_58.len() as u64)) as u128));
t_60 = Big::S(0i64);
t_61 = __nm_beq(t_59, t_60);
if (t_61) != 0 {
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
t_80 = __nm_bofu((((v_58.len() as u64)) as u128));
t_81 = Big::S(1i64);
t_82 = __nm_beq(t_80, t_81);
if (t_82) != 0 {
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
}
__nm_Tstrata_types_Result_ef3e8f43::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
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
} else {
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
let mut t_0: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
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

pub fn k_strata_kernel_operations_Run_finish_8c83633b_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_TenantState) -> Tstrata_types_TransitionResult {
let mut x_0: u64 = 0u64;
let mut t_1: Big = Big::default();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut x_4: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: u64 = 0u64;
let mut t_8: Big = Big::default();
let mut t_21: Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent> = (Arc::new(|_p0: Big| -> Tstrata_types_DomainEvent { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>);
let mut x_22: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>);
let mut t_25: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut x_29: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_30: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: Big = Big::default();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut x_35: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_36: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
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
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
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
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_3: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_4: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut x_5: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_6: u8 = 0u8;
let mut v_7: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_8: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_25: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_26: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
x_0 = a0.f_0.f_3.clone();
x_1 = a0.f_0.f_1.clone();
x_2 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
t_3 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(x_2)) };
x_4 = Tstrata_kernel_expr_Env { f_0: a0.f_6.clone(), f_1: a0.f_6.clone(), f_2: a0.f_6.clone(), f_3: a0.f_7.clone(), f_4: x_0, f_5: x_1, f_6: a0.f_5.clone(), f_7: t_3 };
x_5 = k_strata_kernel_expr_holds_7b3c8b1f_u(a2.clone(), x_4.clone());
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_6 = __f0;
r_26 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(v_6)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_rules_missing_error_4c4b271b_u(a2.clone(), x_4);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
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

pub fn k_strata_kernel_operations_Run_post_transa_471e04c4_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Arc<Vec<Tstrata_types_TenantOperationLeg>>, mut a3: Arc<String>, mut a4: Tstd_Option_28e54c83) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut t_1: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_37: u8 = 0u8;
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_60: i64 = 0i64;
let mut t_61: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut v_62: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_63: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_64: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_68: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_70: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
let mut v_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_72: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_74: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_75: Arc<String> = Arc::new(String::new());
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
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_98: i64 = 0i64;
let mut t_99: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_121: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_122: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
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
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_144: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_145: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_167: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_168: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_169: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_170: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_171: Tstrata_types_Result_facc47af = Tstrata_types_Result_facc47af::__nm_zero();
let mut v_172: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
let mut t_173: Arc<String> = Arc::new(String::new());
let mut v_174: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_175: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut v_178: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_179: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut r_180: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_184: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_185: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_186: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_187: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_188: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_189: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_190: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_191: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_192: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_193: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_194: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_195: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_196: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_197: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_198: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ke270d658();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.operations.Run.post_transaction");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_facc47af::C0(__f0) => {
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
v_14 = __f0;
{ let __nm_s = v_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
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
__nm_Tstrata_types_Value::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef();
t_39 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3();
t_40 = a0.f_2.f_0.clone();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = __nm_cat(t_43, &*{a1.clone()});
t_45 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029();
t_48 = __nm_bdec(v_6.f_0);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a();
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = __nm_cat(t_51, &*{a1.clone()});
t_53 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_types_Value_kind_9a8444fc(v_14);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_38, t_46, t_58);
r_167 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_59)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_60 = __f0.clone();
t_61 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_2.f_0);
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
v_62 = __f0;
t_63 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_2.f_2);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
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
__nm_Tstrata_types_Value::C3(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef();
t_77 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3();
t_78 = a0.f_2.f_0.clone();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = __nm_cat(t_81, &*{a1.clone()});
t_83 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029();
t_86 = __nm_bdec(v_6.f_0);
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = __nm_cat(t_89, &*{a1.clone()});
t_91 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51();
t_92 = __nm_cat(t_90, &*{t_91});
t_93 = k_strata_kernel_types_Value_kind_9a8444fc(v_14);
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c();
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_76, t_84, t_96);
r_167 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_97)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_98 = __f0.clone();
t_99 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef();
t_100 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3();
t_101 = a0.f_2.f_0.clone();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_104, &*{a1.clone()});
t_106 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376();
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029();
t_109 = __nm_bdec(v_6.f_0);
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = __nm_cat(t_112, &*{a1.clone()});
t_114 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51();
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = k_strata_kernel_types_Value_kind_9a8444fc(v_14);
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_99, t_107, t_119);
r_167 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_120)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef();
t_123 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3();
t_124 = a0.f_2.f_0.clone();
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d();
t_127 = __nm_cat(t_125, &*{t_126});
t_128 = __nm_cat(t_127, &*{a1.clone()});
t_129 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029();
t_132 = __nm_bdec(v_6.f_0);
t_133 = __nm_cat(t_131, &*{t_132});
t_134 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a();
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = __nm_cat(t_135, &*{a1.clone()});
t_137 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51();
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_types_Value_kind_9a8444fc(v_14);
t_140 = __nm_cat(t_138, &*{t_139});
t_141 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c();
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_122, t_130, t_142);
r_167 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_143)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_144 = __f0.clone();
t_145 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kcd7e2aef();
t_146 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kfbce8ff3();
t_147 = a0.f_2.f_0.clone();
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k9815b94d();
t_150 = __nm_cat(t_148, &*{t_149});
t_151 = __nm_cat(t_150, &*{a1.clone()});
t_152 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k030fd376();
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k05787029();
t_155 = __nm_bdec(v_6.f_0);
t_156 = __nm_cat(t_154, &*{t_155});
t_157 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_k2eb0011a();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = __nm_cat(t_158, &*{a1.clone()});
t_160 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_ka81a8b51();
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = k_strata_kernel_types_Value_kind_9a8444fc(v_14);
t_163 = __nm_cat(t_161, &*{t_162});
t_164 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kbb1aaa0c();
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_145, t_153, t_165);
r_167 = Tstrata_types_Result_facc47af { v: Arc::new(__nm_Tstrata_types_Result_facc47af::C1(t_166)) };
}
_ => {
__nm_trap();
}
}
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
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
v_172 = __f0;
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_173 = k_strata_kernel_operations_posting_key_1acdc483_u(a0.f_2.clone(), a0.f_3.clone(), a0.f_4.clone(), a1);
r_180 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_173)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_174 = __f0;
t_175 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), v_174);
{ let __nm_s = t_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_176 = __f0;
t_177 = k_strata_kernel_operations_reference_key_c7658476_u(a0.f_2.clone(), v_176, a1);
r_179 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_177)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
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
v_181 = __f0;
t_182 = a0.f_2.f_0.clone();
t_183 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kf18e6a66();
x_184 = Tstrata_types_LedgerTransaction { f_0: t_182, f_1: v_181, f_2: a3, f_3: t_183, f_4: v_172.f_1 };
t_185 = k_strata_kernel_operations_Run_ledger_stat_30f74622(a0.clone());
t_186 = k_strata_kernel_ledger_transaction_post_9fd77b34_u(t_185, a0.f_10.clone(), x_184, a0.f_0.clone());
{ let __nm_s = t_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
v_187 = __f0;
t_188 = k_strata_kernel_operations_Run_post_transa_471e04c4_u_kecd0f12f();
t_189 = k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(a0, v_187);
r_192 = Tstd_Tuple2_5c75fa23 { f_0: t_188, f_1: t_189 };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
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
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_73c56a23 = Tstd_Tuple2_73c56a23::__nm_zero();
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
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = k_strata_kernel_operations_Run_refused_79d8c18d_u_kb1cdaed7();
t_1 = k_strata_types_ErrorKind_eq_2f326402_u(a2.f_0.clone(), t_0);
if (t_1) != 0 {
r_20 = a2;
} else {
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

pub fn k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Arc<String>) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_3: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_4: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_20: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_21: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_33: u8 = 0u8;
let mut r_34: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Arc<String> = Arc::new(String::new());
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Arc<String> = Arc::new(String::new());
let mut v_43: Arc<String> = Arc::new(String::new());
let mut v_44: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_46: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_47: Arc<String> = Arc::new(String::new());
let mut v_48: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_49: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_51: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut r_53: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_54: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_71: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_72: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut t_73: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut t_75: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut t_76: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut t_77: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut v_81: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut v_83: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_84: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_85: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_86: Big = Big::default();
let mut t_87: i64 = 0i64;
let mut t_88: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_89: Tstrata_types_LedgerLeg = Tstrata_types_LedgerLeg::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut v_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_92: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut v_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_94: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut v_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_96: Tstrata_types_Result_32aef005 = Tstrata_types_Result_32aef005::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_101: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_102: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_105: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_106: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_107: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_109: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_110: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_111: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_112: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_113: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_114: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_115: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_116: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_117: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = a0.f_1.f_6.clone();
t_1 = k_strata_kernel_definitions_all_steps_a0492d2e(t_0);
t_2 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
v_22 = __f4;
v_23 = __f5;
v_24 = __f6;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
t_33 = k_std_eq_str_3d2bf7a2_u(v_29, a2.clone());
if (t_33) != 0 {
r_34 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C1(v_30)) };
} else {
r_34 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
r_51 = r_34;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
v_38 = __f3;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_43 = __f0;
v_44 = __f1;
v_45 = __f2;
v_46 = __f3;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
v_50 = __f3;
r_51 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_kfc554ba2();
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
v_52 = __f0.clone();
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
v_72 = __f0;
t_73 = k_strata_kernel_operations_Run_reference_t_44b88126_u(a0.clone(), a1.clone(), a3);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_k8f1f6bcf();
t_76 = t_75;
t_78 = 0u64;
t_79 = (v_72.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.operations.Run.reverse_transaction");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = v_72[__nm_ix(t_78)].clone();
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_32aef005::C0(__f0) => {
v_81 = __f0;
t_82 = k_strata_kernel_operations_Run_posting_own_66ce7d56_u(a0.clone(), a1.clone(), t_77.f_0);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3847f1f4::C0(__f0) => {
v_83 = __f0;
t_84 = k_strata_kernel_operations_Run_posting_sco_c0767987_u(a0.clone(), a1.clone(), t_77.f_2);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b9ac4ba::C0(__f0) => {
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
v_105 = __f0;
t_106 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u_ke8e8967d();
t_107 = k_strata_kernel_operations_Run_absorb_tran_a918e34a_u(a0, v_105);
r_110 = Tstd_Tuple2_5c75fa23 { f_0: t_106, f_1: t_107 };
}
__nm_Tstrata_types_Result_cbcfbeac::C1(__f0) => {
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
let mut t_0: Arc<Vec<Tstrata_types_LedgerLeg>> = Arc::new(Vec::new());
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
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_12: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Arc<String> = Arc::new(String::new());
let mut v_22: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_41: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_41 = k_strata_kernel_operations_Run_create_f82b0a67_u(a0, v_0, v_1, v_2);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
v_6 = __f3;
r_41 = k_strata_kernel_operations_Run_update_52cb69fd_u(a0, v_3, v_4, v_5, v_6);
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_41 = k_strata_kernel_operations_Run_delete_3da58a39_u(a0, v_7, v_8, v_9);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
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
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
r_41 = k_strata_kernel_operations_Run_reverse_2c634c88_u(a0, v_17, v_18, v_19, v_20);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
r_41 = k_strata_kernel_operations_Run_post_transa_471e04c4_u(a0, v_21, v_22, v_23, v_24);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
r_41 = k_strata_kernel_operations_Run_reverse_tra_5b521d22_u(a0, v_25, v_26, v_27, v_28);
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
r_41 = k_strata_kernel_operations_Run_find_493ed76d_u(a0, v_29, v_30, v_31, v_32);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_41 = k_strata_kernel_operations_Run_branch_92dcbb42_u(a0, v_33, v_34, v_35, v_36);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut x_5: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut x_6: u64 = 0u64;
let mut t_7: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_9: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_10: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut t_11: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_12: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut x_16: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_21: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_24: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_27: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = k_strata_kernel_operations_Run_write_setti_8792b78b_u_k1512adc0();
t_1 = __nm_cat(a1, &*{t_0});
t_2 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_1, a4);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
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
v_10 = __f0;
t_11 = a0.f_8;
t_13 = 0u64;
t_14 = (v_10.f_0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.operations.Run.write_setting");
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
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_10: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_c0967632 = Tstd_Tuple2_c0967632::__nm_zero();
let mut v_13: Tstrata_kernel_operations_Invoker = Tstrata_kernel_operations_Invoker::__nm_zero();
let mut t_14: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
let mut v_15: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_16: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut v_17: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_18: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_26: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_27: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut t_28: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut t_29: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut v_33: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_34: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_35: u8 = 0u8;
let mut v_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_39: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_8bc0bff1 = Tstrata_types_Result_8bc0bff1::__nm_zero();
let mut v_42: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_43: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_53: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_54: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
x_0 = a0.f_5.clone();
t_1 = k_strata_kernel_operations_operation_of_668aa93b_u(x_0, a3.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
t_2 = k_strata_kernel_operations_invoke_e24596bf_u_kccee727c();
t_3 = k_strata_kernel_operations_invoke_e24596bf_u_k28d2295d();
t_4 = k_strata_kernel_operations_invoke_e24596bf_u_ke146ca45();
t_5 = k_strata_kernel_operations_invoke_e24596bf_u_k69224b83();
t_6 = __nm_cat(t_5, &*{a3.f_0});
t_7 = k_strata_kernel_operations_refusal_7ee76be5_u(t_2, t_3, t_4, t_6);
r_54 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_8 = __f0;
x_9 = Tstrata_kernel_rules_Lookup { f_0: a0.clone(), f_1: a1.clone() };
x_10 = v_8.f_6.clone();
x_11 = k_strata_kernel_operations_invoke_e24596bf_u_kccee727c();
t_12 = k_strata_kernel_operations_stage_invoker_0c14e9a8_u(a0.clone(), a2.clone(), a3.clone(), v_8.clone(), a5.clone(), x_11);
{ let __nm_s = t_12.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6e16587e::C0(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_operations_stage_inputs_bb45d167_u(a3.clone(), v_8.clone(), a4, t_12.f_1);
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a5566697::C0(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_operations_stage_subject_4dc94d13_u(x_9.clone(), a2.clone(), a3.clone(), v_8.clone(), v_15.clone(), t_14.f_1);
{ let __nm_s = t_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_operations_stage_condition_fa9352fa_u(x_9, a2.clone(), a3.clone(), v_8.clone(), v_13.f_1.clone(), v_15.clone(), v_17.clone(), t_16.f_1);
{ let __nm_s = t_18.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_19 = __f0;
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
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_10[__nm_ix(t_30)].clone();
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8bc0bff1::C0(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_operations_Run_step_4a55c8be_u(v_33, t_29.clone());
{ let __nm_s = t_34.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_35 = __f0;
r_39 = Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(t_34.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
v_42 = __f0;
t_43 = k_strata_kernel_operations_Run_finish_8c83633b_u(v_42, a0);
r_45 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_43)) };
}
__nm_Tstrata_types_Result_8bc0bff1::C1(__f0) => {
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

pub fn k_strata_kernel_retention_DAY_MS_182bea12(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_retention_cutoff_c18b6553_u(mut a0: Tstrata_types_RetentionRule, mut a1: Tstrata_types_Timestamp) -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut r_8: Big = Big::default();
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
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253() -> Big { __nm_konst(14822015220697199930u64, "k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253", k_strata_kernel_retention_cutoff_c18b6553_u_k082f7253__nm_init) }

pub fn k_strata_kernel_retention_decide_ed997a8e_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_ObjectTypeId, mut a3: Arc<Vec<Tstrata_types_RecordId>>) -> Tstrata_types_Result_8e5aa5ab {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_1: u8 = 0u8;
let mut x_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_4: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_5: Big = Big::default();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_7: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_19: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Big = Big::default();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut t_35: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut t_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut v_40: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_41: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_43: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_44: u8 = 0u8;
let mut r_45: u8 = 0u8;
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Big = Big::default();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_54: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Big = Big::default();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_66: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_68: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_69: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut v_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_76: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_77: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_78: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_79: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_80: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_81: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: u64 = 0u64;
let mut t_92: Big = Big::default();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut r_95: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_96: Arc<String> = Arc::new(String::new());
let mut r_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_100: Arc<String> = Arc::new(String::new());
let mut r_101: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_102: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_103: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_104: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_105: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_106: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_107: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_108: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_110: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_111: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Big = Big::default();
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_122: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut r_123: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_124: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_125: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut r_126: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut r_127: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut r_128: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_129: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_130: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_131: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_132: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut x_133: Tstrata_types_Result_20cd49ee = Tstrata_types_Result_20cd49ee::__nm_zero();
let mut v_134: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Big = Big::default();
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Big = Big::default();
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_155: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_156: Tstrata_kernel_retention_Expiry = Tstrata_kernel_retention_Expiry::__nm_zero();
let mut v_157: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_158: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut r_159: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut r_160: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut r_161: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut t_162: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_166: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
{ let __nm_s = a1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_1 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_1 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
r_1 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_1) != 0 {
x_2 = a0.f_0.clone();
x_3 = x_2.f_5;
x_4 = x_3.f_1.clone();
x_5 = __nm_bofu((((a3.len() as u64)) as u128));
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_7 = k_std_map_get_72d7be2b_u(t_6, x_4, a2.clone());
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_8 = k_strata_kernel_retention_decide_ed997a8e_u_kea1dac0b();
t_9 = k_strata_kernel_retention_decide_ed997a8e_u_k1b6d76fc();
t_10 = k_strata_kernel_retention_decide_ed997a8e_u_k290c050a();
t_11 = __nm_cat(t_10, &*{a2.f_0});
t_12 = k_strata_kernel_retention_refuse_9bfe1053_u(t_8, t_9, t_11);
r_161 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_12)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_13 = __f0;
{ let __nm_s = v_13.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
t_14 = k_strata_kernel_retention_decide_ed997a8e_u_k7cd5fcc5();
t_15 = k_strata_kernel_retention_decide_ed997a8e_u_k3559c321();
t_16 = k_strata_kernel_retention_decide_ed997a8e_u_k5ec821b0();
t_17 = __nm_cat(a2.f_0, &*{t_16});
t_18 = k_strata_kernel_retention_refuse_9bfe1053_u(t_14, t_15, t_17);
r_160 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(t_18)) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_21 = __nm_blt(t_20, x_5);
if (t_21) != 0 {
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
t_31 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_32 = k_std_set_of_array_fe1d3d68_u(t_31, a3);
t_33 = k_std_set_elements_2ae49379(t_32);
t_34 = k_strata_kernel_retention_decide_ed997a8e_u_k0b589fa3();
t_35 = t_34;
t_37 = 0u64;
t_38 = (t_33.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.retention.decide");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = t_33[__nm_ix(t_37)].clone();
{ let __nm_s = t_35.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_20cd49ee::C0(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), a2.clone(), t_36.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_42 = __f0;
{ let __nm_s = v_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_128 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(v_40)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_43 = __f0;
{ let __nm_s = v_13.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_45 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_44 = __f0.clone();
r_45 = v_44;
}
_ => {
__nm_trap();
}
}
}
if (r_45) != 0 {
t_46 = k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3();
t_47 = __nm_cat(a2.f_0.clone(), &*{t_46});
t_48 = __nm_bofu(((t_36.f_0) as u128));
t_49 = __nm_bdec(t_48);
t_50 = __nm_cat(t_47, &*{t_49});
t_51 = k_strata_kernel_retention_decide_ed997a8e_u_kb0e896b6();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = { let mut __t = v_40.f_3; let __v = t_52; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_54 = Tstd_Tuple4_0b32b26f { f_0: v_40.f_0, f_1: v_40.f_1, f_2: v_40.f_2, f_3: t_53 };
r_127 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_54)) };
} else {
t_55 = k_strata_kernel_retention_ended_a1e8debd_u(v_13.clone(), v_43.clone(), a1.f_3.clone());
t_56 = ((t_55) ^ (1u8));
if (t_56) != 0 {
t_57 = k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3();
t_58 = __nm_cat(a2.f_0.clone(), &*{t_57});
t_59 = __nm_bofu(((t_36.f_0) as u128));
t_60 = __nm_bdec(t_59);
t_61 = __nm_cat(t_58, &*{t_60});
t_62 = k_strata_kernel_retention_decide_ed997a8e_u_k0b00da46();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = { let mut __t = v_40.f_3; let __v = t_63; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_65 = Tstd_Tuple4_0b32b26f { f_0: v_40.f_0, f_1: v_40.f_1, f_2: v_40.f_2, f_3: t_64 };
r_126 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_65)) };
} else {
t_66 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(x_3.clone(), a2.clone());
t_67 = k_strata_kernel_retention_decide_ed997a8e_u_k9b1c23a4();
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.retention.decide");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_66[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_73 = __f0.clone();
{ let __nm_s = v_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
x_74 = t_69.f_0.f_0;
x_75 = t_69.f_1.f_0;
t_76 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_36.clone())) };
x_77 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_74.clone(), x_75, t_76);
{ let __nm_s = x_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_78 = __f0;
t_79 = k_strata_kernel_retention_decide_ed997a8e_u_k7f57f9e3();
t_80 = t_79;
t_82 = 0u64;
t_83 = (v_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.retention.decide");
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = v_78[__nm_ix(t_82)].clone();
{ let __nm_s = t_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_85 = k_strata_types_RecordId_eq_5262f089_u(t_81.f_0.clone(), t_36.clone());
t_86 = k_strata_types_ObjectTypeId_eq_ee014195_u(x_74.clone(), a2.clone());
t_87 = ((t_85) & (t_86));
t_88 = ((t_87) ^ (1u8));
if (t_88) != 0 {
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
v_96 = __f0.clone();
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
v_100 = __f0;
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
v_102 = __f0.clone();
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
v_104 = __f0;
{ let __nm_s = v_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_105 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(a2.clone(), t_36.clone())) };
t_106 = { let mut __t = v_40.f_0; let __v = t_105; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_107 = k_strata_kernel_retention_without_personal_2fd24d6e_u(v_13.clone(), v_43);
t_108 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(t_107)) };
t_109 = { let mut __t = v_40.f_1; let __v = t_108; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_110 = { let mut __t = v_40.f_2; let __v = t_36; __nm_push("strata.kernel.retention.decide", &mut __t, __v); __t };
t_111 = Tstd_Tuple4_0b32b26f { f_0: t_106, f_1: t_109, f_2: t_110, f_3: v_40.f_3 };
r_123 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C0(t_111)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_112 = __f0;
t_113 = k_strata_kernel_retention_decide_ed997a8e_u_kdccbc1e3();
t_114 = __nm_cat(a2.f_0.clone(), &*{t_113});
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
v_129 = __f0;
r_130 = Tstrata_types_Result_20cd49ee { v: Arc::new(__nm_Tstrata_types_Result_20cd49ee::C1(v_129)) };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_130;
}
__nm_Tstrata_types_Result_20cd49ee::C1(__f0) => {
v_131 = __f0.clone();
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
v_134 = __f0;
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
}
__nm_Tstrata_types_Result_20cd49ee::C1(__f0) => {
v_157 = __f0;
r_158 = Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C1(v_157)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
}
_ => {
__nm_trap();
}
}
}
r_166 = r_161;
} else {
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
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple4_0b32b26f = Tstd_Tuple4_0b32b26f::__nm_zero();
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
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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

pub fn k_strata_kernel_retention_ended_a1e8debd_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Timestamp) -> u8 {
let mut v_0: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_1: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut r_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_retention_start_of_e3f43516_u(v_0.clone(), a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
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
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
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
let mut t_0: i64 = 0i64;
let mut t_1: i64 = 0i64;
let mut v_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: u8 = 0u8;
let mut v_5: i64 = 0i64;
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: i64 = 0i64;
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_10: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_11: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
t_0 = a1.f_4.f_0;
r_11 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_0)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_1 = a1.f_5.f_0;
r_11 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_1)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, v_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_10 = k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_4 = __f0;
r_10 = k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_5 = __f0;
r_10 = k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_6 = __f0;
r_10 = k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_7 = __f0;
r_10 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_7)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_8 = __f0;
r_10 = k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_9 = __f0;
r_10 = k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5();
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

fn k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5__nm_init() -> Tstd_Option_960e8fd3 {
return Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}

pub fn k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5() -> Tstd_Option_960e8fd3 { __nm_konst(14602349388223009356u64, "k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5", k_strata_kernel_retention_start_of_e3f43516_u_kbd176be5__nm_init) }

pub fn k_strata_kernel_retention_without_personal_2fd24d6e_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Tstrata_types_Record {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_2: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut t_3: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_8: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut x_15: Tstd_Tuple2_d5b17545 = Tstd_Tuple2_d5b17545::__nm_zero();
let mut x_16: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_17: u8 = 0u8;
let mut t_18: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
t_0 = k_std_map_entries_c5154c12(a0.f_2);
t_1 = Tstd_Tuple2_d5b17545 { f_0: a1.f_6, f_1: 0u8 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.retention.without_personal");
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
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_map_remove_2e3a8cee_u(t_9, t_2.f_0, t_3.f_0);
{ let __nm_s = v_8.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_12 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_11 = __f0;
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
let mut v_0: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_6: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_7: u64 = 0u64;
let mut v_8: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_13: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_14: u64 = 0u64;
let mut r_15: u64 = 0u64;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_15 = 0u64;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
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
__nm_Tstrata_types_SettingLevel::C2 => {
r_15 = 0u64;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_12 = k_strata_kernel_settings_held_revision_7c92cec4_u_kb5b31fb5();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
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
__nm_trap();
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
let mut t_0: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_0 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_with_e4981bfc_u(a0, a1, a2, t_0);
}

pub fn k_strata_kernel_settings_resolve_definitio_b3ffad86_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_Principal, mut a3: Tstd_Map_86853304) -> Tstrata_types_SettingResolution {
let mut x_0: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_2: Tstd_Option_796ac884 = Tstd_Option_796ac884::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: u8 = 0u8;
let mut v_6: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_11: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_12: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_13: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_14: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_15: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_16: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_17: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_18: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_21: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_22: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_23: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_28: u8 = 0u8;
let mut x_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_35: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_36: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_37: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_38: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_39: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_40: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_41: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_42: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_43: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_44: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_45: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_46: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_47: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_48: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_49: u8 = 0u8;
let mut v_50: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut r_55: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_56: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_57: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_58: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_59: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_60: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_61: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_62: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_63: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_64: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_65: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_66: u8 = 0u8;
let mut v_67: Tstrata_kernel_settings_PlatformLevel = Tstrata_kernel_settings_PlatformLevel::__nm_zero();
let mut v_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: u8 = 0u8;
let mut v_72: u8 = 0u8;
let mut v_73: i64 = 0i64;
let mut v_74: Arc<String> = Arc::new(String::new());
let mut v_75: i64 = 0i64;
let mut v_76: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_77: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_80: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_83: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_84: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut t_85: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut v_86: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_87: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_88: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_89: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut r_90: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut v_91: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_92: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut x_93: Tstd_Option_78fcc30a = Tstd_Option_78fcc30a::__nm_zero();
let mut t_94: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_95: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_96: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut r_97: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut x_98: Tstd_Tuple3_a67ea9f3 = Tstd_Tuple3_a67ea9f3::__nm_zero();
let mut v_99: Tstrata_kernel_settings_PlatformLevel = Tstrata_kernel_settings_PlatformLevel::__nm_zero();
let mut r_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
x_0 = a1.f_0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_c51762f0_u(t_1, a3, x_0.clone());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_46 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstrata_types_Principal::C1 => {
r_46 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k07dc79c7();
t_5 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_4);
if (t_5) != 0 {
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_10 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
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
t_18 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k453f1e66();
t_19 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_18);
if (t_19) != 0 {
t_20 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.f_5.clone());
t_21 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.settings.resolve_definition");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_27 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_28 = k_std_set_has_f7dc0dff_u(t_27, t_23.f_2, v_3.clone());
if (t_28) != 0 {
x_29 = t_23.f_0.f_0.clone();
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_34 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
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
v_41 = __f0.clone();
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
v_44 = __f0.clone();
r_45 = x_17;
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
{ let __nm_s = x_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78fcc30a::C0 => {
t_48 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907();
t_49 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_48);
if (t_49) != 0 {
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kb17421ca();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k45a7e907();
t_53 = a0.f_0.f_0.clone();
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(x_0.clone(), t_52, t_53);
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
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_62 = __f0.clone();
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
t_65 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k6bd81603();
t_66 = k_strata_kernel_settings_is_open_4b796051_u(a1.clone(), t_65);
if (t_66) != 0 {
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_796ac884::C0 => {
r_89 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_796ac884::C1(__f0) => {
v_67 = __f0.clone();
{ let __nm_s = v_67.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_88 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k8c558f13();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_68 = __f0;
t_69 = a1.f_2.f_0.clone();
t_70 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k0a65de6d();
t_71 = __nm_seq(&*{t_69}, &*{t_70});
if (t_71) != 0 {
{ let __nm_s = v_68.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_78 = v_68;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_72 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_73 = __f0.clone();
r_78 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(v_73)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_74 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_75 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_76 = __f0.clone();
r_78 = v_68;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_77 = __f0.clone();
r_78 = v_68;
}
_ => {
__nm_trap();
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
t_83 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_k85798d61();
t_84 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
t_85 = Tstd_Tuple3_a67ea9f3 { f_0: t_83, f_1: t_84, f_2: x_80 };
r_87 = Tstd_Option_78fcc30a { v: Arc::new(__nm_Tstd_Option_78fcc30a::C1(t_85)) };
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_86 = __f0;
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
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
v_91 = __f0.clone();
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
t_94 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kd1098630();
t_95 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u_kdf6f8638();
r_97 = Tstd_Tuple3_a67ea9f3 { f_0: t_94, f_1: t_95, f_2: a1.f_3 };
}
__nm_Tstd_Option_78fcc30a::C1(__f0) => {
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

pub fn k_strata_kernel_settings_resolve_with_e4981bfc_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_SettingId, mut a3: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_1: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_2: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_3: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut r_4: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
t_1 = k_strata_kernel_settings_unknown_setting_dde98487(a2);
r_4 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_1)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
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
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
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

pub fn k_strata_kernel_summary_Declared_key_486709be(mut a0: Tstrata_kernel_summary_Declared) -> Arc<String> {
let mut t_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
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
let mut t_0: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut t_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_9: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: i128 = 0i128;
let mut x_15: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut r_16: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.summary.Recount.add");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
x_5 = (t_0.f_3).wrapping_add(1u64);
t_6 = t_0.f_0.f_0.clone();
t_7 = k_strata_kernel_summary_selected_935e2e75_u(t_6, t_1.clone());
if (t_7) != 0 {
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
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Tstd_Tuple2_2dbfe524 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Tuple2_2dbfe524>);
let mut t_5: Arc<Vec<Tstd_Tuple2_2dbfe524>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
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
let mut t_3: Arc<String> = Arc::new(String::new());
t_3 = k_strata_kernel_summary_group_id_cddc7b72(a0.f_0.clone());
return Tstd_Tuple2_2dbfe524 { f_0: t_3, f_1: a0 };
}

pub fn k_strata_kernel_summary_Recount_new_607fe1ea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_35bbee93 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_2: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_3: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_4: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_5: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut r_8: Tstd_Option_35bbee93 = Tstd_Option_35bbee93::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_2 = k_std_map_get_fde456ee_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_8 = k_strata_kernel_summary_Recount_new_607fe1ea_u_k49a548f1();
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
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
let mut t_0: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
t_0 = a0.f_0.f_0;
return t_0.f_1;
}

pub fn k_strata_kernel_summary_build_in_commit_be172949_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<String>, mut a3: Tstd_Map_3aa39e81) -> Tstd_Option_00c91c4d {
let mut t_0: Tstd_Option_35bbee93 = Tstd_Option_35bbee93::__nm_zero();
let mut v_1: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut x_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstd_Tuple2_ad008f3c>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_19: Tstd_Tuple2_ad008f3c = Tstd_Tuple2_ad008f3c::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: u8 = 0u8;
let mut v_25: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_30: Tstrata_kernel_summary_Recount = Tstrata_kernel_summary_Recount::__nm_zero();
let mut t_31: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_32: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut v_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_34: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut r_35: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
t_0 = k_strata_kernel_summary_Recount_new_607fe1ea_u(a1.clone(), a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_35bbee93::C0 => {
r_35 = k_strata_kernel_summary_build_in_commit_be172949_u_k5f207d0a();
}
__nm_Tstd_Option_35bbee93::C1(__f0) => {
v_1 = __f0;
x_2 = k_strata_kernel_summary_Recount_object_9e8c453a(v_1.clone());
t_3 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, x_2.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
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
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
t_23 = t_19.f_0.f_0;
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_23, x_2.clone());
if (t_24) != 0 {
{ let __nm_s = t_19.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = t_18;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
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
v_33 = __f0;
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
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_12: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_13: u8 = 0u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_Tuple2_cmp_5f72b2af(t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_9 = (&*(t_7))(t_8);
t_12 = Tstd_Tuple2_da862ef4 { f_0: cp_11, f_1: a0.f_0 };
t_13 = k_std_map_has_f1ddf89c_u(t_9, cp_10, t_12);
return ((t_13) ^ (1u8));
}

pub fn k_strata_kernel_summary_contribute_d04267b6_u(mut a0: Tstd_Map_70813393, mut a1: Tstrata_kernel_summary_Declared, mut a2: Tstd_Map_a09e0c29, mut a3: Tstrata_types_Record, mut a4: i128, mut a5: Big) -> Tstd_Tuple2_5c771781 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut x_3: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_5: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_6: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut v_7: u32 = 0u32;
let mut t_8: Big = Big::default();
let mut t_9: i128 = 0i128;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u64 = 0u64;
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Big = Big::default();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Big = Big::default();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_41: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_42: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut r_43: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut r_44: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut r_45: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a1.f_0.clone(), a3.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
r_45 = Tstd_Tuple2_5c771781 { f_0: t_2, f_1: a0 };
} else {
x_3 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a3.clone(), a1.f_1.clone(), a2.clone());
t_4 = a1.f_2.f_1.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
t_5 = k_strata_kernel_summary_contribute_d04267b6_u_k8a9b4e1d();
t_6 = k_strata_kernel_summary_count_in_f7b5c95d_u(a0, a1.f_1, a2, a3, x_3, a4);
r_44 = Tstd_Tuple2_5c771781 { f_0: t_5, f_1: t_6 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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
let mut x_0: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_2: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut x_4: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_5: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_f4e30456 = Tstd_Option_f4e30456::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: i128 = 0i128;
let mut t_15: Big = Big::default();
let mut t_16: i128 = 0i128;
let mut t_17: Big = Big::default();
let mut t_18: i128 = 0i128;
let mut t_19: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_20: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut r_21: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_22: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_23: i128 = 0i128;
let mut x_24: i128 = 0i128;
let mut v_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_26: i128 = 0i128;
let mut r_27: i128 = 0i128;
let mut x_28: i128 = 0i128;
let mut v_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_30: u8 = 0u8;
let mut v_31: i64 = 0i64;
let mut t_32: i128 = 0i128;
let mut t_33: i128 = 0i128;
let mut t_34: i128 = 0i128;
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: i64 = 0i64;
let mut v_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_39: i128 = 0i128;
let mut v_40: u8 = 0u8;
let mut v_41: i64 = 0i64;
let mut t_42: i128 = 0i128;
let mut t_43: i128 = 0i128;
let mut t_44: i128 = 0i128;
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: i64 = 0i64;
let mut v_47: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_48: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_49: i128 = 0i128;
let mut r_50: i128 = 0i128;
let mut r_51: i128 = 0i128;
let mut x_52: i128 = 0i128;
let mut v_53: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_55: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_56: Big = Big::default();
let mut v_57: i128 = 0i128;
let mut r_58: i128 = 0i128;
let mut x_59: i128 = 0i128;
let mut t_60: i128 = 0i128;
let mut x_61: i128 = 0i128;
let mut t_62: Big = Big::default();
let mut t_63: i128 = 0i128;
let mut t_64: u8 = 0u8;
let mut t_65: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut r_67: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_68: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_69: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_70: Big = Big::default();
let mut v_71: i128 = 0i128;
let mut r_72: i128 = 0i128;
let mut x_73: i128 = 0i128;
let mut t_74: i128 = 0i128;
let mut x_75: i128 = 0i128;
let mut t_76: Big = Big::default();
let mut t_77: i128 = 0i128;
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_80: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut r_81: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_82: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut r_83: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_84: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut x_85: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_86: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_87: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
x_0 = a1.f_2;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_2 = k_strata_kernel_summary_count_in_f7b5c95d_u_k768eacee();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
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
if ((((((((x_22.f_0) ^ (t_23))) & (((a5) ^ (t_23))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_24 = t_23;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_27 = x_22.f_1;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_25 = __f0.clone();
t_26 = (x_22.f_1.clone()).wrapping_add(a5);
if ((((((((x_22.f_1) ^ (t_26))) & (((a5) ^ (t_26))))) < ((0u128 as i128))) as u8)) != 0 {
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
r_51 = x_22.f_2;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_29 = __f0.clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_50 = x_22.f_2;
}
__nm_Tstrata_types_AggregateKind::C1 => {
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_30 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C2(__f0) => {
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
__nm_Tstrata_types_Value::C3(__f0) => {
v_35 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_36 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_37 = __f0;
r_39 = x_22.f_2;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_38 = __f0;
r_39 = x_22.f_2;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_39;
}
__nm_Tstrata_types_AggregateKind::C2 => {
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_40 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C2(__f0) => {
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
__nm_Tstrata_types_Value::C3(__f0) => {
v_45 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_46 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_47 = __f0;
r_49 = x_22.f_2;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_48 = __f0;
r_49 = x_22.f_2;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_50 = x_22.f_2;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_50 = x_22.f_2;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_50 = x_22.f_2;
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
x_52 = r_51;
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_83 = x_22.f_3;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_53 = __f0.clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_AggregateKind::C0 => {
r_82 = x_22.f_3;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_82 = x_22.f_3;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_82 = x_22.f_3;
}
__nm_Tstrata_types_AggregateKind::C3 => {
t_54 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_55 = k_std_map_get_ad644dec_u(t_54, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
t_56 = Big::S(0i64);
if (((__nm_blt(t_56.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_58 = ((__nm_btos(t_56)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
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
t_65 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_remove_a2a9cecd_u(t_65, x_22.f_3, v_53);
} else {
t_66 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_67 = k_std_map_insert_a1f5ebd0_u(t_66, x_22.f_3, v_53, x_61);
}
r_82 = r_67;
}
__nm_Tstrata_types_AggregateKind::C4 => {
t_68 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_69 = k_std_map_get_ad644dec_u(t_68, x_22.f_3.clone(), v_53.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
t_70 = Big::S(0i64);
if (((__nm_blt(t_70.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_70.clone())))) != 0 {
__nm_fail("strata.kernel.summary.count_in", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_72 = ((__nm_btos(t_70)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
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
t_79 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_remove_a2a9cecd_u(t_79, x_22.f_3, v_53);
} else {
t_80 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_81 = k_std_map_insert_a1f5ebd0_u(t_80, x_22.f_3, v_53, x_75);
}
r_82 = r_81;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_82 = x_22.f_3;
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

pub fn k_strata_kernel_summary_drop_op_5e834778_u(mut a0: Arc<String>, mut a1: Tstrata_types_SchemaVersion) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_1: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
t_0 = k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1();
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init() -> Tstrata_types_SummaryChange {
return Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C2) };
}

pub fn k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1() -> Tstrata_types_SummaryChange { __nm_konst(8457680777546065777u64, "k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1", k_strata_kernel_summary_drop_op_5e834778_u_kf1fc61f1__nm_init) }

pub fn k_strata_kernel_summary_fan_out_of_39fb5deb_u(mut a0: Tstrata_kernel_summary_Declared, mut a1: Tstd_Map_a09e0c29, mut a2: Tstrata_types_Record) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<Vec<Arc<Vec<Tstrata_types_Value>>>> = Arc::new(Vec::new());
let mut r_2: Big = Big::default();
t_0 = k_strata_kernel_summary_selected_935e2e75_u(a0.f_0, a2.clone());
if (t_0) != 0 {
t_1 = k_strata_kernel_summary_group_keys_9c9ebc17_u(a2, a0.f_1, a1);
r_2 = __nm_bofu(((({t_1}.len() as u64)) as u128));
} else {
r_2 = Big::S(0i64);
}
return r_2;
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_e69f42ba {
let mut t_0: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_4: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_6: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_7: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_18: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_19: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_20: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut v_22: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_23: u64 = 0u64;
let mut v_24: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_25: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_26: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_27: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_28: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut v_29: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_30: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_31: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_32: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut r_38: u8 = 0u8;
let mut t_39: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_40: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_41: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_42: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_48: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_49: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_50: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_53: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_55: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_56: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_61: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_62: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_63: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_64: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_65: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_66: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_67: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_68: Arc<String> = Arc::new(String::new());
let mut v_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_70: u64 = 0u64;
let mut v_71: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_72: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_73: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut x_74: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_76: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Tstrata_types_ObjectTypeId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstrata_types_ObjectTypeId>);
let mut t_79: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut x_83: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_84: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_85: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_87: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_88: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_89: u64 = 0u64;
let mut t_90: u64 = 0u64;
let mut v_92: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_93: u8 = 0u8;
let mut r_94: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut x_95: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut t_96: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_97: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut x_98: Tstd_Map_a09e0c29 = Tstd_Map_a09e0c29::__nm_zero();
let mut t_99: Arc<Vec<Tstd_Tuple2_ad008f3c>> = Arc::new(Vec::new());
let mut t_100: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut t_101: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut t_102: Tstd_Tuple2_ad008f3c = Tstd_Tuple2_ad008f3c::__nm_zero();
let mut t_103: u64 = 0u64;
let mut t_104: u64 = 0u64;
let mut v_106: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut t_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut v_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_112: u8 = 0u8;
let mut x_113: u8 = 0u8;
let mut t_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_115: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_116: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_117: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_119: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_120: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_121: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_122: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_123: Big = Big::default();
let mut x_124: Big = Big::default();
let mut v_125: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_126: Big = Big::default();
let mut t_127: i128 = 0i128;
let mut t_128: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut v_129: u8 = 0u8;
let mut v_130: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_131: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_132: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_133: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_134: Big = Big::default();
let mut t_135: i128 = 0i128;
let mut t_136: i128 = 0i128;
let mut t_137: Big = Big::default();
let mut t_138: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut v_139: u8 = 0u8;
let mut v_140: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_141: Big = Big::default();
let mut t_142: i128 = 0i128;
let mut t_143: Tstd_Tuple2_5c771781 = Tstd_Tuple2_5c771781::__nm_zero();
let mut v_144: u8 = 0u8;
let mut v_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_146: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_147: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_148: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_149: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_150: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_151: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_152: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut r_153: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_154: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_155: Tstrata_types_Result_b549d27f = Tstrata_types_Result_b549d27f::__nm_zero();
let mut v_156: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
let mut x_157: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: u8 = 0u8;
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_164: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_165: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_166: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_167: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_168: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_169: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_170: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut t_171: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_173: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_174: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_175: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_176: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_178: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_179: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_180: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_181: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_182: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_183: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut v_184: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_185: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_187: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_188: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: u64 = 0u64;
let mut t_191: u64 = 0u64;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_194: u8 = 0u8;
let mut t_195: u8 = 0u8;
let mut t_196: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_197: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_198: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_199: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_200: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_201: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut t_202: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut v_206: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_207: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_208: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_209: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_210: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_211: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut r_214: u8 = 0u8;
let mut x_215: u8 = 0u8;
let mut v_216: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_217: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_218: u8 = 0u8;
let mut r_219: u8 = 0u8;
let mut r_220: u8 = 0u8;
let mut x_221: u8 = 0u8;
let mut t_222: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_223: u8 = 0u8;
let mut v_224: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_225: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_226: u8 = 0u8;
let mut v_227: Arc<String> = Arc::new(String::new());
let mut r_228: u8 = 0u8;
let mut r_229: u8 = 0u8;
let mut x_230: u8 = 0u8;
let mut t_231: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_232: u8 = 0u8;
let mut x_233: u8 = 0u8;
let mut t_234: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_235: u8 = 0u8;
let mut r_236: u8 = 0u8;
let mut t_237: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_238: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_239: u8 = 0u8;
let mut t_240: u8 = 0u8;
let mut t_241: u8 = 0u8;
let mut t_242: u8 = 0u8;
let mut t_243: u8 = 0u8;
let mut t_244: Tstd_Option_00c91c4d = Tstd_Option_00c91c4d::__nm_zero();
let mut t_245: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_246: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_247: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_248: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut v_249: Tstd_Tuple2_0451acd2 = Tstd_Tuple2_0451acd2::__nm_zero();
let mut t_250: u8 = 0u8;
let mut t_251: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_252: u32 = 0u32;
let mut t_253: Big = Big::default();
let mut r_254: u8 = 0u8;
let mut r_255: u8 = 0u8;
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Arc<String> = Arc::new(String::new());
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut v_261: u32 = 0u32;
let mut r_262: u32 = 0u32;
let mut t_263: Big = Big::default();
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut x_271: Arc<String> = Arc::new(String::new());
let mut t_272: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_273: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_274: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_277: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_278: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_279: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_280: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_281: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_282: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_283: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_284: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_285: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_286: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_287: Arc<String> = Arc::new(String::new());
let mut t_288: u8 = 0u8;
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut x_293: Arc<String> = Arc::new(String::new());
let mut t_294: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_295: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_296: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_299: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_301: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_302: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_303: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut r_304: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_305: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_306: Tstrata_types_Result_96164c01 = Tstrata_types_Result_96164c01::__nm_zero();
let mut v_307: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_308: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_309: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_310: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_311: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_312: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_313: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_314: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_315: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_316: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut r_317: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_0 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_317 = Tstd_Tuple2_e69f42ba { f_0: t_0, f_1: a1 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
x_2 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: a0.f_2.clone() };
x_3 = v_1.f_5.clone();
x_4 = a1.f_0.f_5.clone();
t_5 = k_strata_kernel_summary_maintain_32b32b98_u_k1d34798b();
t_6 = t_5;
t_8 = 0u64;
t_9 = (x_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = x_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_11 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_12 = __f0;
r_26 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_12)) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_15 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_18 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_24 = __f0;
r_26 = t_6;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_25 = __f0;
r_26 = t_6;
}
_ => {
__nm_trap();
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
t_36 = k_std_map_size_69493af4(x_32.clone());
t_37 = Big::S(0i64);
r_38 = __nm_beq(t_36, t_37);
} else {
r_38 = 0u8;
}
if (r_38) != 0 {
t_39 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
r_316 = Tstd_Tuple2_e69f42ba { f_0: t_39, f_1: a1 };
} else {
t_40 = k_std_map_empty_8dff5603();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_4.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_4[__nm_ix(t_43)].clone();
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_46 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_47 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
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
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_65 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_71 = __f0;
r_73 = t_41;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_72 = __f0;
r_73 = t_41;
}
_ => {
__nm_trap();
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
x_84 = x_3.f_0;
t_85 = k_std_map_entries_0733fae9(x_32);
t_86 = k_strata_kernel_summary_maintain_32b32b98_u_k56122e69();
t_87 = t_86;
t_89 = 0u64;
t_90 = (t_85.len() as u64);
'l_L_91: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_89) >= (t_90)) as u8)) != 0 {
break 'l_L_91;
} else {
}
t_88 = t_85[__nm_ix(t_89)].clone();
{ let __nm_s = t_87.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_92 = __f0.clone();
t_93 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_1.clone(), t_88.f_0.clone());
if (t_93) != 0 {
r_94 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2.clone(), x_31.clone(), t_88.f_0.clone(), x_74.clone());
} else {
r_94 = k_strata_kernel_summary_maintain_32b32b98_u_kd8bb1d88();
}
x_95 = r_94;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
t_96 = t_88.f_1.f_0.clone();
t_97 = t_88.f_1.f_1.clone();
x_98 = k_strata_kernel_summary_types_of_0fb3112a_u(x_31.clone(), t_96, t_97);
t_99 = k_std_map_entries_cec10773(x_74.clone());
t_100 = k_strata_kernel_summary_maintain_32b32b98_u_k1e19d28b();
t_101 = t_100;
t_103 = 0u64;
t_104 = (t_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = t_99[__nm_ix(t_103)].clone();
{ let __nm_s = t_101.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b549d27f::C0(__f0) => {
v_106 = __f0.clone();
t_107 = t_102.f_0.f_0.clone();
t_108 = t_88.f_1.f_0.clone();
t_109 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_107, t_108.f_1);
t_110 = ((t_109) ^ (1u8));
if (t_110) != 0 {
r_153 = t_101;
} else {
{ let __nm_s = t_102.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_112 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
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
v_117 = __f0;
r_120 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_117)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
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
v_121 = __f0;
{ let __nm_s = v_121.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_123 = Big::S(0i64);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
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
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_132 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(v_106)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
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
v_129 = __f0;
r_131 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_128.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
v_139 = __f0;
{ let __nm_s = t_102.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_147 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_138.f_1)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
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
v_144 = __f0;
r_146 = Tstrata_types_Result_b549d27f { v: Arc::new(__nm_Tstrata_types_Result_b549d27f::C0(t_143.f_1)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
v_154 = __f0.clone();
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
v_156 = __f0;
x_157 = k_strata_kernel_summary_to_groups_9e5814fd(v_156);
t_158 = __nm_bofu((((x_157.len() as u64)) as u128));
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
t_161 = ((t_160) ^ (1u8));
if (t_161) != 0 {
t_162 = k_strata_kernel_summary_Declared_key_486709be(t_88.f_1);
t_163 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C0(x_157)) };
t_164 = Tstrata_types_SummaryDelta { f_0: t_162, f_1: x_84.clone(), f_2: t_163 };
t_165 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_164)) };
t_166 = { let mut __t = v_92; let __v = t_165; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_166)) };
} else {
r_167 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(v_92)) };
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_b549d27f::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_174 = __f0.clone();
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
v_176 = __f0;
t_177 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_178 = k_std_array_concat_a6e108f0_u(x_4, v_176);
t_179 = Tstrata_types_StateDelta { f_5: t_178, ..a1.f_0 };
t_180 = Tstrata_types_TransitionResult { f_0: t_179, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_183 = Tstd_Tuple2_e69f42ba { f_0: t_177, f_1: t_180 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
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
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_184 = __f0;
x_185 = v_184.f_0.clone();
t_186 = k_std_map_keys_de534487(x_28.clone());
t_187 = k_strata_kernel_summary_maintain_32b32b98_u_kb26d29ed();
t_188 = t_187;
t_190 = 0u64;
t_191 = (t_186.len() as u64);
'l_L_192: loop {
__nm_tick("strata.kernel.summary.maintain");
if ((((t_190) >= (t_191)) as u8)) != 0 {
break 'l_L_192;
} else {
}
t_189 = t_186[__nm_ix(t_190)].clone();
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = k_std_map_has_0cafb61a_u(t_193, x_32.clone(), t_189.clone());
t_195 = ((t_194) ^ (1u8));
if (t_195) != 0 {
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
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_199[__nm_ix(t_203)].clone();
{ let __nm_s = t_201.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_96164c01::C0(__f0) => {
v_206 = __f0.clone();
t_207 = t_202.f_1.f_0.clone();
x_208 = t_207.f_1;
t_209 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_210 = k_std_map_get_fde456ee_u(t_209, x_28.clone(), t_202.f_0.clone());
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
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
v_223 = __f0;
{ let __nm_s = x_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_229 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_224 = __f0;
t_225 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_3.clone(), v_224);
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_226 = __f0;
r_228 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_227 = __f0;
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
x_232 = k_std_set_has_8a7a6b7d_u(t_231, x_83.clone(), x_208.clone());
x_233 = k_strata_kernel_summary_unready_e9dcae5c_u(a0.clone(), v_1.clone(), t_202.f_0.clone());
if (x_233) != 0 {
t_234 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208.clone())) };
t_235 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2.clone(), t_234);
r_236 = ((t_235) ^ (1u8));
} else {
r_236 = 0u8;
}
if (r_236) != 0 {
t_237 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(x_208)) };
t_238 = k_strata_kernel_rules_insufficient_f1fa08ec(t_237);
r_286 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C1(t_238)) };
} else {
t_239 = ((x_215) ^ (1u8));
t_240 = ((x_230) ^ (1u8));
t_241 = ((t_239) | (t_240));
t_242 = ((t_241) | (x_232));
t_243 = ((t_242) | (x_233));
if (t_243) != 0 {
t_244 = k_strata_kernel_summary_build_in_commit_be172949_u(x_2.clone(), v_184.clone(), t_202.f_0.clone(), x_74.clone());
{ let __nm_s = t_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00c91c4d::C0 => {
t_245 = k_strata_kernel_summary_maintain_32b32b98_u_k1af18cc7();
t_246 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185.clone(), f_2: t_245 };
t_247 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_246)) };
t_248 = { let mut __t = v_206; let __v = t_247; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_284 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_248)) };
}
__nm_Tstd_Option_00c91c4d::C1(__f0) => {
v_249 = __f0;
t_250 = ((x_215) ^ (1u8));
if (t_250) != 0 {
t_251 = t_202.f_1.f_2.clone();
{ let __nm_s = t_251.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_254 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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
t_279 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(v_249.f_0)) };
t_280 = Tstrata_types_SummaryDelta { f_0: t_202.f_0, f_1: x_185.clone(), f_2: t_279 };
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
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_287 = __f0;
t_288 = ((x_221) ^ (1u8));
if (t_288) != 0 {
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
t_301 = k_strata_kernel_summary_drop_op_5e834778_u(t_202.f_0, x_185.clone());
t_302 = { let mut __t = v_206; let __v = t_301; __nm_push("strata.kernel.summary.maintain", &mut __t, __v); __t };
r_303 = Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_302)) };
}
r_304 = r_303;
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
v_305 = __f0.clone();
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
v_307 = __f0;
t_308 = k_strata_kernel_summary_maintain_32b32b98_u_k1d4d44dd();
t_309 = k_std_array_concat_a6e108f0_u(x_4, v_307);
t_310 = Tstrata_types_StateDelta { f_5: t_309, ..a1.f_0 };
t_311 = Tstrata_types_TransitionResult { f_0: t_310, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_314 = Tstd_Tuple2_e69f42ba { f_0: t_308, f_1: t_311 };
}
__nm_Tstrata_types_Result_96164c01::C1(__f0) => {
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
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
}
r_317 = r_316;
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
let mut t_0: Tstd_Map_70813393 = Tstd_Map_70813393::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
return Tstrata_types_Result_96164c01 { v: Arc::new(__nm_Tstrata_types_Result_96164c01::C0(t_0)) };
}

pub fn k_strata_kernel_summary_maintain_32b32b98_u_k56122e69() -> Tstrata_types_Result_96164c01 { __nm_konst(593669072703952944u64, "k_strata_kernel_summary_maintain_32b32b98_u_k56122e69", k_strata_kernel_summary_maintain_32b32b98_u_k56122e69__nm_init) }

fn k_strata_kernel_summary_maintain_32b32b98_u_k5bd3e22c__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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

pub fn k_strata_kernel_summary_rebuild_op_bf4eba31_u(mut a0: Arc<String>, mut a1: Tstrata_types_SummaryState) -> Tstrata_types_DeltaOp {
let mut t_0: Tstrata_types_SummaryChange = Tstrata_types_SummaryChange::__nm_zero();
let mut t_1: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
t_0 = Tstrata_types_SummaryChange { v: Arc::new(__nm_Tstrata_types_SummaryChange::C3(a1.clone())) };
t_1 = Tstrata_types_SummaryDelta { f_0: a0, f_1: a1.f_0, f_2: t_0 };
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C9(t_1)) };
}

pub fn k_strata_kernel_summary_selected_935e2e75_u(mut a0: Tstrata_types_QueryDef, mut a1: Tstrata_types_Record) -> u8 {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_9: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_10: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_11: u8 = 0u8;
let mut v_12: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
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
v_11 = __f0;
r_13 = v_11;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_12 = __f0;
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
let mut t_2: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> u8>);
let mut t_3: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_5136176b>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup> = (Arc::new(|_p0: Tstd_Tuple2_5136176b| -> Tstrata_types_SummaryGroup { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup>);
let mut t_7: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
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
let mut t_1: u8 = 0u8;
t_1 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(a0.f_1);
return ((t_1) ^ (1u8));
}

pub fn k_strata_kernel_summary_to_groups_9e5814fd_l_5(mut a0: Tstd_Tuple2_5136176b) -> Tstrata_types_SummaryGroup {
return k_strata_kernel_summary_Acc_group_c45bc7f4_u(a0.f_1, a0.f_0);
}

pub fn k_strata_kernel_summary_unready_e9dcae5c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut v_2: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_5: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_0);
if (t_1) != 0 {
{ let __nm_s = a1.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_38819e79_u(t_3, v_2, a2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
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

pub fn k_strata_kernel_transition_decide_intent_e70eb5f4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_1: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut t_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_e69f42ba = Tstd_Tuple2_e69f42ba::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_10: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_12: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
t_0 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u(a0.clone(), a1.clone(), a2, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_append_only_guard_35a2ce08_u(a0.clone(), a1, v_1.f_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_summary_maintain_32b32b98_u(a0, v_1.f_0);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_5 = __f0;
t_6 = Tstd_Tuple2_4c634254 { f_0: t_4.f_1, f_1: v_1.f_1 };
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_6)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_16: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_18: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_19: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_27: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_28: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_31: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_32: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_34: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_36: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_41: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_42: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_47: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_48: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_51: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_52: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_53: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_54: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_56: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_57: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_58: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_59: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_60: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_61: u64 = 0u64;
let mut v_62: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_63: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_64: Arc<String> = Arc::new(String::new());
let mut v_65: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_66: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_67: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_68: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_73: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_74: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_75: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_76: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_77: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_78: u64 = 0u64;
let mut v_79: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_80: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_81: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_83: Tstd_Option_5aae9829 = Tstd_Option_5aae9829::__nm_zero();
let mut x_84: Tstd_Option_5aae9829 = Tstd_Option_5aae9829::__nm_zero();
let mut v_85: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut r_88: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_89: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_90: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_94: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_95: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_96: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_97: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_99: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_100: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_101: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_102: u8 = 0u8;
let mut t_103: u8 = 0u8;
let mut t_104: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_108: Tstrata_types_AgentCall = Tstrata_types_AgentCall::__nm_zero();
let mut t_109: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_110: Tstrata_kernel_agents_Gate = Tstrata_kernel_agents_Gate::__nm_zero();
let mut v_111: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_112: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut r_113: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_114: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_115: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_116: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_117: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_118: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_119: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_120: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_121: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_122: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_123: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_124: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_125: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut v_126: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_127: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_128: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_129: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_130: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut t_131: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut v_132: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_133: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_134: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_135: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_136: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_137: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_138: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_139: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_140: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_141: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_142: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_143: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut r_144: Tstd_Option_db2de815 = Tstd_Option_db2de815::__nm_zero();
let mut x_145: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut x_146: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_147: Arc<String> = Arc::new(String::new());
let mut v_148: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_149: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_150: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_151: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_152: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_153: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_154: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_155: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_156: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_157: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_158: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_159: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_160: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_161: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_162: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_163: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_164: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_165: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_166: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_167: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_168: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_169: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_170: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_171: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_172: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_173: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_174: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_175: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_176: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_179: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_180: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_181: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_182: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_183: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_184: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_185: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_186: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_187: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_188: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_189: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_190: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_191: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_192: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_193: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_194: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_195: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_196: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_197: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_198: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_200: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_201: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_202: Arc<String> = Arc::new(String::new());
let mut t_203: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_204: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_205: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_206: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_207: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_208: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_209: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_210: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_211: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_212: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_213: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_214: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_215: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_216: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_217: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_218: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_219: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_220: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_221: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_222: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_223: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_224: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_225: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_226: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_227: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_228: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_229: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_230: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_231: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_232: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_233: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_234: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_235: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_236: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_237: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_238: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_239: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_240: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_241: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_242: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_243: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_244: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_245: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_246: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_247: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_248: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_249: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_250: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_251: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_252: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_253: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_254: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_255: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_256: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_257: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_258: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_260: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_261: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_262: Arc<String> = Arc::new(String::new());
let mut v_263: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_264: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_265: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_266: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_267: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_268: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_269: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_270: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_271: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_272: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_273: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_274: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_275: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_276: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_277: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_278: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_279: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_280: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_281: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_282: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_283: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_284: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_285: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_286: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_287: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_288: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_289: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_290: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_291: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_292: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_293: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_294: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_295: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_296: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_297: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_298: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_299: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_300: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_301: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_302: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_303: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_304: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_305: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_306: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_307: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_308: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_309: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_310: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_311: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_312: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_313: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_314: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_315: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_316: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_317: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_319: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_320: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_321: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_322: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_323: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_324: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_325: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_326: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_327: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_328: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_329: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_330: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_331: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_332: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_333: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_334: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_335: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_336: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_337: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_338: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_339: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_340: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_341: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_342: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_343: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_344: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_345: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_346: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_347: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_348: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_349: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_350: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_351: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_352: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_353: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_354: u64 = 0u64;
let mut t_355: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_356: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut t_357: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_358: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_359: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_360: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_361: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_362: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_363: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_364: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_365: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_366: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_367: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_368: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_369: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_370: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_371: Arc<String> = Arc::new(String::new());
let mut x_372: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_373: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_374: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_375: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_376: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_377: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_378: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_379: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_380: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_381: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_382: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_383: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_384: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_385: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_386: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_387: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_388: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_389: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_390: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_391: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_392: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_393: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_394: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_395: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_396: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_397: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_398: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_399: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_400: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_401: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_402: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_403: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_404: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_405: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_406: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_407: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_408: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_409: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_410: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_411: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_412: Tstrata_types_Result_cbcfbeac = Tstrata_types_Result_cbcfbeac::__nm_zero();
let mut v_413: Tstrata_kernel_ledger_Decided = Tstrata_kernel_ledger_Decided::__nm_zero();
let mut t_414: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_415: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_416: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_417: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_418: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_419: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_420: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_421: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_422: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_423: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_424: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_425: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_426: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_427: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_428: Tstrata_types_Result_8e5aa5ab = Tstrata_types_Result_8e5aa5ab::__nm_zero();
let mut v_429: Tstrata_kernel_retention_Expiry = Tstrata_kernel_retention_Expiry::__nm_zero();
let mut t_430: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_431: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_432: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_433: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_434: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_435: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_436: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_437: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_438: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_439: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_440: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_441: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_442: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_443: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_444: Tstrata_types_Result_c341a8c7 = Tstrata_types_Result_c341a8c7::__nm_zero();
let mut v_445: Tstrata_kernel_computed_Refresh = Tstrata_kernel_computed_Refresh::__nm_zero();
let mut t_446: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_447: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_448: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_449: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_450: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_451: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_452: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_453: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_454: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_455: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_456: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_457: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_458: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_459: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_460: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_461: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_462: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_463: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_464: Tstd_Option_f944c8a9 = Tstd_Option_f944c8a9::__nm_zero();
let mut t_465: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_466: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_467: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_468: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_469: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_470: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_471: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_472: u64 = 0u64;
let mut v_473: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_474: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_475: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_476: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_477: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_478: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_479: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_480: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_481: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_482: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_483: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_484: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_485: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_486: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_487: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_488: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_489: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_490: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_491: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_492: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_493: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_494: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_495: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_496: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_497: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_498: Tstd_Tuple2_5c9deaf4 = Tstd_Tuple2_5c9deaf4::__nm_zero();
let mut t_499: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_500: Arc<String> = Arc::new(String::new());
let mut t_501: Arc<String> = Arc::new(String::new());
let mut t_502: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_503: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_504: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_505: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_506: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_507: Arc<String> = Arc::new(String::new());
let mut t_508: Arc<String> = Arc::new(String::new());
let mut t_509: Arc<String> = Arc::new(String::new());
let mut t_510: Arc<String> = Arc::new(String::new());
let mut t_511: Arc<String> = Arc::new(String::new());
let mut t_512: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_513: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_514: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_515: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut r_516: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0.clone(), a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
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
t_12 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u(a1.clone(), a2.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_13 = __f0;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = Tstd_Tuple2_5c9deaf4 { f_0: v_14, f_1: v_15 };
r_83 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C1(t_16)) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_41 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_42 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
v_48 = __f3.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
v_54 = __f2.clone();
v_55 = __f3.clone();
v_56 = __f4.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
v_60 = __f3.clone();
v_61 = __f4.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_65 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_66 = __f0.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
v_75 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
v_79 = __f3.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
_ => {
__nm_trap();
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
v_85 = __f0.clone();
t_86 = k_strata_kernel_agents_agent_named_60dd6bb0(v_85.f_1.clone());
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_88 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_87 = __f0;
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
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
t_90 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7a3a1348();
t_91 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kd354d551();
t_92 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k26066b7c();
t_93 = k_strata_kernel_transition_refuse_021db25a_u(t_90, t_91, t_92);
r_100 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_93)) };
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_transition_create_tenant_f30c5cb9_u(a2, v_94.f_0, v_94.f_1);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_96 = __f0;
t_97 = Tstd_Tuple2_4c634254 { f_0: v_96, f_1: a3 };
r_99 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_97)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_98 = __f0;
r_99 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_99;
}
_ => {
__nm_trap();
}
}
}
r_504 = r_100;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_101 = __f0.clone();
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
t_102 = k_strata_types_TenantId_eq_dc38ce95_u(v_101.f_0.clone(), a2.f_0.clone());
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
t_104 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_105 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_106 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce();
t_107 = k_strata_kernel_transition_refuse_021db25a_u(t_104, t_105, t_106);
r_497 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_107)) };
} else {
if (a4) != 0 {
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_129 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_agents_gate_3956e953_u(v_101.clone(), a2.clone(), v_108, a1.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_43d5a869::C0(__f0) => {
v_110 = __f0;
{ let __nm_s = v_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_agents_Gate::C0 => {
r_125 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstrata_kernel_agents_Gate::C1(__f0) => {
v_111 = __f0;
t_112 = k_strata_kernel_holds_change_of_433a459d(a1.clone());
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("the gate holds a holdable change"))});
r_124 = r_113;
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_114.clone());
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_117 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_116 = __f0;
r_117 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_116.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_118 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_119 = k_strata_kernel_holds_file_a8909d19_u(a0.clone(), v_101.clone(), a2.clone(), a3.clone(), v_114, v_111, r_117, t_118);
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_120 = __f0;
t_121 = Tstd_Tuple2_4c634254 { f_0: v_120, f_1: a3.clone() };
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_121)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
} else {
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
if (a4) != 0 {
t_131 = k_strata_kernel_holds_change_of_433a459d(a1.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
r_143 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
v_132 = __f0;
t_133 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_132.clone());
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_142 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
v_134 = __f0;
t_135 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_134.f_0)) };
t_136 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_137 = k_strata_kernel_holds_file_a8909d19_u(a0.clone(), v_101.clone(), a2.clone(), a3.clone(), v_132, v_134.f_4, t_135, t_136);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_138 = __f0;
t_139 = Tstd_Tuple2_4c634254 { f_0: v_138, f_1: a3.clone() };
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_139)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
} else {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
x_145 = Tstrata_kernel_rules_Lookup { f_0: v_101.clone(), f_1: a0.f_2.clone() };
x_146 = k_strata_kernel_transition_Draft_new_92826f61_u(v_101.clone(), a2.clone(), x_145.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_147 = __f0;
v_148 = __f1;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("handled above"))});
r_492 = r_149;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
t_153 = k_strata_kernel_transition_change_schema_546d09e2_u(x_146, x_145.clone(), v_150, v_151, v_152, a3);
{ let __nm_s = t_153.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_154 = __f0;
t_155 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_153.f_1, v_154);
t_156 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_155);
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_157 = __f0;
t_158 = Tstd_Tuple2_4c634254 { f_0: v_157, f_1: t_153.f_2 };
r_160 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_158)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_159 = __f0;
r_160 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_159)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_160;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_161 = __f0;
r_162 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_161)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_162;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_163 = __f0;
v_164 = __f1;
t_165 = k_strata_kernel_transition_change_member_0a3a873d_u(x_146, v_163, v_164, 1u8);
{ let __nm_s = t_165.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_166 = __f0;
t_167 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_165.f_1, v_166);
t_168 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_167);
{ let __nm_s = t_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_169 = __f0;
t_170 = Tstd_Tuple2_4c634254 { f_0: v_169, f_1: a3 };
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_170)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_171 = __f0;
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_171)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_173 = __f0;
r_174 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_174;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_175 = __f0;
v_176 = __f1;
v_177 = __f2;
v_178 = __f3;
t_179 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u(x_146, v_175, v_176, v_177, v_178);
{ let __nm_s = t_179.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_180 = __f0;
t_181 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_179.f_1, v_180);
t_182 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_181);
{ let __nm_s = t_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_183 = __f0;
t_184 = Tstd_Tuple2_4c634254 { f_0: v_183, f_1: a3 };
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_184)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_185 = __f0;
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_187 = __f0;
r_188 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_188;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_189 = __f0;
v_190 = __f1;
t_191 = k_strata_kernel_transition_change_member_0a3a873d_u(x_146, v_189, v_190, 0u8);
{ let __nm_s = t_191.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_192 = __f0;
t_193 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_191.f_1, v_192);
t_194 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_193);
{ let __nm_s = t_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_195 = __f0;
t_196 = Tstd_Tuple2_4c634254 { f_0: v_195, f_1: a3 };
r_198 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_196)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_197 = __f0;
r_198 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_197)) };
}
_ => {
__nm_trap();
}
}
}
r_200 = r_198;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_199 = __f0;
r_200 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_200;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_201 = __f0;
v_202 = __f1;
t_203 = k_strata_kernel_transition_define_team_7857f300_u(x_146, v_201, v_202);
{ let __nm_s = t_203.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_204 = __f0;
t_205 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_203.f_1, v_204);
t_206 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_205);
{ let __nm_s = t_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_207 = __f0;
t_208 = Tstd_Tuple2_4c634254 { f_0: v_207, f_1: a3 };
r_210 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_208)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_209 = __f0;
r_210 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_209)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_211 = __f0;
r_212 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_212;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_213 = __f0;
v_214 = __f1;
t_215 = k_strata_kernel_transition_team_role_b7431923_u(x_146, v_213, v_214, 1u8);
{ let __nm_s = t_215.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_216 = __f0;
t_217 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_215.f_1, v_216);
t_218 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_217);
{ let __nm_s = t_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_219 = __f0;
t_220 = Tstd_Tuple2_4c634254 { f_0: v_219, f_1: a3 };
r_222 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_220)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_221 = __f0;
r_222 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_221)) };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_222;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_223 = __f0;
r_224 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_223)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_224;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_225 = __f0;
v_226 = __f1;
t_227 = k_strata_kernel_transition_team_role_b7431923_u(x_146, v_225, v_226, 0u8);
{ let __nm_s = t_227.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_228 = __f0;
t_229 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_227.f_1, v_228);
t_230 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_229);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_231 = __f0;
t_232 = Tstd_Tuple2_4c634254 { f_0: v_231, f_1: a3 };
r_234 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_232)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_233 = __f0;
r_234 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_233)) };
}
_ => {
__nm_trap();
}
}
}
r_236 = r_234;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_235 = __f0;
r_236 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_235)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_236;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_237 = __f0;
v_238 = __f1;
t_239 = k_strata_kernel_transition_team_member_9506b316_u(x_146, v_237, v_238, 1u8);
{ let __nm_s = t_239.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_240 = __f0;
t_241 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_239.f_1, v_240);
t_242 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_241);
{ let __nm_s = t_242;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_243 = __f0;
t_244 = Tstd_Tuple2_4c634254 { f_0: v_243, f_1: a3 };
r_246 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_244)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_245 = __f0;
r_246 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_245)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_246;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_247 = __f0;
r_248 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_247)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_248;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_249 = __f0;
v_250 = __f1;
t_251 = k_strata_kernel_transition_team_member_9506b316_u(x_146, v_249, v_250, 0u8);
{ let __nm_s = t_251.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_252 = __f0;
t_253 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_251.f_1, v_252);
t_254 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_253);
{ let __nm_s = t_254;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_255 = __f0;
t_256 = Tstd_Tuple2_4c634254 { f_0: v_255, f_1: a3 };
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_256)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_257 = __f0;
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_257)) };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_258;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_259 = __f0;
r_260 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_260;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_261 = __f0;
v_262 = __f1;
v_263 = __f2;
t_264 = k_strata_kernel_transition_create_invitati_32d39bbc_u(x_146, v_261, v_262, v_263);
{ let __nm_s = t_264.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_265 = __f0;
t_266 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_264.f_1, v_265);
t_267 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_266);
{ let __nm_s = t_267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_268 = __f0;
t_269 = Tstd_Tuple2_4c634254 { f_0: v_268, f_1: a3 };
r_271 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_269)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_270 = __f0;
r_271 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_270)) };
}
_ => {
__nm_trap();
}
}
}
r_273 = r_271;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_272 = __f0;
r_273 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_272)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_273;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_274 = __f0;
t_275 = k_strata_kernel_transition_redeem_invitati_c8abee67_u(x_146, v_274);
{ let __nm_s = t_275.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_276 = __f0;
t_277 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_275.f_1, v_276);
t_278 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_277);
{ let __nm_s = t_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_279 = __f0;
t_280 = Tstd_Tuple2_4c634254 { f_0: v_279, f_1: a3 };
r_282 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_280)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_281 = __f0;
r_282 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_282;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_283 = __f0;
r_284 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_284;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_285 = __f0;
t_286 = k_strata_kernel_transition_revoke_invitati_de52533c_u(x_146, v_285);
{ let __nm_s = t_286.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_287 = __f0;
t_288 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_286.f_1, v_287);
t_289 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_288);
{ let __nm_s = t_289;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_290 = __f0;
t_291 = Tstd_Tuple2_4c634254 { f_0: v_290, f_1: a3 };
r_293 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_291)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_292 = __f0;
r_293 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_292)) };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_293;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_294 = __f0;
r_295 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_294)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_295;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_296 = __f0;
v_297 = __f1;
t_298 = k_strata_kernel_transition_create_record_3fbdbfd9_u(x_146, x_145.clone(), v_296, v_297);
{ let __nm_s = t_298.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_299 = __f0;
t_300 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_298.f_1, v_299);
t_301 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_300);
{ let __nm_s = t_301;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_302 = __f0;
t_303 = Tstd_Tuple2_4c634254 { f_0: v_302, f_1: a3 };
r_305 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_303)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_304 = __f0;
r_305 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_305;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_306 = __f0;
r_307 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_306)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_307;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_308 = __f0;
v_309 = __f1;
v_310 = __f2;
v_311 = __f3;
t_312 = k_strata_kernel_transition_update_record_207d0249_u(x_146, x_145.clone(), v_308, v_309, v_310, v_311);
{ let __nm_s = t_312.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_313 = __f0;
t_314 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_312.f_1, v_313);
t_315 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_314);
{ let __nm_s = t_315;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_316 = __f0;
t_317 = Tstd_Tuple2_4c634254 { f_0: v_316, f_1: a3 };
r_319 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_317)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_318 = __f0;
r_319 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_318)) };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_319;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_320 = __f0;
r_321 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_320)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_321;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_322 = __f0;
v_323 = __f1;
v_324 = __f2;
t_325 = k_strata_kernel_transition_delete_record_a6b4552d_u(x_146, x_145.clone(), v_322, v_323, v_324);
{ let __nm_s = t_325.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_326 = __f0;
t_327 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_325.f_1, v_326);
t_328 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_327);
{ let __nm_s = t_328;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_329 = __f0;
t_330 = Tstd_Tuple2_4c634254 { f_0: v_329, f_1: a3 };
r_332 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_330)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
v_331 = __f0;
r_332 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
v_333 = __f0;
r_334 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_334;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_335 = __f0;
v_336 = __f1;
v_337 = __f2;
v_338 = __f3;
v_339 = __f4;
t_340 = k_strata_kernel_transition_erase_subject_394e9604_u(x_146, x_145.clone(), v_335, v_336, v_337, v_338, v_339);
{ let __nm_s = t_340.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_341 = __f0;
t_342 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_340.f_1, v_341);
t_343 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_342);
{ let __nm_s = t_343;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_344 = __f0;
t_345 = Tstd_Tuple2_4c634254 { f_0: v_344, f_1: a3 };
r_347 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_345)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_348 = __f0;
r_349 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_348)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_349;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_350 = __f0;
v_351 = __f1;
v_352 = __f2;
v_353 = __f3;
v_354 = __f4;
t_355 = k_strata_kernel_settings_write_setting_0e5ebbcf_u(v_101, a2.clone(), v_350, v_351, v_352, v_353, v_354);
{ let __nm_s = t_355;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f661cfd8::C0(__f0) => {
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
v_363 = __f0;
t_364 = Tstd_Tuple2_4c634254 { f_0: v_363, f_1: a3 };
r_366 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_364)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_367 = __f0;
r_368 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_367)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_368;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_369 = __f0;
v_370 = __f1;
v_371 = __f2;
x_372 = k_strata_kernel_operations_invoke_e24596bf_u(v_101, a0.f_2, a2.clone(), v_369, v_370, v_371);
{ let __nm_s = x_372;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_373 = __f0;
r_375 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, v_373);
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_376 = __f0;
t_377 = Tstd_Tuple2_4c634254 { f_0: v_376, f_1: a3 };
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_377)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_380 = __f0;
t_381 = k_strata_kernel_ledger_decide_intent_5ed19a96_u(a0, v_380, a2.clone());
{ let __nm_s = t_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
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
v_389 = __f0;
t_390 = Tstd_Tuple2_4c634254 { f_0: v_389, f_1: a3 };
r_392 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_390)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_393 = __f0;
r_394 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_393)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_394;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_395 = __f0;
t_396 = k_strata_kernel_ledger_transaction_decide_e1430ef2_u(a0, v_395, a2.clone());
{ let __nm_s = t_396;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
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
v_404 = __f0;
t_405 = Tstd_Tuple2_4c634254 { f_0: v_404, f_1: a3 };
r_407 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_405)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_408 = __f0;
r_409 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_408)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_409;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_410 = __f0;
v_411 = __f1;
t_412 = k_strata_kernel_ledger_expiry_decide_3899c10b_u(a0, v_410, v_411, a2.clone());
{ let __nm_s = t_412;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cbcfbeac::C0(__f0) => {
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
v_420 = __f0;
t_421 = Tstd_Tuple2_4c634254 { f_0: v_420, f_1: a3 };
r_423 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_421)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_424 = __f0;
r_425 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_424)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_425;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_426 = __f0;
v_427 = __f1;
t_428 = k_strata_kernel_retention_decide_ed997a8e_u(x_145.clone(), a2.clone(), v_426, v_427);
{ let __nm_s = t_428;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e5aa5ab::C0(__f0) => {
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
v_436 = __f0;
t_437 = Tstd_Tuple2_4c634254 { f_0: v_436, f_1: a3 };
r_439 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_437)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_440 = __f0;
r_441 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_440)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_441;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_442 = __f0;
v_443 = __f1;
t_444 = k_strata_kernel_computed_decide_refresh_04657cd8_u(x_145.clone(), v_101.f_5, a2.clone(), v_442, v_443);
{ let __nm_s = t_444;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c341a8c7::C0(__f0) => {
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
v_455 = __f0;
t_456 = Tstd_Tuple2_4c634254 { f_0: v_455, f_1: a3 };
r_458 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_456)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_459 = __f0;
r_460 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_459)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_460;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_461 = __f0;
v_462 = __f1;
v_463 = __f2;
t_464 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
t_465 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_461, v_462, t_464, v_463);
{ let __nm_s = t_465;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_466 = __f0;
t_467 = Tstd_Tuple2_4c634254 { f_0: v_466, f_1: a3 };
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_467)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_470 = __f0;
v_471 = __f1;
v_472 = __f2;
v_473 = __f3;
t_474 = k_strata_kernel_holds_decide_2123c8c5_u(a0, v_101, a2, a3.clone(), v_470, v_471, v_472, v_473);
{ let __nm_s = t_474;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_475 = __f0;
t_476 = Tstd_Tuple2_4c634254 { f_0: v_475, f_1: a3 };
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_476)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_479 = __f0;
v_480 = __f1;
v_481 = __f2;
t_482 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u(x_146, v_479, v_480, v_481);
{ let __nm_s = t_482.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
v_483 = __f0;
t_484 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_482.f_1, v_483);
t_485 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_484);
{ let __nm_s = t_485;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
v_486 = __f0;
t_487 = Tstd_Tuple2_4c634254 { f_0: v_486, f_1: a3 };
r_489 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_487)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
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
v_490 = __f0;
r_491 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_491;
}
_ => {
__nm_trap();
}
}
}
r_494 = r_492;
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
v_493 = __f0;
r_494 = v_493;
}
_ => {
__nm_trap();
}
}
}
r_496 = r_494;
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
v_495 = __f0;
r_496 = v_495;
}
_ => {
__nm_trap();
}
}
}
r_497 = r_496;
}
r_503 = r_497;
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
v_498 = __f0;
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
}
_ => {
__nm_trap();
}
}
}
r_513 = r_504;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_514 = __f0;
r_515 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_514)) };
}
_ => {
__nm_trap();
}
}
}
r_516 = r_515;
}
return r_516;
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_18: u8 = 0u8;
let mut t_19: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_20: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_30: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_34: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_35: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_36: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_38: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_39: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_40: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_42: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_43: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k0ba9f0e6();
t_1 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k1d30a3c4();
t_2 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_6 = t_3.f_1.f_0.clone();
t_7 = t_6.f_5.f_2;
t_8 = k_std_map_has_17017063_u(t_5, t_7, a2.clone());
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kb8f1d1f8();
t_11 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k397870d1();
t_12 = __nm_cat(t_11, &*{a2.f_0});
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_12);
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
r_40 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_3.f_1 };
} else {
t_15 = k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_k057f728f();
t_16 = { let mut __t = t_15; let __v = a2.clone(); __nm_push("strata.kernel.transition.revoke_scoped_role", &mut __t, __v); __t };
t_17 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_16);
{ let __nm_s = t_17.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_18 = __f0;
t_19 = t_17.f_1.f_0.clone();
t_20 = k_strata_kernel_scoped_without_one_97ca4600_u(t_19.f_5, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0() -> Tstrata_kernel_rules_Subject { __nm_konst(8681605180598453781u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_keee1d8e0__nm_init) }

fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a() -> Arc<String> { __nm_konst(17341378792777892529u64, "k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a", k_strata_kernel_transition_revoke_scoped_r_d6e43bd4_u_kf2d5688a__nm_init) }

pub fn k_strata_kernel_transition_transition_3bc2a4c6_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_1: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_2: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_3: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_4: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_5: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_7: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = k_std_map_empty_8547e1e9();
t_1 = k_std_map_empty_1508a53d();
t_2 = k_std_map_empty_4822490b();
t_3 = Tstrata_kernel_evolution_PinBook { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = k_strata_kernel_transition_transition_pinn_cb4d19b3_u(a0, a1, a2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_5 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_5.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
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
let mut t_0: Tstrata_types_Result_0c0a3f10 = Tstrata_types_Result_0c0a3f10::__nm_zero();
let mut v_1: Tstd_Tuple2_4c634254 = Tstd_Tuple2_4c634254::__nm_zero();
let mut v_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_3: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
t_0 = k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 0u8);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
v_1 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_1.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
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

