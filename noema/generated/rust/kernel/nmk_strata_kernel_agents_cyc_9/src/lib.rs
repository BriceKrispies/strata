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
use nmk_std_char_cyc_5::*;
use nmk_std_char_cyc_6::*;
use nmk_std_char_cyc_7::*;
use nmk_std_char_cyc_8::*;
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
use nmk_strata_kernel_agents_cyc_8::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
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
pub struct Tstd_Map_4e3826ac {
pub f_0: Arc<Vec<Tstd_Tuple2_624422cf>>,
}

impl Tstd_Map_4e3826ac {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_4e3826ac { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_7d548e85 {
pub f_0: Arc<Vec<Tstd_Tuple2_a59ed162>>,
}

impl Tstd_Map_7d548e85 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_7d548e85 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_ea03e5d9 {
pub f_0: Arc<Vec<Tstd_Tuple2_1bd63e95>>,
}

impl Tstd_Map_ea03e5d9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_ea03e5d9 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_f61abbab {
pub f_0: Arc<Vec<Tstd_Tuple2_e9b0dce8>>,
}

impl Tstd_Map_f61abbab {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_f61abbab { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_083e88ae {
C0,
C1(Tstrata_kernel_segments_Membership),
}
#[derive(Clone)]
pub struct Tstd_Option_083e88ae { pub v: Arc<__nm_Tstd_Option_083e88ae> }

impl Tstd_Option_083e88ae {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_156801cc {
C0,
C1(Tstrata_kernel_segments_Segment),
}
#[derive(Clone)]
pub struct Tstd_Option_156801cc { pub v: Arc<__nm_Tstd_Option_156801cc> }

impl Tstd_Option_156801cc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) } }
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
pub enum __nm_Tstd_Option_b2fc6127 {
C0,
C1(Tstrata_kernel_search_SearchCursor),
}
#[derive(Clone)]
pub struct Tstd_Option_b2fc6127 { pub v: Arc<__nm_Tstd_Option_b2fc6127> }

impl Tstd_Option_b2fc6127 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C0) } }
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
pub enum __nm_Tstd_Option_e5ee5a06 {
C0,
C1(Tstrata_kernel_segments_WriteConflict),
}
#[derive(Clone)]
pub struct Tstd_Option_e5ee5a06 { pub v: Arc<__nm_Tstd_Option_e5ee5a06> }

impl Tstd_Option_e5ee5a06 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Set_1e124318 {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
}

impl Tstd_Set_1e124318 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_1e124318 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Set_20622254 {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Referencing>>,
}

impl Tstd_Set_20622254 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_20622254 { f_0: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple2_13c9c744 {
pub f_0: Tstrata_kernel_segments_SegmentWrite,
pub f_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>,
}

impl Tstd_Tuple2_13c9c744 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_13c9c744 { f_0: Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_1bd63e95 {
pub f_0: Tstd_Tuple2_c10e9fdf,
pub f_1: Tstrata_kernel_segments_Wake,
}

impl Tstd_Tuple2_1bd63e95 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_1bd63e95 { f_0: Tstd_Tuple2_c10e9fdf { f_0: Tstrata_types_Timestamp { f_0: 0i64 }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_Wake { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_Timestamp { f_0: 0i64 } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_38149f98 {
pub f_0: u64,
pub f_1: Tstrata_kernel_segments_SegmentEvent,
}

impl Tstd_Tuple2_38149f98 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_38149f98 { f_0: 0u64, f_1: Tstrata_kernel_segments_SegmentEvent { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Timestamp { f_0: 0i64 }, f_2: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_3: Arc::<str>::from(""), f_4: Tstrata_types_SegmentMembershipEvent { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) }, f_3: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_4: 0u64, f_5: Tstrata_types_StateRevision { f_0: 0u64 }, f_6: 0u64 } } } }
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
pub struct Tstd_Tuple2_624422cf {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_kernel_segments_Segment,
}

impl Tstd_Tuple2_624422cf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_624422cf { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_Segment { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: 0u64, f_5: 0u8, f_6: 0u8, f_7: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_8: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_9: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_10: 0u8, f_11: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_12: 0u64, f_13: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_695b2d58 {
pub f_0: Big,
pub f_1: Arc<Vec<Tstd_Tuple2_38149f98>>,
}

impl Tstd_Tuple2_695b2d58 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_695b2d58 { f_0: Big::default(), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8a3fb8e3 {
pub f_0: Tstd_Set_1e124318,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Referencing>>,
}

impl Tstd_Tuple2_8a3fb8e3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8a3fb8e3 { f_0: Tstd_Set_1e124318 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_929602ba {
pub f_0: Tstrata_kernel_segments_Raw,
pub f_1: Arc<Vec<Arc<str>>>,
}

impl Tstd_Tuple2_929602ba {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_929602ba { f_0: Tstrata_kernel_segments_Raw { f_0: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_3c33daee { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8 }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_a59ed162 {
pub f_0: Tstd_Tuple2_1d799ad8,
pub f_1: Tstrata_kernel_segments_Batch,
}

impl Tstd_Tuple2_a59ed162 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a59ed162 { f_0: Tstd_Tuple2_1d799ad8 { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from("") }, f_1: Tstrata_kernel_segments_Batch { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) }, f_2: 0u64, f_3: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, f_4: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_5: 0u64, f_6: Tstrata_types_Timestamp { f_0: 0i64 } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_a9e8399a {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Referencing>>,
}

impl Tstd_Tuple2_a9e8399a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a9e8399a { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_ad799d75 {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_1: Tstrata_kernel_segments_BatchChange,
}

impl Tstd_Tuple2_ad799d75 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_ad799d75 { f_0: Arc::new(Vec::new()), f_1: Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(Tstrata_kernel_segments_Batch { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) }, f_2: 0u64, f_3: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, f_4: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_5: 0u64, f_6: Tstrata_types_Timestamp { f_0: 0i64 } })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_ae1a42f6 {
pub f_0: Tstrata_types_Result_d495bdd6,
pub f_1: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstd_Tuple2_ae1a42f6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_ae1a42f6 { f_0: Tstrata_types_Result_d495bdd6 { v: Arc::new(__nm_Tstrata_types_Result_d495bdd6::C0(Tstrata_kernel_segments_Analysis { f_0: Tstrata_kernel_segments_Reads { f_0: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_2a33b0c7 { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8, f_5: Big::default() }, f_1: 0u8 })) }, f_1: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple2_e6ca380d {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_1: Tstd_Option_9c2dd50d,
}

impl Tstd_Tuple2_e6ca380d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e6ca380d { f_0: Arc::new(Vec::new()), f_1: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e9b0dce8 {
pub f_0: Tstd_Tuple2_8b48a8ec,
pub f_1: Tstrata_kernel_segments_Membership,
}

impl Tstd_Tuple2_e9b0dce8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e9b0dce8 { f_0: Tstd_Tuple2_8b48a8ec { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_Membership { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstrata_types_Timestamp { f_0: 0i64 } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f875893f {
pub f_0: Tstrata_types_Result_8b9d1c78,
pub f_1: Tstrata_kernel_segments_SegmentTables,
}

impl Tstd_Tuple2_f875893f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f875893f { f_0: Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) }, f_1: Tstrata_kernel_segments_SegmentTables { f_0: Tstd_Map_4e3826ac { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_f61abbab { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_e1df743a { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7d548e85 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Set_129b97bf { f_0: Arc::new(Vec::new()) }, f_5: Arc::new(Vec::new()), f_6: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_fada4cb3 {
pub f_0: Tstrata_kernel_segments_Decided,
pub f_1: Tstd_Set_f609819e,
}

impl Tstd_Tuple2_fada4cb3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_fada4cb3 { f_0: Tstrata_kernel_segments_Decided { f_0: Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: Tstd_Set_f609819e { f_0: Arc::new(Vec::new()) } } }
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
pub f_2: Arc<str>,
}

impl Tstrata_kernel_query_plan_IndexPair {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_IndexPair { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_2: Arc::<str>::from("") } }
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
pub struct Tstrata_kernel_search_SearchCursor {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_RecordId,
}

impl Tstrata_kernel_search_SearchCursor {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_search_SearchCursor { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_RecordId { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Analysis {
pub f_0: Tstrata_kernel_segments_Reads,
pub f_1: u8,
}

impl Tstrata_kernel_segments_Analysis {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Analysis { f_0: Tstrata_kernel_segments_Reads { f_0: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_2a33b0c7 { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8, f_5: Big::default() }, f_1: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Batch {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_kernel_segments_BatchScope,
pub f_2: u64,
pub f_3: Tstd_Option_9c2dd50d,
pub f_4: Tstrata_types_SegmentReason,
pub f_5: u64,
pub f_6: Tstrata_types_Timestamp,
}

impl Tstrata_kernel_segments_Batch {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Batch { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) }, f_2: 0u64, f_3: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, f_4: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_5: 0u64, f_6: Tstrata_types_Timestamp { f_0: 0i64 } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_segments_BatchChange {
C0(Tstrata_kernel_segments_Batch),
C1(Tstrata_types_SegmentId, Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_segments_BatchChange { pub v: Arc<__nm_Tstrata_kernel_segments_BatchChange> }

impl Tstrata_kernel_segments_BatchChange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(Tstrata_kernel_segments_Batch { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) }, f_2: 0u64, f_3: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, f_4: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_5: 0u64, f_6: Tstrata_types_Timestamp { f_0: 0i64 } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_segments_BatchLoad {
C0(Tstrata_types_ObjectTypeId, Tstd_Option_9c2dd50d, u32),
C1(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId, Tstrata_types_RecordId, Tstd_Option_9c2dd50d, u32),
C2(Tstrata_types_SegmentId, Tstrata_types_Timestamp, u32),
}
#[derive(Clone)]
pub struct Tstrata_kernel_segments_BatchLoad { pub v: Arc<__nm_Tstrata_kernel_segments_BatchLoad> }

impl Tstrata_kernel_segments_BatchLoad {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, 0u32)) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_segments_BatchScope {
C0,
C1(Tstrata_types_FieldId, Tstrata_types_RecordId),
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_segments_BatchScope { pub v: Arc<__nm_Tstrata_kernel_segments_BatchScope> }

impl Tstrata_kernel_segments_BatchScope {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_ChangePlan {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Referencing>>,
}

impl Tstrata_kernel_segments_ChangePlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_ChangePlan { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Decided {
pub f_0: Tstrata_kernel_segments_SegmentWrite,
pub f_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>,
pub f_2: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstrata_kernel_segments_Decided {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Decided { f_0: Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Defined {
pub f_0: Tstrata_kernel_segments_Segment,
pub f_1: Tstrata_kernel_segments_SegmentWrite,
pub f_2: u8,
pub f_3: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstrata_kernel_segments_Defined {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Defined { f_0: Tstrata_kernel_segments_Segment { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: 0u64, f_5: 0u8, f_6: 0u8, f_7: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_8: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_9: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_10: 0u8, f_11: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_12: 0u64, f_13: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } }, f_1: Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } }, f_2: 0u8, f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Definition {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Arc<str>,
pub f_2: Tstrata_types_ObjectTypeId,
pub f_3: Tstrata_types_Expr,
pub f_4: Tstd_Option_e029f5cd,
pub f_5: Tstrata_types_FieldId,
pub f_6: u8,
}

impl Tstrata_kernel_segments_Definition {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Definition { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_5: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_6: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Evaluation {
pub f_0: u8,
pub f_1: Tstd_Option_b2614e51,
pub f_2: Arc<Vec<Tstrata_types_RecordId>>,
}

impl Tstrata_kernel_segments_Evaluation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Evaluation { f_0: 0u8, f_1: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_segments_Locate {
C0(Tstrata_types_RecordId),
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_segments_Locate { pub v: Arc<__nm_Tstrata_kernel_segments_Locate> }

impl Tstrata_kernel_segments_Locate {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(Tstrata_types_RecordId { f_0: 0u64 })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Membership {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: u64,
pub f_3: Tstrata_types_Timestamp,
}

impl Tstrata_kernel_segments_Membership {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Membership { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstrata_types_Timestamp { f_0: 0i64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_MembershipChange {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: Tstd_Option_083e88ae,
pub f_3: Tstd_Option_083e88ae,
}

impl Tstrata_kernel_segments_MembershipChange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_MembershipChange { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) }, f_3: Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Occasion {
pub f_0: Tstrata_types_SegmentReason,
pub f_1: u64,
pub f_2: Tstrata_types_StateRevision,
pub f_3: Tstrata_types_Timestamp,
}

impl Tstrata_kernel_segments_Occasion {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Occasion { f_0: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_1: 0u64, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: Tstrata_types_Timestamp { f_0: 0i64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Raw {
pub f_0: Tstd_Set_284063f7,
pub f_1: u8,
pub f_2: Tstd_Map_3c33daee,
pub f_3: u8,
pub f_4: u8,
}

impl Tstrata_kernel_segments_Raw {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Raw { f_0: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_3c33daee { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Reads {
pub f_0: Tstd_Set_9f8c6afd,
pub f_1: u8,
pub f_2: Tstd_Map_2a33b0c7,
pub f_3: u8,
pub f_4: u8,
pub f_5: Big,
}

impl Tstrata_kernel_segments_Reads {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Reads { f_0: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_2a33b0c7 { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8, f_5: Big::default() } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Referencing {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_types_ObjectTypeId,
pub f_2: Tstrata_types_FieldId,
pub f_3: Tstrata_types_RecordId,
}

impl Tstrata_kernel_segments_Referencing {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Referencing { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_RecordId { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Rows {
pub f_0: Tstd_Set_f609819e,
pub f_1: Tstd_Map_f61abbab,
pub f_2: Tstd_Map_e1df743a,
pub f_3: Tstd_Set_129b97bf,
}

impl Tstrata_kernel_segments_Rows {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Rows { f_0: Tstd_Set_f609819e { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_f61abbab { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_e1df743a { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_129b97bf { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Seen {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: Tstd_Option_083e88ae,
pub f_3: Tstd_Option_b2614e51,
}

impl Tstrata_kernel_segments_Seen {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Seen { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) }, f_3: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Segment {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Arc<str>,
pub f_2: Tstrata_types_ObjectTypeId,
pub f_3: Tstrata_types_Expr,
pub f_4: u64,
pub f_5: u8,
pub f_6: u8,
pub f_7: Tstd_Option_e029f5cd,
pub f_8: Tstd_Option_1e1b3699,
pub f_9: Tstrata_types_FieldId,
pub f_10: u8,
pub f_11: Tstrata_types_SchemaVersion,
pub f_12: u64,
pub f_13: Tstd_Option_b2614e51,
}

impl Tstrata_kernel_segments_Segment {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Segment { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: 0u64, f_5: 0u8, f_6: 0u8, f_7: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_8: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_9: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_10: 0u8, f_11: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_12: 0u64, f_13: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_SegmentEvent {
pub f_0: Tstrata_types_TenantId,
pub f_1: Tstrata_types_Timestamp,
pub f_2: Tstrata_types_Principal,
pub f_3: Arc<str>,
pub f_4: Tstrata_types_SegmentMembershipEvent,
}

impl Tstrata_kernel_segments_SegmentEvent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_SegmentEvent { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Timestamp { f_0: 0i64 }, f_2: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_3: Arc::<str>::from(""), f_4: Tstrata_types_SegmentMembershipEvent { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) }, f_3: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_4: 0u64, f_5: Tstrata_types_StateRevision { f_0: 0u64 }, f_6: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_SegmentTables {
pub f_0: Tstd_Map_4e3826ac,
pub f_1: Tstd_Map_f61abbab,
pub f_2: Tstd_Map_e1df743a,
pub f_3: Tstd_Map_7d548e85,
pub f_4: Tstd_Set_129b97bf,
pub f_5: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>,
pub f_6: u64,
}

impl Tstrata_kernel_segments_SegmentTables {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_SegmentTables { f_0: Tstd_Map_4e3826ac { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_f61abbab { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_e1df743a { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_7d548e85 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Set_129b97bf { f_0: Arc::new(Vec::new()) }, f_5: Arc::new(Vec::new()), f_6: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_SegmentWrite {
pub f_0: Tstd_Map_b7f1bec7,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Seen>>,
pub f_2: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>,
pub f_3: Arc<Vec<Tstrata_kernel_segments_Segment>>,
pub f_4: Arc<Vec<Tstrata_types_SegmentId>>,
pub f_5: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>,
pub f_6: Arc<Vec<Tstrata_kernel_segments_WakeChange>>,
pub f_7: Arc<Vec<Tstrata_types_SegmentId>>,
pub f_8: Arc<Vec<Tstrata_kernel_segments_BatchChange>>,
pub f_9: Arc<Vec<Tstrata_types_PrincipalId>>,
pub f_10: Arc<Vec<Tstd_Tuple2_34d9bee5>>,
pub f_11: Tstd_Option_52fe3950,
}

impl Tstrata_kernel_segments_SegmentWrite {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Target {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: Tstrata_kernel_segments_Locate,
}

impl Tstrata_kernel_segments_Target {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Target { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(Tstrata_types_RecordId { f_0: 0u64 })) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Wake {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: Tstrata_types_Timestamp,
}

impl Tstrata_kernel_segments_Wake {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Wake { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_Timestamp { f_0: 0i64 } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_segments_WakeChange {
C0(Tstrata_kernel_segments_Wake),
C1(Tstrata_types_SegmentId, Tstrata_types_PrincipalId),
}
#[derive(Clone)]
pub struct Tstrata_kernel_segments_WakeChange { pub v: Arc<__nm_Tstrata_kernel_segments_WakeChange> }

impl Tstrata_kernel_segments_WakeChange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(Tstrata_kernel_segments_Wake { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_Timestamp { f_0: 0i64 } })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_WriteConflict {
pub f_0: Arc<str>,
}

impl Tstrata_kernel_segments_WriteConflict {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_WriteConflict { f_0: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_3861bb73 {
C0(Tstrata_kernel_segments_Decided),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_3861bb73 { pub v: Arc<__nm_Tstrata_types_Result_3861bb73> }

impl Tstrata_types_Result_3861bb73 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(Tstrata_kernel_segments_Decided { f_0: Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_44c501b1 {
C0(Tstd_Tuple2_fada4cb3),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_44c501b1 { pub v: Arc<__nm_Tstrata_types_Result_44c501b1> }

impl Tstrata_types_Result_44c501b1 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(Tstd_Tuple2_fada4cb3 { f_0: Tstrata_kernel_segments_Decided { f_0: Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: Tstd_Set_f609819e { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_472c5b80 {
C0(Tstrata_kernel_segments_Evaluation),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_472c5b80 { pub v: Arc<__nm_Tstrata_types_Result_472c5b80> }

impl Tstrata_types_Result_472c5b80 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_472c5b80 { v: Arc::new(__nm_Tstrata_types_Result_472c5b80::C0(Tstrata_kernel_segments_Evaluation { f_0: 0u8, f_1: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) }, f_2: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_8b9d1c78 {
C0(u8),
C1(Tstrata_kernel_segments_WriteConflict),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_8b9d1c78 { pub v: Arc<__nm_Tstrata_types_Result_8b9d1c78> }

impl Tstrata_types_Result_8b9d1c78 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_971ee488 {
C0(Tstrata_kernel_segments_Analysis),
C1(Arc<Vec<Arc<str>>>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_971ee488 { pub v: Arc<__nm_Tstrata_types_Result_971ee488> }

impl Tstrata_types_Result_971ee488 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C0(Tstrata_kernel_segments_Analysis { f_0: Tstrata_kernel_segments_Reads { f_0: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_2a33b0c7 { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8, f_5: Big::default() }, f_1: 0u8 })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_af620026 {
C0(Tstrata_kernel_segments_Defined),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_af620026 { pub v: Arc<__nm_Tstrata_types_Result_af620026> }

impl Tstrata_types_Result_af620026 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C0(Tstrata_kernel_segments_Defined { f_0: Tstrata_kernel_segments_Segment { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: 0u64, f_5: 0u8, f_6: 0u8, f_7: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_8: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_9: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_10: 0u8, f_11: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_12: 0u64, f_13: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } }, f_1: Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } }, f_2: 0u8, f_3: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_c4b92de2 {
C0(Tstrata_kernel_segments_Definition),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_c4b92de2 { pub v: Arc<__nm_Tstrata_types_Result_c4b92de2> }

impl Tstrata_types_Result_c4b92de2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(Tstrata_kernel_segments_Definition { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_5: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_6: 0u8 })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_d495bdd6 {
C0(Tstrata_kernel_segments_Analysis),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_d495bdd6 { pub v: Arc<__nm_Tstrata_types_Result_d495bdd6> }

impl Tstrata_types_Result_d495bdd6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_d495bdd6 { v: Arc::new(__nm_Tstrata_types_Result_d495bdd6::C0(Tstrata_kernel_segments_Analysis { f_0: Tstrata_kernel_segments_Reads { f_0: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_2a33b0c7 { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8, f_5: Big::default() }, f_1: 0u8 })) } }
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

pub fn k_std_Option_eq_730f7d7b_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>, mut a1: Tstd_Option_083e88ae, mut a2: Tstd_Option_083e88ae) -> u8 {
let mut v_0: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut v_8: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_1 = Big::S(0i64);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_4 = Big::S(0i64);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_beq(x_2, x_5);
if (t_6) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_8 = __f0.clone();
t_9 = (&*(a0))(v_7);
r_10 = (&*(t_9))(v_8);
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
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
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

pub fn k_std_array_any_831478f2_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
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

pub fn k_std_array_bsearch_116d8d70_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf>, mut a2: Arc<Vec<Tstd_Tuple2_1bd63e95>>, mut a3: Tstd_Tuple2_c10e9fdf) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_15fef159_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_8cc7a6d4_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>, mut a2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a3: Tstrata_kernel_query_plan_IndexPair) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_5568061c_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_9922ad79_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId>, mut a2: Arc<Vec<Tstd_Tuple2_624422cf>>, mut a3: Tstrata_types_SegmentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_45b8208f_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_ad95daff_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec>, mut a2: Arc<Vec<Tstd_Tuple2_e9b0dce8>>, mut a3: Tstd_Tuple2_8b48a8ec) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_e15bcbdf_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_b81fc6a1_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>, mut a2: Arc<Vec<Tstd_Tuple2_c9bbe0e9>>, mut a3: Tstrata_types_FieldId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_3e771657_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_f878cb23_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8>, mut a2: Arc<Vec<Tstd_Tuple2_a59ed162>>, mut a3: Tstd_Tuple2_1d799ad8) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6ae6083e_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_15fef159_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf>, mut a2: Arc<Vec<Tstd_Tuple2_1bd63e95>>, mut a3: Tstd_Tuple2_c10e9fdf, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_1bd63e95 = Tstd_Tuple2_1bd63e95::__nm_zero();
let mut t_8: Tstd_Tuple2_c10e9fdf = Tstd_Tuple2_c10e9fdf::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_c10e9fdf| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c10e9fdf| -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf> = (Arc::new(|_p0: Tstd_Tuple2_1bd63e95| -> Tstd_Tuple2_c10e9fdf { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple2_c10e9fdf = Tstd_Tuple2_c10e9fdf::__nm_zero();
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

pub fn k_std_array_bsearch_go_45b8208f_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId>, mut a2: Arc<Vec<Tstd_Tuple2_624422cf>>, mut a3: Tstrata_types_SegmentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_624422cf = Tstd_Tuple2_624422cf::__nm_zero();
let mut t_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId> = (Arc::new(|_p0: Tstd_Tuple2_624422cf| -> Tstrata_types_SegmentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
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

pub fn k_std_array_bsearch_go_5568061c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>, mut a2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a3: Tstrata_kernel_query_plan_IndexPair, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_query_plan_IndexPair = Tstrata_kernel_query_plan_IndexPair::__nm_zero();
let mut t_8: Tstrata_kernel_query_plan_IndexPair = Tstrata_kernel_query_plan_IndexPair::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_query_plan_IndexPair| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_query_plan_IndexPair| -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair> = (Arc::new(|_p0: Tstrata_kernel_query_plan_IndexPair| -> Tstrata_kernel_query_plan_IndexPair { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_query_plan_IndexPair = Tstrata_kernel_query_plan_IndexPair::__nm_zero();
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

pub fn k_std_array_bsearch_go_6ae6083e_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8>, mut a2: Arc<Vec<Tstd_Tuple2_a59ed162>>, mut a3: Tstd_Tuple2_1d799ad8, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_a59ed162 = Tstd_Tuple2_a59ed162::__nm_zero();
let mut t_8: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8> = (Arc::new(|_p0: Tstd_Tuple2_a59ed162| -> Tstd_Tuple2_1d799ad8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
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

pub fn k_std_array_bsearch_go_e15bcbdf_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec>, mut a2: Arc<Vec<Tstd_Tuple2_e9b0dce8>>, mut a3: Tstd_Tuple2_8b48a8ec, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut t_8: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec> = (Arc::new(|_p0: Tstd_Tuple2_e9b0dce8| -> Tstd_Tuple2_8b48a8ec { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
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

pub fn k_std_array_concat_128e5b09_u(mut a0: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>, mut a1: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>) -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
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

pub fn k_std_array_concat_214f5834_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Seen>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Seen>>) -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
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

pub fn k_std_array_concat_304517c8_u(mut a0: Arc<Vec<Tstd_Tuple2_624422cf>>, mut a1: Arc<Vec<Tstd_Tuple2_624422cf>>) -> Arc<Vec<Tstd_Tuple2_624422cf>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_624422cf = Tstd_Tuple2_624422cf::__nm_zero();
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

pub fn k_std_array_concat_3b74f0db_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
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

pub fn k_std_array_concat_3f549baf_u(mut a0: Arc<Vec<Tstd_Tuple2_1bd63e95>>, mut a1: Arc<Vec<Tstd_Tuple2_1bd63e95>>) -> Arc<Vec<Tstd_Tuple2_1bd63e95>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_1bd63e95 = Tstd_Tuple2_1bd63e95::__nm_zero();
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

pub fn k_std_array_concat_61b16e83_u(mut a0: Arc<Vec<Tstrata_kernel_segments_BatchChange>>, mut a1: Arc<Vec<Tstrata_kernel_segments_BatchChange>>) -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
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

pub fn k_std_array_concat_7cbc7642_u(mut a0: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>, mut a1: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_SegmentEvent = Tstrata_kernel_segments_SegmentEvent::__nm_zero();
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

pub fn k_std_array_concat_8b327ee1_u(mut a0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a1: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>) -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> {
let mut t_0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_query_plan_IndexPair = Tstrata_kernel_query_plan_IndexPair::__nm_zero();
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

pub fn k_std_array_concat_ecc93a56_u(mut a0: Arc<Vec<Tstrata_kernel_segments_WakeChange>>, mut a1: Arc<Vec<Tstrata_kernel_segments_WakeChange>>) -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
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

pub fn k_std_array_concat_ef3320f7_u(mut a0: Arc<Vec<Tstd_Tuple2_e9b0dce8>>, mut a1: Arc<Vec<Tstd_Tuple2_e9b0dce8>>) -> Arc<Vec<Tstd_Tuple2_e9b0dce8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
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

pub fn k_std_array_concat_fa1b298b_u(mut a0: Arc<Vec<Tstd_Tuple2_a59ed162>>, mut a1: Arc<Vec<Tstd_Tuple2_a59ed162>>) -> Arc<Vec<Tstd_Tuple2_a59ed162>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_a59ed162 = Tstd_Tuple2_a59ed162::__nm_zero();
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

pub fn k_std_array_filter_0e0a20b9_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_e9b0dce8>>) -> Arc<Vec<Tstd_Tuple2_e9b0dce8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e9b0dce8>::new());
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

pub fn k_std_array_filter_2844d08f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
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

pub fn k_std_array_filter_3cda37ee_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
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

pub fn k_std_array_filter_bb260ee4_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_a59ed162>>) -> Arc<Vec<Tstd_Tuple2_a59ed162>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_a59ed162 = Tstd_Tuple2_a59ed162::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a59ed162>::new());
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

pub fn k_std_array_filter_d2b0d7f3_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Wake>::new());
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

pub fn k_std_array_insert_at_3526934f_u(mut a0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>>, mut a1: Big, mut a2: Tstrata_kernel_query_plan_IndexPair) -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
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
return k_std_array_concat_8b327ee1_u(t_3, t_7);
}

pub fn k_std_array_insert_at_4640dfac_u(mut a0: Arc<Vec<Tstd_Tuple2_624422cf>>, mut a1: Big, mut a2: Tstd_Tuple2_624422cf) -> Arc<Vec<Tstd_Tuple2_624422cf>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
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
return k_std_array_concat_304517c8_u(t_3, t_7);
}

pub fn k_std_array_insert_at_5df2a0ba_u(mut a0: Arc<Vec<Tstd_Tuple2_a59ed162>>, mut a1: Big, mut a2: Tstd_Tuple2_a59ed162) -> Arc<Vec<Tstd_Tuple2_a59ed162>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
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
return k_std_array_concat_fa1b298b_u(t_3, t_7);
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

pub fn k_std_array_insert_at_d0c430a5_u(mut a0: Arc<Vec<Tstd_Tuple2_1bd63e95>>, mut a1: Big, mut a2: Tstd_Tuple2_1bd63e95) -> Arc<Vec<Tstd_Tuple2_1bd63e95>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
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
return k_std_array_concat_3f549baf_u(t_3, t_7);
}

pub fn k_std_array_insert_at_ffef30de_u(mut a0: Arc<Vec<Tstd_Tuple2_e9b0dce8>>, mut a1: Big, mut a2: Tstd_Tuple2_e9b0dce8) -> Arc<Vec<Tstd_Tuple2_e9b0dce8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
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
return k_std_array_concat_ef3320f7_u(t_3, t_7);
}

pub fn k_std_array_remove_at_58e08ed1_u(mut a0: Arc<Vec<Tstd_Tuple2_a59ed162>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_a59ed162>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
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
return k_std_array_concat_fa1b298b_u(t_2, t_10);
}

pub fn k_std_array_remove_at_b7a610ad_u(mut a0: Arc<Vec<Tstd_Tuple2_e9b0dce8>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_e9b0dce8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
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
return k_std_array_concat_ef3320f7_u(t_2, t_10);
}

pub fn k_std_array_remove_at_cf697ab3_u(mut a0: Arc<Vec<Tstd_Tuple2_624422cf>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_624422cf>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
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
return k_std_array_concat_304517c8_u(t_2, t_10);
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

pub fn k_std_fst_2f65640d(mut a0: Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8 {
return a0.f_0.clone();
}

pub fn k_std_fst_35ea3b65(mut a0: Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec {
return a0.f_0.clone();
}

pub fn k_std_fst_d57d5c90(mut a0: Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId {
return a0.f_0.clone();
}

pub fn k_std_fst_dbe8a887(mut a0: Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf {
return a0.f_0.clone();
}

pub fn k_std_fst_f0eba4ae(mut a0: Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId {
return a0.f_0.clone();
}

fn k_std_map_empty_51e94c29__nm_init() -> Tstd_Map_7d548e85 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_a59ed162>::new());
return Tstd_Map_7d548e85 { f_0: t_0 };
}

pub fn k_std_map_empty_51e94c29() -> Tstd_Map_7d548e85 {
thread_local! { static __NM_C: Tstd_Map_7d548e85 = k_std_map_empty_51e94c29__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_map_empty_a91645f9__nm_init() -> Tstd_Map_f61abbab {
let mut t_0: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_e9b0dce8>::new());
return Tstd_Map_f61abbab { f_0: t_0 };
}

pub fn k_std_map_empty_a91645f9() -> Tstd_Map_f61abbab {
thread_local! { static __NM_C: Tstd_Map_f61abbab = k_std_map_empty_a91645f9__nm_init(); }
__NM_C.with(|c| c.clone())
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

fn k_std_map_empty_c8a1f4a8__nm_init() -> Tstd_Map_ea03e5d9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_1bd63e95>::new());
return Tstd_Map_ea03e5d9 { f_0: t_0 };
}

pub fn k_std_map_empty_c8a1f4a8() -> Tstd_Map_ea03e5d9 {
thread_local! { static __NM_C: Tstd_Map_ea03e5d9 = k_std_map_empty_c8a1f4a8__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_192c32de(mut a0: Tstd_Map_1853843c) -> Arc<Vec<Tstd_Tuple2_c9bbe0e9>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_b132876b(mut a0: Tstd_Map_f61abbab) -> Arc<Vec<Tstd_Tuple2_e9b0dce8>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_be3140fe(mut a0: Tstd_Map_ea03e5d9) -> Arc<Vec<Tstd_Tuple2_1bd63e95>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_ca2e8553(mut a0: Tstd_Map_4e3826ac) -> Arc<Vec<Tstd_Tuple2_624422cf>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_cd9bc3ee(mut a0: Tstd_Map_7d548e85) -> Arc<Vec<Tstd_Tuple2_a59ed162>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_3c6714a7_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>, mut a1: Tstd_Map_f61abbab, mut a2: Tstd_Tuple2_8b48a8ec) -> Tstd_Option_083e88ae {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut t_6: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_7: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
x_0 = k_std_map_search_982e568c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b132876b(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_6)) };
} else {
r_7 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
}
return r_7;
}

pub fn k_std_map_get_8ed3a841_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4e3826ac, mut a2: Tstrata_types_SegmentId) -> Tstd_Option_156801cc {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_624422cf = Tstd_Tuple2_624422cf::__nm_zero();
let mut t_6: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_7: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
x_0 = k_std_map_search_8dc04049_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ca2e8553(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_6)) };
} else {
r_7 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
return r_7;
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

pub fn k_std_map_has_414f7b2e_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4e3826ac, mut a2: Tstrata_types_SegmentId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_8dc04049_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_6f2c3a77_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>, mut a1: Tstd_Map_7d548e85, mut a2: Tstd_Tuple2_1d799ad8, mut a3: Tstrata_kernel_segments_Batch) -> Tstd_Map_7d548e85 {
let mut x_0: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_a59ed162 = Tstd_Tuple2_a59ed162::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_a59ed162 = Tstd_Tuple2_a59ed162::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_cd9bc3ee(a1.clone());
x_1 = k_std_map_search_0203c8ec_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_a59ed162 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_a59ed162 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_5df2a0ba_u(x_0, t_8, t_9);
}
return Tstd_Map_7d548e85 { f_0: r_10 };
}

pub fn k_std_map_insert_73906b2b_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4e3826ac, mut a2: Tstrata_types_SegmentId, mut a3: Tstrata_kernel_segments_Segment) -> Tstd_Map_4e3826ac {
let mut x_0: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_624422cf = Tstd_Tuple2_624422cf::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_624422cf = Tstd_Tuple2_624422cf::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_ca2e8553(a1.clone());
x_1 = k_std_map_search_8dc04049_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_624422cf { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_624422cf { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_4640dfac_u(x_0, t_8, t_9);
}
return Tstd_Map_4e3826ac { f_0: r_10 };
}

pub fn k_std_map_insert_a0145e2a_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>, mut a1: Tstd_Map_f61abbab, mut a2: Tstd_Tuple2_8b48a8ec, mut a3: Tstrata_kernel_segments_Membership) -> Tstd_Map_f61abbab {
let mut x_0: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_b132876b(a1.clone());
x_1 = k_std_map_search_982e568c_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_e9b0dce8 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_e9b0dce8 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_ffef30de_u(x_0, t_8, t_9);
}
return Tstd_Map_f61abbab { f_0: r_10 };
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

pub fn k_std_map_insert_eb522d52_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>, mut a1: Tstd_Map_ea03e5d9, mut a2: Tstd_Tuple2_c10e9fdf, mut a3: Tstrata_kernel_segments_Wake) -> Tstd_Map_ea03e5d9 {
let mut x_0: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_1bd63e95 = Tstd_Tuple2_1bd63e95::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_1bd63e95 = Tstd_Tuple2_1bd63e95::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_be3140fe(a1.clone());
x_1 = k_std_map_search_ff5382dd_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_1bd63e95 { f_0: a2, f_1: a3 };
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
t_9 = Tstd_Tuple2_1bd63e95 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_d0c430a5_u(x_0, t_8, t_9);
}
return Tstd_Map_ea03e5d9 { f_0: r_10 };
}

pub fn k_std_map_of_entries_08d7a924_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_a59ed162>>) -> Tstd_Map_7d548e85 {
let mut t_0: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_1: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_2: Tstd_Tuple2_a59ed162 = Tstd_Tuple2_a59ed162::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_7: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
t_0 = k_std_map_empty_51e94c29();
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
t_1 = k_std_map_insert_6f2c3a77_u(a0.clone(), t_1, t_6, t_7);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_map_of_entries_25392e16_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_1bd63e95>>) -> Tstd_Map_ea03e5d9 {
let mut t_0: Tstd_Map_ea03e5d9 = Tstd_Map_ea03e5d9::__nm_zero();
let mut t_1: Tstd_Map_ea03e5d9 = Tstd_Map_ea03e5d9::__nm_zero();
let mut t_2: Tstd_Tuple2_1bd63e95 = Tstd_Tuple2_1bd63e95::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstd_Tuple2_c10e9fdf = Tstd_Tuple2_c10e9fdf::__nm_zero();
let mut t_7: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
t_0 = k_std_map_empty_c8a1f4a8();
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
t_1 = k_std_map_insert_eb522d52_u(a0.clone(), t_1, t_6, t_7);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_map_of_entries_5d6362fe_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_e9b0dce8>>) -> Tstd_Map_f61abbab {
let mut t_0: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_1: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_2: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_7: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
t_0 = k_std_map_empty_a91645f9();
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
t_1 = k_std_map_insert_a0145e2a_u(a0.clone(), t_1, t_6, t_7);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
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

pub fn k_std_map_remove_163b928a_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4e3826ac, mut a2: Tstrata_types_SegmentId) -> Tstd_Map_4e3826ac {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
x_0 = k_std_map_search_8dc04049_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ca2e8553(a1);
t_4 = k_std_array_remove_at_cf697ab3_u(t_3, x_0);
r_5 = Tstd_Map_4e3826ac { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_1b464019_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>, mut a1: Tstd_Map_7d548e85, mut a2: Tstd_Tuple2_1d799ad8) -> Tstd_Map_7d548e85 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
x_0 = k_std_map_search_0203c8ec_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_cd9bc3ee(a1);
t_4 = k_std_array_remove_at_58e08ed1_u(t_3, x_0);
r_5 = Tstd_Map_7d548e85 { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_remove_89fdfbc4_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>, mut a1: Tstd_Map_f61abbab, mut a2: Tstd_Tuple2_8b48a8ec) -> Tstd_Map_f61abbab {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
x_0 = k_std_map_search_982e568c_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_b132876b(a1);
t_4 = k_std_array_remove_at_b7a610ad_u(t_3, x_0);
r_5 = Tstd_Map_f61abbab { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_search_0203c8ec_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>, mut a1: Tstd_Map_7d548e85, mut a2: Tstd_Tuple2_1d799ad8) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8> = (Arc::new(|_p0: Tstd_Tuple2_a59ed162| -> Tstd_Tuple2_1d799ad8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8>);
let mut t_1: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> Tstd_Tuple2_1d799ad8 { k_std_fst_2f65640d(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8>) };
t_1 = k_std_map_entries_cd9bc3ee(a1);
return k_std_array_bsearch_f878cb23_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_39e94165_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>, mut a1: Tstd_Map_1853843c, mut a2: Tstrata_types_FieldId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId> = (Arc::new(|_p0: Tstd_Tuple2_c9bbe0e9| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_c9bbe0e9>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_c9bbe0e9| -> Tstrata_types_FieldId { k_std_fst_f0eba4ae(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_c9bbe0e9) -> Tstrata_types_FieldId>) };
t_1 = k_std_map_entries_192c32de(a1);
return k_std_array_bsearch_b81fc6a1_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_8dc04049_u(mut a0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_4e3826ac, mut a2: Tstrata_types_SegmentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId> = (Arc::new(|_p0: Tstd_Tuple2_624422cf| -> Tstrata_types_SegmentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_624422cf| -> Tstrata_types_SegmentId { k_std_fst_d57d5c90(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_types_SegmentId>) };
t_1 = k_std_map_entries_ca2e8553(a1);
return k_std_array_bsearch_9922ad79_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_982e568c_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>, mut a1: Tstd_Map_f61abbab, mut a2: Tstd_Tuple2_8b48a8ec) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec> = (Arc::new(|_p0: Tstd_Tuple2_e9b0dce8| -> Tstd_Tuple2_8b48a8ec { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec>);
let mut t_1: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_e9b0dce8| -> Tstd_Tuple2_8b48a8ec { k_std_fst_35ea3b65(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstd_Tuple2_8b48a8ec>) };
t_1 = k_std_map_entries_b132876b(a1);
return k_std_array_bsearch_ad95daff_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_ff5382dd_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>, mut a1: Tstd_Map_ea03e5d9, mut a2: Tstd_Tuple2_c10e9fdf) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf> = (Arc::new(|_p0: Tstd_Tuple2_1bd63e95| -> Tstd_Tuple2_c10e9fdf { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf>);
let mut t_1: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_1bd63e95| -> Tstd_Tuple2_c10e9fdf { k_std_fst_dbe8a887(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf>) };
t_1 = k_std_map_entries_be3140fe(a1);
return k_std_array_bsearch_116d8d70_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_values_488a60e1(mut a0: Tstd_Map_4e3826ac) -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_624422cf>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_kernel_segments_Segment> = (Arc::new(|_p0: Tstd_Tuple2_624422cf| -> Tstrata_kernel_segments_Segment { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_kernel_segments_Segment>);
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_ca2e8553(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_624422cf| -> Tstrata_kernel_segments_Segment { k_std_snd_655b78ae(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_624422cf) -> Tstrata_kernel_segments_Segment>) };
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_6e76d91f(mut a0: Tstd_Map_f61abbab) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstrata_kernel_segments_Membership> = (Arc::new(|_p0: Tstd_Tuple2_e9b0dce8| -> Tstrata_kernel_segments_Membership { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstrata_kernel_segments_Membership>);
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_b132876b(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_e9b0dce8| -> Tstrata_kernel_segments_Membership { k_std_snd_4e2dbaec(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> Tstrata_kernel_segments_Membership>) };
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_values_e28ff545(mut a0: Tstd_Map_ea03e5d9) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstrata_kernel_segments_Wake> = (Arc::new(|_p0: Tstd_Tuple2_1bd63e95| -> Tstrata_kernel_segments_Wake { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstrata_kernel_segments_Wake>);
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_be3140fe(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_1bd63e95| -> Tstrata_kernel_segments_Wake { k_std_snd_43148936(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_1bd63e95) -> Tstrata_kernel_segments_Wake>) };
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Wake>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.values");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.values", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_set_elements_605ceef8(mut a0: Tstd_Set_20622254) -> Arc<Vec<Tstrata_kernel_segments_Referencing>> {
return a0.f_0.clone();
}

pub fn k_std_set_elements_944847fe(mut a0: Tstd_Set_79a5675e) -> Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> {
return a0.f_0.clone();
}

pub fn k_std_set_elements_c3cea6e8(mut a0: Tstd_Set_1e124318) -> Arc<Vec<Tstrata_kernel_segments_Target>> {
return a0.f_0.clone();
}

fn k_std_set_empty_1d526e9c__nm_init() -> Tstd_Set_1e124318 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
return Tstd_Set_1e124318 { f_0: t_0 };
}

pub fn k_std_set_empty_1d526e9c() -> Tstd_Set_1e124318 {
thread_local! { static __NM_C: Tstd_Set_1e124318 = k_std_set_empty_1d526e9c__nm_init(); }
__NM_C.with(|c| c.clone())
}

fn k_std_set_empty_9c2f6ff5__nm_init() -> Tstd_Set_79a5675e {
let mut t_0: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_query_plan_IndexPair>::new());
return Tstd_Set_79a5675e { f_0: t_0 };
}

pub fn k_std_set_empty_9c2f6ff5() -> Tstd_Set_79a5675e {
thread_local! { static __NM_C: Tstd_Set_79a5675e = k_std_set_empty_9c2f6ff5__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_set_insert_f3a8705b_u(mut a0: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>, mut a1: Tstd_Set_79a5675e, mut a2: Tstrata_kernel_query_plan_IndexPair) -> Tstd_Set_79a5675e {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair> = (Arc::new(|_p0: Tstrata_kernel_query_plan_IndexPair| -> Tstrata_kernel_query_plan_IndexPair { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>);
let mut t_2: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_79a5675e = Tstd_Set_79a5675e::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_query_plan_IndexPair| -> Tstrata_kernel_query_plan_IndexPair { k_std_set_insert_f3a8705b_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstrata_kernel_query_plan_IndexPair>) };
t_2 = k_std_set_elements_944847fe(a1.clone());
x_3 = k_std_array_bsearch_8cc7a6d4_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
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
let mut t_0: Tstd_Set_79a5675e = Tstd_Set_79a5675e::__nm_zero();
let mut t_1: Tstd_Set_79a5675e = Tstd_Set_79a5675e::__nm_zero();
let mut t_2: Tstrata_kernel_query_plan_IndexPair = Tstrata_kernel_query_plan_IndexPair::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_empty_9c2f6ff5();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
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

pub fn k_std_snd_43148936(mut a0: Tstd_Tuple2_1bd63e95) -> Tstrata_kernel_segments_Wake {
return a0.f_1.clone();
}

pub fn k_std_snd_4e2dbaec(mut a0: Tstd_Tuple2_e9b0dce8) -> Tstrata_kernel_segments_Membership {
return a0.f_1.clone();
}

pub fn k_std_snd_655b78ae(mut a0: Tstd_Tuple2_624422cf) -> Tstrata_kernel_segments_Segment {
return a0.f_1.clone();
}

pub fn k_strata_kernel_ledger_Reach_eq_a68607cf_u(mut a0: Tstrata_kernel_ledger_Reach, mut a1: Tstrata_kernel_ledger_Reach) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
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
match &*__nm_s.v {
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
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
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

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d(mut a0: Tstd_Option_7f437f1b) -> Tstd_Map_b2ba5ea5 {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_9ec58984 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>);
let mut t_12: Arc<Vec<Tstd_Tuple2_9ec58984>> = Arc::new(Vec::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut r_16: Tstd_Map_b2ba5ea5 = Tstd_Map_b2ba5ea5::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_16 = k_std_map_empty_9f156b34();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = v_0.f_0.clone();
t_3 = k_std_map_entries_220faf6d(t_2);
t_11 = { (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_9ec58984 { k_strata_kernel_ledger_chain_heads_b1605b4d_l_4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984>) };
t_12 = Arc::new(Vec::<Tstd_Tuple2_9ec58984>::new());
t_13 = 0u64;
t_14 = (t_3.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.ledger_chain.heads");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
{ let __v = (&*(t_11.clone()))(t_3[__nm_ix(t_13)].clone()); __nm_push("strata.kernel.ledger_chain.heads", &mut t_12, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
r_16 = k_std_map_of_entries_301b10ef_u(t_1, t_12);
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ledger_chain_heads_b1605b4d_l_4(mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_9ec58984 {
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstd_Tuple2_0f71ec24 = Tstd_Tuple2_0f71ec24::__nm_zero();
t_5 = a0.f_0.clone();
t_6 = a0.f_1.clone();
t_7 = t_6.f_5.clone();
t_8 = a0.f_1.clone();
t_9 = t_8.f_9.clone();
t_10 = Tstd_Tuple2_0f71ec24 { f_0: t_7, f_1: t_9 };
return Tstd_Tuple2_9ec58984 { f_0: t_5, f_1: t_10 };
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2_u(mut a0: Tstrata_types_LedgerExpiry, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_1: u32 = 0u32;
let mut t_2: i64 = 0i64;
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = ((t_1) as i64);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(t_0, a1, t_2);
}

pub fn k_strata_kernel_ledger_policy_entry_permit_90159879_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<str>, mut a6: Tstrata_types_LedgerEntry) -> u8 {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_3: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u8 = 0u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3.clone())) };
t_1 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), t_0);
t_2 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3)) };
t_3 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a6)) };
x_4 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_2, a4.clone(), a5, t_3);
t_5 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, a4, x_4);
return ((t_1) | (t_5));
}

pub fn k_strata_kernel_ledger_policy_entry_permit_dfd4e427_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerAccount, mut a4: Tstrata_types_LedgerEntry) -> u8 {
let mut t_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_5: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_6: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: u8 = 0u8;
t_0 = a3.f_3.clone();
x_1 = t_0.f_0.clone();
t_2 = a3.f_1.clone();
t_3 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), t_2);
t_4 = a3.f_1.clone();
t_5 = a3.f_2.clone();
t_6 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(a4)) };
x_7 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(t_4, t_5, x_1, t_6);
t_8 = a3.f_2.clone();
t_9 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, t_8, x_7);
return ((t_3) | (t_9));
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3(mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { k_strata_kernel_ledger_rank_order_8a7075c3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_l_0(mut cp_17: Tstrata_types_LedgerOrder, mut a0: Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> {
return { let __c0 = cp_17; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Tstd_Ordering { k_strata_kernel_ledger_rank_order_8a7075c3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_l_1(mut cp_2: Tstrata_types_LedgerOrder, mut cp_4: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> Tstd_Ordering {
let mut t_3: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_5: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_6: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_7: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_13: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_14: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOrder::C0 => {
t_3 = a0.f_4.clone();
t_5 = cp_4.f_4.clone();
r_8 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_3, t_5);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
t_6 = cp_4.f_4.clone();
t_7 = a0.f_4.clone();
r_8 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_6, t_7);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_10 = cp_4.f_1.clone();
t_11 = a0.f_1.clone();
t_12 = k_std_Option_cmp_cacbf1ff_u(t_9, t_10, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_13 = cp_4.f_0.clone();
t_14 = a0.f_0.clone();
r_15 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(t_13, t_14);
}
__nm_Tstd_Ordering::C2 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
__nm_Tstd_Ordering::C2 => {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ledger_rank_row_d99bd86d(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_775b794a {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_2: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_3: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_6: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_6 = Tstd_Option_775b794a { v: Arc::new(__nm_Tstd_Option_775b794a::C0) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_3.clone();
t_3 = a0.f_4.clone();
t_4 = a0.f_5.clone();
t_5 = Tstrata_types_LedgerAccountRank { f_0: v_1, f_1: t_2, f_2: t_3, f_3: t_4 };
r_6 = Tstd_Option_775b794a { v: Arc::new(__nm_Tstd_Option_775b794a::C1(t_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: u8, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_14: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_20: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_21: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_25: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_29: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_30: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_33: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_34: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_35: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_37: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_38: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_39: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a5.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a5.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_1.f_5.clone();
t_7 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_6, a2.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a2);
r_39 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_9)) };
} else {
t_10 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_11 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5, t_10);
t_12 = a5.f_1.clone();
t_13 = a5.f_3.clone();
t_14 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_15 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(v_1.clone(), t_12, t_13, t_14, a2.clone(), a3.clone());
t_16 = ((t_15) ^ (1u8));
t_17 = ((t_11) & (t_16));
if (t_17) != 0 {
t_18 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_38 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_18)) };
} else {
t_19 = v_1.f_0.clone();
x_20 = k_strata_kernel_ledger_account_id_baae09fe_u(t_19, a1, a2.clone(), a3.clone());
t_21 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_20.clone())) };
t_22 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_21);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_ledger_header_1054e0dd_u(v_1, x_20.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (a4) != 0 {
t_25 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
t_26 = __nm_seq(&*(a3.clone()), &*(Arc::<str>::from("")));
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
t_28 = k_strata_kernel_ledger_scope_value_6b18bec3(a3);
r_29 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_28)) };
} else {
r_29 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_30 = Tstrata_types_LedgerBalance { f_0: x_20, f_1: a2, f_2: t_25, f_3: 0u64, f_4: r_29 };
r_32 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_30)) };
} else {
t_31 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_32 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_31)) };
}
r_35 = r_32;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_33 = __f0.clone();
t_34 = k_strata_kernel_ledger_balance_of_39f03729(v_33);
r_35 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_36 = __f0.clone();
r_37 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
r_39 = r_38;
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_42 = __f0.clone();
r_43 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_10: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_13: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_14: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_15: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_16: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>);
let mut t_19: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_21: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_22: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_24: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_LedgerDefinitions = Tstrata_types_LedgerDefinitions::__nm_zero();
let mut v_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_30: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut t_31: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_41: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a1.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = a1.f_1.clone();
t_7 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_1.clone(), t_6, t_7);
if (t_8) != 0 {
t_9 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
t_10 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_11 = __f0.clone();
t_12 = v_1.f_5.clone();
x_13 = k_strata_kernel_ledger_declarations_91c22ab5(t_12);
t_14 = x_13.f_0.clone();
x_15 = k_std_map_keys_6ebba5e6(t_14);
t_16 = x_13.f_1.clone();
x_17 = k_std_map_keys_24c7161e(t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
t_19 = x_13.f_2.clone();
t_20 = v_1.f_9.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_25 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_21 = __f0.clone();
t_22 = v_21.f_2.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_24 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_23 = __f0.clone();
r_24 = v_23;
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
t_26 = k_std_array_concat_006338b0_u(t_19, r_25);
x_27 = k_std_array_sort_3cd471a2_u(t_18, t_26);
t_28 = Tstrata_types_LedgerDefinitions { f_0: x_15, f_1: x_17, f_2: x_27 };
r_30 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C0(t_28)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_29 = __f0.clone();
r_30 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_30;
} else {
t_31 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_32 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_33 = __nm_cat(&*(Arc::<str>::from("a read of the definitions needs ")), &*(t_32));
t_34 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_35 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_36 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_35));
t_37 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_38 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(t_37));
t_39 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_36, t_38);
t_40 = { let mut __t = t_34; let __v = t_39; __nm_push("strata.kernel.ledger.read_definitions", &mut __t, __v); __t };
t_41 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_42 = Tstrata_types_DomainError { f_0: t_31, f_1: t_33, f_2: t_40, f_3: t_41 };
r_43 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(t_42)) };
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd, mut a6: u8, mut a7: Tstrata_types_Context) -> Tstrata_types_Result_306a0492 {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: u32 = 0u32;
let mut t_11: u32 = 0u32;
let mut t_12: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_13: u32 = 0u32;
let mut t_14: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_15: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_16: u32 = 0u32;
let mut t_17: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_18: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_23: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_25: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_26: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_27: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_28: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_29: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_36: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut x_45: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut r_52: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_62: u64 = 0u64;
let mut r_63: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_64: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_65: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_74: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut r_75: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_76: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_77: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut v_82: u64 = 0u64;
let mut r_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: u8 = 0u8;
let mut t_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_87: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut r_88: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_91: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_96: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_97: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_98: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_100: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a7.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a7.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_1.f_5.clone();
t_7 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_6, a2.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a2);
r_96 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_9)) };
} else {
t_10 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_11 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_12 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_10, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_13 = __f0.clone();
t_14 = v_1.f_0.clone();
x_15 = k_strata_kernel_ledger_account_id_baae09fe_u(t_14, a1.clone(), a2.clone(), a3.clone());
x_16 = (v_13).wrapping_add(1u32);
t_17 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_15.clone())) };
t_18 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_ledger_header_1054e0dd_u(v_1.clone(), x_15.clone());
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (a6) != 0 {
t_21 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_22 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_23 = Tstd_Tuple2_12ff1483 { f_0: t_21, f_1: t_22 };
r_25 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_23)) };
} else {
t_24 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_25 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_24)) };
}
r_91 = r_25;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_26 = __f0.clone();
t_27 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_15.clone(), a4.clone(), x_16)) };
t_28 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_27);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_29 = __f0.clone();
t_35 = { let __c0 = a4.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_36 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_1.clone(), x_15);
x_37 = k_std_array_filter_b5f35768_u(t_35, t_36);
t_38 = Big::S(0i64);
t_39 = __nm_bofu((((x_37.len() as u64)) as u128));
t_40 = __nm_bofu(((v_13) as u128));
t_41 = Big::S(1i64);
t_42 = __nm_badd(t_40, t_41);
t_43 = k_std_int_min_dc475d91_u(t_39, t_42);
t_44 = __nm_bofu((((x_37.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_38.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_38.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_45 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_37, ((__nm_btos(t_38)) as u64), ((__nm_btos(t_43)) as u64));
t_46 = __nm_bofu(((v_13) as u128));
t_47 = __nm_bofu((((x_45.len() as u64)) as u128));
t_48 = __nm_blt(t_46, t_47);
if (t_48) != 0 {
t_49 = Big::S(0i64);
t_50 = __nm_bofu(((v_13) as u128));
t_51 = __nm_bofu((((x_45.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_49.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_49.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_52 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_45.clone(), ((__nm_btos(t_49)) as u64), ((__nm_btos(t_50)) as u64));
} else {
r_52 = x_45.clone();
}
x_53 = r_52;
t_54 = __nm_bofu(((v_13) as u128));
t_55 = __nm_bofu((((x_45.len() as u64)) as u128));
t_56 = __nm_blt(t_54, t_55);
if (t_56) != 0 {
t_57 = __nm_bofu(((v_13) as u128));
t_58 = Big::S(-1i64);
t_59 = __nm_badd(t_57, t_58);
t_60 = __nm_bofu((((x_45.len() as u64)) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (__nm_ble(t_60, t_59.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_61 = x_45[__nm_ix(((__nm_btos(t_59)) as u64))].clone();
t_62 = t_61.f_1.clone();
r_63 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_62)) };
} else {
r_63 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
x_64 = r_63;
t_65 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_66 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5.clone(), t_65);
if (t_66) != 0 {
t_74 = { let __c0 = v_1; let __c1 = a7.f_1.clone(); let __c2 = a7.f_3.clone(); let __c3 = a1; let __c4 = a2; let __c5 = a3; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_u_l_67(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
r_75 = k_std_array_filter_b5f35768_u(t_74, x_53);
} else {
r_75 = x_53;
}
x_76 = r_75;
t_77 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_78 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5, t_77);
t_79 = __nm_bofu((((x_76.len() as u64)) as u128));
t_80 = Big::S(0i64);
t_81 = k_std_eq_int_724c01e3_u(t_79, t_80);
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_83 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_82 = __f0.clone();
r_83 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_84 = ((t_81) & (r_83));
t_85 = ((t_78) & (t_84));
if (t_85) != 0 {
t_86 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_88 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_86)) };
} else {
t_87 = Tstd_Tuple2_12ff1483 { f_0: x_76, f_1: x_64 };
r_88 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_87)) };
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_89 = __f0.clone();
r_90 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_89)) };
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
r_93 = r_91;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_92 = __f0.clone();
r_93 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_92)) };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_93;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_94 = __f0.clone();
r_95 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
r_98 = r_96;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_97 = __f0.clone();
r_98 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_99 = __f0.clone();
r_100 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
return r_100;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_l_30(mut cp_31: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut r_34: u8 = 0u8;
{ let __nm_s = cp_31;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_34 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_32 = __f0.clone();
t_33 = a0.f_1.clone();
r_34 = (((v_32) < (t_33)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_l_67(mut cp_68: Tstrata_types_TenantState, mut cp_69: Tstrata_types_Principal, mut cp_70: Tstrata_types_Timestamp, mut cp_71: Tstrata_types_LedgerOwner, mut cp_72: Tstrata_types_LedgerUnit, mut cp_73: Arc<str>, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(cp_68, cp_69, cp_70, cp_71, cp_72, cp_73, a0);
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<str>, mut a3: Tstrata_types_LedgerOrder, mut a4: u32, mut a5: Tstd_Option_e029f5cd, mut a6: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_12: u32 = 0u32;
let mut t_13: u32 = 0u32;
let mut t_14: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_15: u32 = 0u32;
let mut t_16: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_19: u32 = 0u32;
let mut t_20: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_21: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_22: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_32: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_34: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>);
let mut x_35: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut x_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut x_45: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: u32 = 0u32;
let mut r_50: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut x_51: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut x_56: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_59: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
let mut v_64: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_65: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_66: Tstd_Tuple2_7b8fa3eb = Tstd_Tuple2_7b8fa3eb::__nm_zero();
let mut v_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_68: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_69: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_74: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_76: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_77: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_78: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a6.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a6.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_1.f_5.clone();
t_7 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_6, a1.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a1);
r_74 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_9)) };
} else {
t_10 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u(a1.clone(), a2.clone(), a3.clone(), a4, a5.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_2444e8aa::C0(__f0) => {
v_11 = __f0.clone();
t_12 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_13 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_14 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_12, t_13);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_15 = __f0.clone();
t_16 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_17 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5, t_16);
if (t_17) != 0 {
r_69 = k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(a0, v_1, a1, a2, a3, a4, v_15, a6);
} else {
t_18 = k_strata_kernel_ledger_scope_value_6b18bec3(a2.clone());
t_19 = (v_15).wrapping_add(1u32);
t_20 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(a1.clone(), t_18, a3.clone(), a4, t_19)) };
t_21 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_22 = __f0.clone();
t_31 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_ee486932_u_l_23(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_32 = k_strata_kernel_ledger_accounts_of_61d914fc(v_1);
x_33 = k_std_array_filter_aa6cae92_u(t_31, t_32);
t_34 = k_strata_kernel_ledger_rank_order_8a7075c3(a3);
x_35 = k_std_array_sort_9d006eff_u(t_34, x_33);
x_36 = __nm_bofu((((x_35.len() as u64)) as u128));
t_37 = __nm_bofu(((a4) as u128));
x_38 = k_std_int_min_dc475d91_u(t_37, x_36.clone());
t_39 = __nm_bsub(x_36, x_38.clone());
t_40 = __nm_bofu(((v_15) as u128));
t_41 = Big::S(1i64);
t_42 = __nm_badd(t_40, t_41);
t_43 = k_std_int_min_dc475d91_u(t_39, t_42);
t_44 = __nm_bofu((((x_35.len() as u64)) as u128));
if (((__nm_blt(x_38.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), x_38.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), x_38.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_45 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_35, ((__nm_btos(x_38)) as u64), ((__nm_btos(t_43)) as u64));
x_46 = __nm_bofu((((x_45.len() as u64)) as u128));
t_47 = __nm_bofu(((v_15) as u128));
t_48 = __nm_blt(t_47, x_46.clone());
if (t_48) != 0 {
t_49 = (a4).wrapping_add(v_15);
r_50 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_49)) };
} else {
r_50 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}
x_51 = r_50;
t_52 = Big::S(0i64);
t_53 = __nm_bofu(((v_15) as u128));
t_54 = k_std_int_min_dc475d91_u(x_46, t_53);
t_55 = __nm_bofu((((x_45.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_55.clone(), t_52.clone()), t_54.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_56 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_45, ((__nm_btos(t_52)) as u64), ((__nm_btos(t_54)) as u64));
t_57 = Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
t_58 = t_57;
t_60 = 0u64;
t_61 = (x_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.ledger.read_ranked");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = x_56[__nm_ix(t_60)].clone();
t_63 = k_strata_kernel_ledger_rank_row_d99bd86d(t_59);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstd_Option_775b794a::C0 => {
r_65 = t_58;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
v_64 = __f0.clone();
r_65 = { let mut __t = t_58; let __v = v_64; __nm_push("strata.kernel.ledger.read_ranked", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_58 = r_65;
t_60 = (t_60).wrapping_add(1u64);
}
t_66 = Tstd_Tuple2_7b8fa3eb { f_0: t_58, f_1: x_51 };
r_68 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_66)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_67 = __f0.clone();
r_68 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
r_71 = r_69;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_70 = __f0.clone();
r_71 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_2444e8aa::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_75 = __f0.clone();
r_76 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_76;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_77 = __f0.clone();
r_78 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
return r_78;
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u_l_23(mut cp_25: Tstrata_types_LedgerUnit, mut cp_29: Arc<str>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_24: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_30: u8 = 0u8;
t_24 = a0.f_2.clone();
t_26 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_24, cp_25);
t_27 = a0.f_3.clone();
t_28 = t_27.f_0.clone();
t_30 = __nm_seq(&*(t_28), &*(cp_29));
return ((t_26) & (t_30));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: Tstrata_types_LedgerOrder, mut a5: u32, mut a6: u32, mut a7: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_0: u32 = 0u32;
let mut x_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: u64 = 0u64;
let mut x_8: u64 = 0u64;
let mut t_102: Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b> = (Arc::new(|_p0: u64| -> Tstrata_types_Result_d6a6af9b { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>);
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
t_102 = { let __c0 = a0; let __c1 = a2; let __c2 = a3; let __c3 = a4; let __c4 = a1; let __c5 = a7.f_1.clone(); let __c6 = a7.f_3.clone(); let __c7 = x_5; let __c8 = a5; let __c9 = a6; let __c10 = x_1; (Arc::new(move |_a0: u64| -> Tstrata_types_Result_d6a6af9b { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), __c10.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>) };
return (&*(t_102))(x_8);
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_19(mut cp_21: Tstrata_types_LedgerUnit, mut cp_25: Arc<str>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_20: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_26: u8 = 0u8;
t_20 = a0.f_2.clone();
t_22 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_20, cp_21);
t_23 = a0.f_3.clone();
t_24 = t_23.f_0.clone();
t_26 = __nm_seq(&*(t_24), &*(cp_25));
return ((t_22) & (t_26));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_42(mut cp_43: Tstrata_types_TenantState, mut cp_44: Tstrata_types_Principal, mut cp_45: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_46: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_47: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_48: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
t_46 = a0.f_1.clone();
t_47 = a0.f_2.clone();
t_48 = a0.f_3.clone();
t_49 = t_48.f_0.clone();
return k_strata_kernel_ledger_policy_account_perm_667cf088_u(cp_43, cp_44, cp_45, t_46, t_47, t_49);
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_9(mut cp_10: Tstrata_types_State, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<str>, mut cp_14: Tstrata_types_LedgerOrder, mut cp_28: Tstrata_types_TenantState, mut cp_50: Tstrata_types_Principal, mut cp_51: Tstrata_types_Timestamp, mut cp_56: u64, mut cp_59: u32, mut cp_61: u32, mut cp_87: u64, mut a0: u64) -> Tstrata_types_Result_d6a6af9b {
let mut t_13: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_15: u32 = 0u32;
let mut t_16: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_18: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_29: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>);
let mut x_32: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: u64 = 0u64;
let mut x_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut x_41: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut x_53: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut x_55: u64 = 0u64;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_60: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: u32 = 0u32;
let mut r_66: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut x_67: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut x_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut x_76: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
let mut v_84: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_85: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_86: Tstd_Tuple2_7b8fa3eb = Tstd_Tuple2_7b8fa3eb::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_95: u64 = 0u64;
let mut t_96: u8 = 0u8;
let mut r_97: u64 = 0u64;
let mut r_98: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_99: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut slf: Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b> = (Arc::new(|_p0: u64| -> Tstrata_types_Result_d6a6af9b { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>);
slf = { let __c0 = cp_10.clone(); let __c1 = cp_11.clone(); let __c2 = cp_12.clone(); let __c3 = cp_14.clone(); let __c4 = cp_28.clone(); let __c5 = cp_50.clone(); let __c6 = cp_51.clone(); let __c7 = cp_56; let __c8 = cp_59; let __c9 = cp_61; let __c10 = cp_87; (Arc::new(move |_a0: u64| -> Tstrata_types_Result_d6a6af9b { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), __c10.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>) };
t_13 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_12.clone());
t_15 = ((a0) as u32);
t_16 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_11.clone(), t_13, cp_14.clone(), 0u32, t_15)) };
t_17 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_10, t_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_18 = __f0.clone();
t_27 = { let __c0 = cp_11; let __c1 = cp_12; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_19(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_29 = k_strata_kernel_ledger_accounts_of_61d914fc(cp_28.clone());
x_30 = k_std_array_filter_aa6cae92_u(t_27, t_29);
t_31 = k_strata_kernel_ledger_rank_order_8a7075c3(cp_14);
x_32 = k_std_array_sort_9d006eff_u(t_31, x_30);
t_33 = __nm_bofu((((x_32.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_34 = ((__nm_btos(t_33)) as u64);
x_35 = (((t_34) < (a0)) as u8);
t_36 = Big::S(0i64);
t_37 = __nm_bofu((((x_32.len() as u64)) as u128));
t_38 = __nm_bofu(((a0) as u128));
t_39 = k_std_int_min_dc475d91_u(t_37, t_38);
t_40 = __nm_bofu((((x_32.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_36.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_36.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_41 = __nm_arr_slice("strata.kernel.ledger.read_ranked_filtered", x_32, ((__nm_btos(t_36)) as u64), ((__nm_btos(t_39)) as u64));
t_52 = { let __c0 = cp_28; let __c1 = cp_50; let __c2 = cp_51; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_42(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
x_53 = k_std_array_filter_aa6cae92_u(t_52, x_41);
t_54 = __nm_bofu((((x_53.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_54.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_55 = ((__nm_btos(t_54)) as u64);
t_57 = (((x_55) >= (cp_56)) as u8);
t_58 = ((t_57) | (x_35));
if (t_58) != 0 {
t_60 = ((cp_59) as u64);
t_62 = ((cp_61) as u64);
t_63 = (t_60).wrapping_add(t_62);
t_64 = (((x_55) > (t_63)) as u8);
if (t_64) != 0 {
t_65 = (cp_59).wrapping_add(cp_61);
r_66 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_65)) };
} else {
r_66 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}
x_67 = r_66;
t_68 = __nm_bofu(((cp_59) as u128));
t_69 = __nm_bofu((((x_53.len() as u64)) as u128));
x_70 = k_std_int_min_dc475d91_u(t_68, t_69);
t_71 = __nm_bofu((((x_53.len() as u64)) as u128));
t_72 = __nm_bsub(t_71, x_70.clone());
t_73 = __nm_bofu(((cp_61) as u128));
t_74 = k_std_int_min_dc475d91_u(t_72, t_73);
t_75 = __nm_bofu((((x_53.len() as u64)) as u128));
if (((__nm_blt(x_70.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), x_70.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), x_70.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_76 = __nm_arr_slice("strata.kernel.ledger.read_ranked_filtered", x_53, ((__nm_btos(x_70)) as u64), ((__nm_btos(t_74)) as u64));
t_77 = Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
t_78 = t_77;
t_80 = 0u64;
t_81 = (x_76.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.ledger.read_ranked_filtered");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = x_76[__nm_ix(t_80)].clone();
t_83 = k_strata_kernel_ledger_rank_row_d99bd86d(t_79);
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_775b794a::C0 => {
r_85 = t_78;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
v_84 = __f0.clone();
r_85 = { let mut __t = t_78; let __v = v_84; __nm_push("strata.kernel.ledger.read_ranked_filtered", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_78 = r_85;
t_80 = (t_80).wrapping_add(1u64);
}
t_86 = Tstd_Tuple2_7b8fa3eb { f_0: t_78, f_1: x_67 };
r_99 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_86)) };
} else {
t_88 = (((a0) >= (cp_87)) as u8);
if (t_88) != 0 {
t_89 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_90 = __nm_bofu(((cp_87) as u128));
t_91 = __nm_bdec(t_90);
t_92 = __nm_cat(&*(Arc::<str>::from("scan-bound-exceeded: the listing examined ")), &*(t_91));
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" accounts and has not found a page the reader may read")));
t_94 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_89, Arc::<str>::from("ledger:scan-bound-exceeded"), t_93);
r_98 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_94)) };
} else {
x_95 = (a0).wrapping_mul(2u64);
t_96 = (((x_95) < (cp_87)) as u8);
if (t_96) != 0 {
r_97 = x_95;
} else {
r_97 = cp_87;
}
r_98 = (&*(slf))(r_97);
}
r_99 = r_98;
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_100 = __f0.clone();
r_101 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
return r_101;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut x_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_12: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut t_13: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_14: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_15: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut v_19: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_20: i64 = 0i64;
let mut x_21: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_22: u8 = 0u8;
let mut t_23: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_24: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_25: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_26: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_27: i64 = 0i64;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: i64 = 0i64;
let mut t_45: u8 = 0u8;
let mut r_46: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_47: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut r_48: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_53: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_54: u8 = 0u8;
let mut r_55: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut r_56: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut x_59: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_60: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_61: i64 = 0i64;
let mut x_62: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_66: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_67: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_68: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_69: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_70: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_71: u64 = 0u64;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_75: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_76: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_77: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_79: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_80: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_81: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_82: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
x_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a4.clone());
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_5.clone();
t_3 = k_strata_kernel_ledger_pool_declared_83f7135b_u(t_2, a1.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_6 = a1.f_0.clone();
t_7 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger pool ")), &*(t_6));
t_8 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_5, Arc::<str>::from("ledger:unknown-owner"), t_7);
r_80 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_8)) };
} else {
t_9 = v_1.f_5.clone();
t_10 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_9, a1.clone());
t_11 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C0) };
t_12 = Tstd_Tuple3_0c7f3404 { f_0: (0u64 as i64), f_1: t_11, f_2: 0u8 };
t_13 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_12)) };
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_10.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.ledger.read_tree_balance");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_10[__nm_ix(t_16)].clone();
{ let __nm_s = t_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_19 = __f0.clone();
x_20 = v_19.f_0.clone();
x_21 = v_19.f_1.clone();
x_22 = v_19.f_2.clone();
t_23 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(t_15.clone())) };
t_24 = k_strata_kernel_ledger_read_balance_ba483680_u(a0.clone(), t_23, a2.clone(), a3.clone(), 0u8, a4.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_Result_18778fd6::C0(__f0) => {
v_25 = __f0.clone();
t_26 = v_25.f_2.clone();
x_27 = t_26.f_0.clone();
t_28 = __nm_bofs(((x_20) as i128));
t_29 = __nm_bofs(((x_27) as i128));
t_30 = __nm_badd(t_28, t_29);
t_31 = Big::S(-9223372036854775808i64);
t_32 = __nm_blt(t_30, t_31);
t_33 = Big::S(9223372036854775807i64);
t_34 = __nm_bofs(((x_20) as i128));
t_35 = __nm_bofs(((x_27) as i128));
t_36 = __nm_badd(t_34, t_35);
t_37 = __nm_blt(t_33, t_36);
t_38 = ((t_32) | (t_37));
if (t_38) != 0 {
t_39 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_40 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_39, Arc::<str>::from("ledger:invalid-amount"), Arc::<str>::from("the balance of the tree is out of range"));
r_48 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(t_40)) };
} else {
t_41 = __nm_bofs(((x_20) as i128));
t_42 = __nm_bofs(((x_27) as i128));
t_43 = __nm_badd(t_41, t_42);
if (((__nm_blt(t_43.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_43.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_tree_balance", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_44 = ((__nm_btos(t_43)) as i64);
t_45 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_15, a1.clone());
if (t_45) != 0 {
r_46 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C1(v_25)) };
} else {
r_46 = x_21;
}
t_47 = Tstd_Tuple3_0c7f3404 { f_0: t_44, f_1: r_46, f_2: 1u8 };
r_48 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_47)) };
}
r_56 = r_48;
}
__nm_Tstrata_types_Result_18778fd6::C1(__f0) => {
v_49 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_read_tree_balance_5274675e_u_l_50(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_53 = v_49.f_2.clone();
t_54 = k_std_array_any_09d4ded0_u(t_52, t_53);
if (t_54) != 0 {
r_55 = t_14;
} else {
r_55 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(v_49)) };
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_57 = __f0.clone();
r_58 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_14 = r_58;
t_16 = (t_16).wrapping_add(1u64);
}
x_59 = t_14;
{ let __nm_s = x_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_60 = __f0.clone();
x_61 = v_60.f_0.clone();
x_62 = v_60.f_1.clone();
x_63 = v_60.f_2.clone();
t_64 = ((x_63) ^ (1u8));
if (t_64) != 0 {
t_65 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_77 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_65)) };
} else {
t_66 = v_1.f_0.clone();
t_67 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a1)) };
t_68 = k_strata_kernel_ledger_account_id_baae09fe_u(t_66, t_67, a2.clone(), a3.clone());
t_69 = Tstrata_types_LedgerAmount { f_0: x_61 };
{ let __nm_s = x_62;
match &*__nm_s.v {
__nm_Tstd_Option_75a97625::C0 => {
r_71 = 0u64;
}
__nm_Tstd_Option_75a97625::C1(__f0) => {
v_70 = __f0.clone();
r_71 = v_70.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
t_72 = __nm_seq(&*(a3.clone()), &*(Arc::<str>::from("")));
t_73 = ((t_72) ^ (1u8));
if (t_73) != 0 {
t_74 = k_strata_kernel_ledger_scope_value_6b18bec3(a3);
r_75 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_74)) };
} else {
r_75 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_76 = Tstrata_types_LedgerBalance { f_0: t_68, f_1: a2, f_2: t_69, f_3: r_71, f_4: r_75 };
r_77 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_76)) };
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_78 = __f0.clone();
r_79 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_78)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_81 = __f0.clone();
r_82 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
return r_82;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_l_50(mut a0: Tstrata_types_Check) -> u8 {
let mut t_51: Arc<str> = Arc::<str>::from("");
t_51 = a0.f_0.clone();
return __nm_seq(&*(t_51), &*(Arc::<str>::from("ledger:unknown-account")));
}

pub fn k_strata_kernel_ledger_replayed_balance_b0bc4d90(mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Result_937e7a6c {
let mut t_0: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Tstd_Tuple2_7527028a = Tstd_Tuple2_7527028a::__nm_zero();
let mut t_3: Tstd_Tuple2_7527028a = Tstd_Tuple2_7527028a::__nm_zero();
let mut t_4: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut v_9: i64 = 0i64;
let mut t_10: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut x_15: u8 = 0u8;
let mut t_16: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_17: i64 = 0i64;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u64 = 0u64;
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: i64 = 0i64;
let mut r_37: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut r_38: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut v_42: u64 = 0u64;
let mut r_43: Tstd_Tuple2_7527028a = Tstd_Tuple2_7527028a::__nm_zero();
t_0 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C0((0u64 as i64))) };
t_1 = Big::S(0i64);
t_2 = Tstd_Tuple2_7527028a { f_0: t_0, f_1: t_1 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.replayed_balance");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
t_8 = t_3.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_937e7a6c::C0(__f0) => {
v_9 = __f0.clone();
t_10 = t_4.f_1.clone();
t_11 = t_3.f_1.clone();
t_12 = Big::S(1i64);
t_13 = __nm_badd(t_11, t_12);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_14 = ((__nm_btos(t_13)) as u64);
x_15 = (((t_10) == (t_14)) as u8);
t_16 = t_4.f_2.clone();
x_17 = t_16.f_0.clone();
t_18 = __nm_bofs(((v_9) as i128));
t_19 = __nm_bofs(((x_17) as i128));
x_20 = __nm_badd(t_18, t_19);
t_21 = ((x_15) ^ (1u8));
if (t_21) != 0 {
t_22 = t_3.f_1.clone();
t_23 = Big::S(1i64);
t_24 = __nm_badd(t_22, t_23);
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_24.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_25 = ((__nm_btos(t_24)) as u64);
r_38 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C1(t_25)) };
} else {
t_26 = Big::S(9223372036854775807i64);
t_27 = __nm_blt(t_26, x_20.clone());
t_28 = __nm_blit("9223372036854775808");
t_29 = __nm_bneg(t_28);
t_30 = __nm_blt(x_20.clone(), t_29);
t_31 = ((t_27) | (t_30));
if (t_31) != 0 {
t_32 = t_3.f_1.clone();
t_33 = Big::S(1i64);
t_34 = __nm_badd(t_32, t_33);
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_35 = ((__nm_btos(t_34)) as u64);
r_37 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C1(t_35)) };
} else {
if (((__nm_blt(x_20.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_20.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_36 = ((__nm_btos(x_20)) as i64);
r_37 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C0(t_36)) };
}
r_38 = r_37;
}
t_39 = t_3.f_1.clone();
t_40 = Big::S(1i64);
t_41 = __nm_badd(t_39, t_40);
r_43 = Tstd_Tuple2_7527028a { f_0: r_38, f_1: t_41 };
}
__nm_Tstrata_types_Result_937e7a6c::C1(__f0) => {
v_42 = __f0.clone();
r_43 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_43;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3.f_0.clone();
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_11ae3666 {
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
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_17: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_18: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_5 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_4, Arc::<str>::from("tenant:snapshot_matches_context"), Arc::<str>::from("snapshot holds another tenant"));
r_18 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_5)) };
} else {
t_6 = a0.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_7, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_17 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a1.f_0.clone();
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_15 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_14, Arc::<str>::from("tenant:snapshot_matches_context"), Arc::<str>::from("snapshot holds another tenant"));
r_16 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_15)) };
} else {
r_16 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(v_9)) };
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_ledger_tidy_state_f7aadfe2(mut a0: Tstd_Option_7f437f1b) -> Tstd_Option_7f437f1b {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_1: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut r_6: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_7: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_8: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_9: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut v_18: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_22: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_23: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_24: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut r_25: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_25 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_2.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_7 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_bofu((((v_2.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_6 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
} else {
r_6 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(v_2)) };
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = v_0.f_0.clone();
t_10 = k_std_map_size_663f8673(t_9);
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
t_13 = v_0.f_1.clone();
t_14 = k_std_map_size_6aef7dee(t_13);
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = ((t_12) & (t_16));
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_19 = 1u8;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_18 = __f0.clone();
r_19 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_20 = ((t_17) & (r_19));
if (t_20) != 0 {
r_24 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
} else {
t_21 = v_0.f_0.clone();
t_22 = v_0.f_1.clone();
t_23 = Tstrata_types_LedgerState { f_0: t_21, f_1: t_22, f_2: x_8 };
r_24 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(t_23)) };
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>);
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_0, a1);
t_9 = { let __c0 = a0.f_0.clone(); let __c1 = a2; let __c2 = a3; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { k_strata_kernel_ledger_tree_needs_288dc18c_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>) };
t_10 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_11 = 0u64;
t_12 = (t_1.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.ledger.tree_needs");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_1[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.ledger.tree_needs", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_u_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_5: Tstrata_types_LedgerUnit, mut cp_6: Arc<str>, mut a0: Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed {
let mut t_4: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
t_4 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a0)) };
t_7 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_3, t_4, cp_5, cp_6);
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_7)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0, a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a1.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
t_6 = a1.f_1.clone();
t_7 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_1, t_6, t_7);
if (t_8) != 0 {
r_15 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_9 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_10 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_11 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_13 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_14 = Tstrata_types_DomainError { f_0: t_9, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_12, f_3: t_13 };
r_15 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_14)) };
}
r_22 = r_15;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_17 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_18 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_19 = { let mut __t = t_17; let __v = t_18; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_20 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_21 = Tstrata_types_DomainError { f_0: t_16, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_19, f_3: t_20 };
r_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_22;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_23 = __f0.clone();
r_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_25 = __f0.clone();
r_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

pub fn k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_limits_MAX_READ_IDS_77935527(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_object_meta_is_object_meta_e4e3a82f(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_92 = 1u8;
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
r_92 = 1u8;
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

pub fn k_strata_kernel_operations_reads_individua_64ec0137(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> u8 { k_strata_kernel_operations_reads_individua_64ec0137_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>) };
t_3 = a0.f_5.clone();
return k_std_array_any_fb13375b_u(t_2, t_3);
}

pub fn k_strata_kernel_operations_reads_individua_64ec0137_l_0(mut a0: Tstrata_types_TenantOperationCondition) -> u8 {
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_1 = a0.f_1.clone();
return k_strata_kernel_operations_reads_individua_68140283(t_1);
}

pub fn k_strata_kernel_operations_reads_individua_68140283(mut a0: Tstrata_types_Expr) -> u8 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_14: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_27: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_28: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_31: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_37: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_42: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_46: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_50: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_54: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_64: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_68: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_72: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_76: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_82: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_83: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_89: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_90: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_94: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_95: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_100: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_101: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_105: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_110: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_114: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_115: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_3 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_2, t_3);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_8 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_7, t_8);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_14 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_13, t_14);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_15 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_16(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_18 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_17, t_18);
}
__nm_Tstrata_types_Expr::C4 => {
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_19 = __f0.clone();
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_20 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_21(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_23 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_22, t_23);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_24 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_27 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_26, t_27);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_28 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_29(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_31 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_30, t_31);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_35(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_37 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_36, t_37);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_41 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_40(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_42 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_41, t_42);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_43 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_44(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_46 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_45, t_46);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_47 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_48(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_50 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_49, t_50);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_51 = __f0.clone();
t_53 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_52(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_54 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_53, t_54);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_57(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_59 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_58, t_59);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
t_63 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_62(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_64 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_63, t_64);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_65 = __f0.clone();
t_67 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_66(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_68 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_67, t_68);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_69 = __f0.clone();
t_71 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_70(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_72 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_71, t_72);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_73 = __f0.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_74(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_76 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_75, t_76);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
v_80 = __f3.clone();
t_82 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_81(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_83 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_82, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_88 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_87(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_89 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_88, t_89);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
t_94 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_93(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_95 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_94, t_95);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
t_99 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_98(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_100 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_99, t_100);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_103(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_105 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_104, t_105);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_108(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_110 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_109, t_110);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_111 = __f0.clone();
t_113 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_112(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_114 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_113, t_114);
}
_ => {
__nm_trap();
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
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_2: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_3: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0)) };
t_2 = k_std_set_empty_e303dcfe();
t_3 = k_strata_kernel_operations_plan_e45a5da5_u(t_0, t_1, a1, a2, t_2);
return k_std_set_elements_51b64cf8(t_3);
}

pub fn k_strata_kernel_operations_result_of_f030807f_u(mut a0: Tstrata_types_Output, mut a1: Tstrata_types_StateRevision, mut a2: u8) -> Tstd_Option_e1203502 {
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
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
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
let mut t_24: Tstrata_types_TenantOperationResult = Tstrata_types_TenantOperationResult::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_30: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_32: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_33: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_34: u64 = 0u64;
let mut r_35: Tstd_Option_e1203502 = Tstd_Option_e1203502::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Output::C0 => {
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_0 = __f0.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C2 => {
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
v_12 = __f6.clone();
v_13 = __f7.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
t_24 = Tstrata_types_TenantOperationResult { f_0: v_19, f_1: a2, f_2: v_20, f_3: v_21, f_4: v_22, f_5: v_23, f_6: a1 };
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_24)) };
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_25 = __f0.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_kernel_query_plan_INDEX_PAGE_45d84e91(mut a0: u8) -> u32 {
return k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
}

pub fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8(mut a0: Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_query_plan_IndexPair| -> Tstd_Ordering { k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8_l_0(mut cp_1: Tstrata_kernel_query_plan_IndexPair, mut a0: Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering {
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_FieldId_cmp_4d61d8d6_u(t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_std_cmp_str_ffdd67d4_u(t_8, t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
__nm_Tstd_Ordering::C2 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_13;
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

pub fn k_strata_kernel_query_plan_index_pairs_48406927(mut a0: Tstrata_types_TenantSchema) -> Tstd_Set_79a5675e {
let mut t_0: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut x_1: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_2: Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_query_plan_IndexPair| -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut x_10: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_11: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_12: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: u8 = 0u8;
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstrata_kernel_query_plan_IndexPair = Tstrata_kernel_query_plan_IndexPair::__nm_zero();
let mut r_19: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut v_22: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut v_31: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut x_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Big = Big::default();
let mut t_40: u32 = 0u32;
let mut t_41: u8 = 0u8;
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
let mut r_53: u8 = 0u8;
let mut t_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Tstrata_kernel_query_plan_IndexPair = Tstrata_kernel_query_plan_IndexPair::__nm_zero();
let mut r_58: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut r_59: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_kernel_query_plan_IndexPair>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
x_1 = k_std_map_values_2725ca6a(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_query_plan_IndexPair| -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering> { k_strata_kernel_query_plan_IndexPair_cmp_9d7d2bb8(_a0) }) as Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Arc<dyn Fn(Tstrata_kernel_query_plan_IndexPair) -> Tstd_Ordering>>) };
t_3 = Arc::new(Vec::<Tstrata_kernel_query_plan_IndexPair>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (x_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.query_plan.index_pairs");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_1[__nm_ix(t_6)].clone();
t_9 = t_5.f_8.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
x_10 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_5.clone());
{ let __nm_s = x_10;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_21 = t_4;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_2.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
r_19 = t_4;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_13 = __f0.clone();
r_19 = t_4;
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = t_5.f_1.clone();
t_17 = v_11.f_0.clone();
t_18 = Tstrata_kernel_query_plan_IndexPair { f_0: t_16, f_1: t_17, f_2: v_14 };
r_19 = { let mut __t = t_4; let __v = t_18; __nm_push("strata.kernel.query_plan.index_pairs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_20 = __f0.clone();
r_21 = t_4;
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_22 = __f0.clone();
r_23 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_23;
t_6 = (t_6).wrapping_add(1u64);
}
t_24 = Arc::new(Vec::<Tstrata_kernel_query_plan_IndexPair>::new());
t_25 = t_24;
t_27 = 0u64;
t_28 = (x_1.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.query_plan.index_pairs");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = x_1[__nm_ix(t_27)].clone();
t_30 = t_26.f_8.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_59 = t_25;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_0.clone();
x_33 = k_std_str_char_len_96e96389(t_32);
t_34 = Big::S(1i64);
t_35 = __nm_blt(x_33.clone(), t_34);
if (t_35) != 0 {
r_53 = 0u8;
} else {
t_36 = Big::S(64i64);
t_37 = __nm_blt(t_36, x_33);
if (t_37) != 0 {
r_52 = 0u8;
} else {
t_38 = v_31.f_0.clone();
t_39 = Big::S(0i64);
t_40 = k_std_str_char_at_1cb2f1fd_u(t_38, t_39);
t_41 = k_std_char_is_ascii_lower_bf9a6c9e(t_40);
if (t_41) != 0 {
t_42 = v_31.f_0.clone();
t_50 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_query_plan_index_pairs_48406927_l_43(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_51 = k_std_str_all_chars_2cab6ee1_u(t_42, t_50);
} else {
r_51 = 0u8;
}
r_52 = r_51;
}
r_53 = r_52;
}
if (r_53) != 0 {
t_54 = t_26.f_1.clone();
t_55 = v_31.f_0.clone();
t_56 = Tstrata_types_FieldId { f_0: t_55 };
t_57 = Tstrata_kernel_query_plan_IndexPair { f_0: t_54, f_1: t_56, f_2: Arc::<str>::from("$created_at") };
r_58 = { let mut __t = t_25; let __v = t_57; __nm_push("strata.kernel.query_plan.index_pairs", &mut __t, __v); __t };
} else {
r_58 = t_25;
}
r_59 = r_58;
}
_ => {
__nm_trap();
}
}
}
t_25 = r_59;
t_27 = (t_27).wrapping_add(1u64);
}
t_60 = k_std_array_concat_8b327ee1_u(t_4, t_25);
return k_std_set_of_array_b6f5ea9a_u(t_2, t_60);
}

pub fn k_strata_kernel_query_plan_index_pairs_48406927_l_43(mut a0: u32) -> u8 {
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut r_48: u8 = 0u8;
let mut r_49: u8 = 0u8;
t_44 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_44) != 0 {
r_49 = 1u8;
} else {
t_45 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_45) != 0 {
r_48 = 1u8;
} else {
t_46 = k_std_char_code_b1b749bb(a0);
t_47 = Big::S(95i64);
r_48 = __nm_beq(t_46, t_47);
}
r_49 = r_48;
}
return r_49;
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

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_e029f5cd, mut a4: Tstd_Option_05b8896e, mut a5: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_1: u32 = 0u32;
let mut t_2: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_6: u32 = 0u32;
let mut t_7: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_8: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_12: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_13: u32 = 0u32;
let mut t_14: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_15: u32 = 0u32;
let mut v_16: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_17: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_18: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_19: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_20: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_21: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_25: u32 = 0u32;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u32 = 0u32;
let mut t_30: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_31: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_32: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_33: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_34: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_35: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut v_36: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>);
let mut t_46: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut r_50: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_51: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_53: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_54: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_55: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_58: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_59: u32 = 0u32;
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u32 = 0u32;
let mut t_64: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_65: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_66: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_67: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_68: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_69: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut v_70: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>);
let mut t_80: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut r_84: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_85: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_86: u32 = 0u32;
let mut t_87: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_89: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_90: u32 = 0u32;
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u32 = 0u32;
let mut t_95: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_96: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_97: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut t_98: Tstrata_kernel_query_plan_Resolved = Tstrata_kernel_query_plan_Resolved::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_101: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_102: u32 = 0u32;
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: u32 = 0u32;
let mut t_107: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_108: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut r_109: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_110: Arc<Vec<Tstd_Tuple2_eb5678cb>> = Arc::new(Vec::new());
let mut t_111: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_112: Tstd_Option_9f82d4c6 = Tstd_Option_9f82d4c6::__nm_zero();
let mut v_113: Tstrata_kernel_query_plan_Start = Tstrata_kernel_query_plan_Start::__nm_zero();
let mut t_122: Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>);
let mut t_123: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut r_127: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_128: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_129: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_130: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_134: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_135: u32 = 0u32;
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Big = Big::default();
let mut t_139: u32 = 0u32;
let mut t_140: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_141: Tstrata_types_PageCursor = Tstrata_types_PageCursor::__nm_zero();
let mut v_142: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_143: u32 = 0u32;
let mut t_144: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_146: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_147: u32 = 0u32;
let mut t_148: Big = Big::default();
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: u32 = 0u32;
let mut t_152: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_153: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_154: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_155: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_156: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_157: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_158: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_query_plan_page_size_57a74bdd_u(a1.clone(), a3);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(a0, a1.clone(), a5);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_3 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_4 = a1.f_1.clone();
t_5 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_6 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_7 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_4, t_5, t_6)) };
r_18 = { let mut __t = t_3; let __v = t_7; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = v_8;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_9 = __f0.clone();
t_10 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_11 = a1.f_1.clone();
t_12 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_9)) };
t_13 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_14 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_11, t_12, t_13)) };
r_17 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_15 = __f0.clone();
r_17 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_16 = __f0.clone();
r_17 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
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
r_156 = r_18;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_20 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C0) };
t_21 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_19.clone(), a2, t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
r_51 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
r_51 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_22 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_23 = a1.f_1.clone();
t_24 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_25 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_26 = __nm_bofu(((t_25) as u128));
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_26, t_27);
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_28.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_29 = ((__nm_btos(t_28)) as u32);
t_30 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_23, t_24, t_29)) };
r_32 = { let mut __t = t_22; let __v = t_30; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
r_51 = r_32;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_33 = __f0.clone();
t_34 = v_19.f_2.clone();
t_35 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(t_34, a4);
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_9f82d4c6::C0 => {
r_50 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_36 = __f0.clone();
t_45 = { let __c0 = a1; let __c1 = v_19; let __c2 = v_36; (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { k_strata_kernel_query_plan_named_needs_74e94e94_u_l_37(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>) };
t_46 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_47 = 0u64;
t_48 = (v_33.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.query_plan.named_needs");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
{ let __v = (&*(t_45.clone()))(v_33[__nm_ix(t_47)].clone()); __nm_push("strata.kernel.query_plan.named_needs", &mut t_46, __v); }
t_47 = (t_47).wrapping_add(1u64);
}
r_50 = t_46;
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
r_130 = r_51;
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_52 = __f0.clone();
{ let __nm_s = v_52;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_53 = __f0.clone();
t_54 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C0) };
t_55 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_19.clone(), a2, t_54);
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
r_85 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
r_85 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_56 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_57 = a1.f_1.clone();
t_58 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_59 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_60 = __nm_bofu(((t_59) as u128));
t_61 = Big::S(1i64);
t_62 = __nm_badd(t_60, t_61);
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_62.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_63 = ((__nm_btos(t_62)) as u32);
t_64 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_57, t_58, t_63)) };
r_66 = { let mut __t = t_56; let __v = t_64; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_65 = __f0.clone();
r_66 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
r_85 = r_66;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_67 = __f0.clone();
t_68 = v_19.f_2.clone();
t_69 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(t_68, a4);
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_9f82d4c6::C0 => {
r_84 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_70 = __f0.clone();
t_79 = { let __c0 = a1; let __c1 = v_19; let __c2 = v_70; (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { k_strata_kernel_query_plan_named_needs_74e94e94_u_l_71(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>) };
t_80 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_81 = 0u64;
t_82 = (v_67.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.query_plan.named_needs");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
{ let __v = (&*(t_79.clone()))(v_67[__nm_ix(t_81)].clone()); __nm_push("strata.kernel.query_plan.named_needs", &mut t_80, __v); }
t_81 = (t_81).wrapping_add(1u64);
}
r_84 = t_80;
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
r_129 = r_85;
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_86 = __f0.clone();
t_87 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_88 = a1.f_1.clone();
t_89 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_90 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_91 = __nm_bofu(((t_90) as u128));
t_92 = Big::S(1i64);
t_93 = __nm_badd(t_91, t_92);
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_93.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_94 = ((__nm_btos(t_93)) as u32);
t_95 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_88, t_89, t_94)) };
r_129 = { let mut __t = t_87; let __v = t_95; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_96 = __f0.clone();
t_97 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C0) };
t_98 = k_strata_kernel_query_plan_resolve_1acd0202_u(v_19.clone(), a2, t_97);
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Resolved::C0 => {
r_128 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_kernel_query_plan_Resolved::C1 => {
r_128 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_kernel_query_plan_Resolved::C2 => {
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_99 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_100 = a1.f_1.clone();
t_101 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_102 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_103 = __nm_bofu(((t_102) as u128));
t_104 = Big::S(1i64);
t_105 = __nm_badd(t_103, t_104);
if (((__nm_blt(t_105.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_105.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_106 = ((__nm_btos(t_105)) as u32);
t_107 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_100, t_101, t_106)) };
r_109 = { let mut __t = t_99; let __v = t_107; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_108 = __f0.clone();
r_109 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
r_128 = r_109;
}
__nm_Tstrata_kernel_query_plan_Resolved::C3(__f0) => {
v_110 = __f0.clone();
t_111 = v_19.f_2.clone();
t_112 = k_strata_kernel_query_plan_start_of_a78a3ee4_u(t_111, a4);
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_9f82d4c6::C0 => {
r_127 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_9f82d4c6::C1(__f0) => {
v_113 = __f0.clone();
t_122 = { let __c0 = a1; let __c1 = v_19; let __c2 = v_113; (Arc::new(move |_a0: Tstd_Tuple2_eb5678cb| -> Tstrata_types_StateNeed { k_strata_kernel_query_plan_named_needs_74e94e94_u_l_114(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed>) };
t_123 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_124 = 0u64;
t_125 = (v_110.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.named_needs");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
{ let __v = (&*(t_122.clone()))(v_110[__nm_ix(t_124)].clone()); __nm_push("strata.kernel.query_plan.named_needs", &mut t_123, __v); }
t_124 = (t_124).wrapping_add(1u64);
}
r_127 = t_123;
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
r_129 = r_128;
}
_ => {
__nm_trap();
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
r_156 = r_130;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_131 = __f0.clone();
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_05b8896e::C0 => {
t_132 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_133 = a1.f_1.clone();
t_134 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_135 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_136 = __nm_bofu(((t_135) as u128));
t_137 = Big::S(1i64);
t_138 = __nm_badd(t_136, t_137);
if (((__nm_blt(t_138.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_138.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_139 = ((__nm_btos(t_138)) as u32);
t_140 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_133, t_134, t_139)) };
r_155 = { let mut __t = t_132; let __v = t_140; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstd_Option_05b8896e::C1(__f0) => {
v_141 = __f0.clone();
{ let __nm_s = v_141;
match &*__nm_s.v {
__nm_Tstrata_types_PageCursor::C0(__f0) => {
v_142 = __f0.clone();
r_154 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_PageCursor::C1(__f0) => {
v_143 = __f0.clone();
t_144 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_145 = a1.f_1.clone();
t_146 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_147 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_148 = __nm_bofu(((t_147) as u128));
t_149 = Big::S(1i64);
t_150 = __nm_badd(t_148, t_149);
if (((__nm_blt(t_150.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_150.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.named_needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_151 = ((__nm_btos(t_150)) as u32);
t_152 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_145, t_146, t_151)) };
r_154 = { let mut __t = t_144; let __v = t_152; __nm_push("strata.kernel.query_plan.named_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_PageCursor::C2(__f0) => {
v_153 = __f0.clone();
r_154 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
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
r_156 = r_155;
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_157 = __f0.clone();
r_158 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
return r_158;
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_l_114(mut cp_115: Tstrata_types_QueryDef, mut cp_116: Tstrata_kernel_query_plan_IndexPlan, mut cp_119: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed {
let mut t_117: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_118: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_120: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_121: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
t_117 = a0.f_0.clone();
t_118 = a0.f_1.clone();
t_120 = a0.f_0.clone();
t_121 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_119, t_120);
return k_strata_kernel_query_plan_index_need_2cca5f07_u(cp_115, cp_116, t_117, t_118, t_121);
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_l_37(mut cp_38: Tstrata_types_QueryDef, mut cp_39: Tstrata_kernel_query_plan_IndexPlan, mut cp_42: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed {
let mut t_40: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_41: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_43: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_44: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
t_40 = a0.f_0.clone();
t_41 = a0.f_1.clone();
t_43 = a0.f_0.clone();
t_44 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_42, t_43);
return k_strata_kernel_query_plan_index_need_2cca5f07_u(cp_38, cp_39, t_40, t_41, t_44);
}

pub fn k_strata_kernel_query_plan_named_needs_74e94e94_u_l_71(mut cp_72: Tstrata_types_QueryDef, mut cp_73: Tstrata_kernel_query_plan_IndexPlan, mut cp_76: Tstrata_kernel_query_plan_Start, mut a0: Tstd_Tuple2_eb5678cb) -> Tstrata_types_StateNeed {
let mut t_74: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_75: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_77: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_78: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
t_74 = a0.f_0.clone();
t_75 = a0.f_1.clone();
t_77 = a0.f_0.clone();
t_78 = k_strata_kernel_query_plan_stream_start_bd5cca96_u(cp_76, t_77);
return k_strata_kernel_query_plan_index_need_2cca5f07_u(cp_72, cp_73, t_74, t_75, t_78);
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

pub fn k_strata_kernel_query_plan_plan_name_dc20b6cf_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Option_bb81b09c) -> Arc<str> {
let mut t_0: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
t_0 = k_strata_kernel_query_plan_chosen_plan_0dc30bf1_u(a0, a1, a2);
return k_strata_kernel_query_plan_describe_e06a09b4(t_0);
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

pub fn k_strata_kernel_read_audience_needs_3570adbd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_Record) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_9: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_14: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_15: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_21: u8 = 0u8;
let mut t_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
let mut r_73: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_74: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_75: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_76: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_77: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_78: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_79: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_80: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_136: Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>> = (Arc::new(|_p0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>);
let mut r_137: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_138: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_139: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_140: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut t_147: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_150: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_151: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_152: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_153: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_154: u8 = 0u8;
let mut v_155: i64 = 0i64;
let mut v_156: Arc<str> = Arc::<str>::from("");
let mut v_157: i64 = 0i64;
let mut v_158: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_159: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_160: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_161: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_163: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_164: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_165: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_166: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_167: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_168: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_169: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_170: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = a1.f_1.clone();
t_3 = k_std_map_get_72d7be2b_u(t_0, t_1, t_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_170 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_4 = __f0.clone();
t_5 = a0.f_6.clone();
t_6 = k_std_map_values_8f64977d(t_5);
t_7 = k_std_set_empty_f00da84b();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_14 = t_9.f_3.clone();
t_15 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_16 = k_std_set_has_996aac9e_u(t_13, t_14, t_15);
if (t_16) != 0 {
t_17 = t_9.f_2.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_18 = __f0.clone();
t_19 = a1.f_1.clone();
r_21 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_18, t_19);
}
__nm_Tstrata_types_Resource::C1 => {
r_21 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_21 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_21 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_20 = __f0.clone();
r_21 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_21) != 0 {
t_22 = t_9.f_4.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_73 = t_8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_23 = __f0.clone();
t_72 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_u_l_24(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_73 = k_strata_kernel_aggregates_walk_312ba010_u(v_23, t_72, t_8);
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
} else {
r_74 = t_8;
}
r_75 = r_74;
} else {
r_75 = t_8;
}
t_8 = r_75;
t_10 = (t_10).wrapping_add(1u64);
}
x_76 = t_8;
t_77 = a0.f_21.clone();
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_138 = x_76;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_78 = __f0.clone();
t_79 = x_76;
t_81 = 0u64;
t_82 = (v_78.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = v_78[__nm_ix(t_81)].clone();
t_84 = t_80.f_2.clone();
t_85 = a1.f_1.clone();
t_86 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_84, t_85);
if (t_86) != 0 {
t_87 = t_80.f_3.clone();
t_136 = { (Arc::new(move |_a0: Tstd_Set_284063f7| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> { k_strata_kernel_read_audience_needs_3570adbd_u_l_88(_a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>>) };
r_137 = k_strata_kernel_aggregates_walk_312ba010_u(t_87, t_136, t_79);
} else {
r_137 = t_79;
}
t_79 = r_137;
t_81 = (t_81).wrapping_add(1u64);
}
r_138 = t_79;
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = k_std_set_elements_d9bfcab4(x_139);
t_141 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_142 = t_141;
t_144 = 0u64;
t_145 = (t_140.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.read.audience_needs");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = t_140[__nm_ix(t_144)].clone();
t_147 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_143);
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_148 = __f0.clone();
t_149 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_150 = v_4.f_2.clone();
t_151 = k_std_map_get_57f6cd71_u(t_149, t_150, v_148.clone());
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_167 = t_142;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_152 = __f0.clone();
t_153 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), v_148);
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_166 = t_142;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_154 = __f0.clone();
r_166 = t_142;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_155 = __f0.clone();
r_166 = t_142;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_156 = __f0.clone();
r_166 = t_142;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_157 = __f0.clone();
r_166 = t_142;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_158 = __f0.clone();
t_159 = v_152.f_2.clone();
t_160 = k_strata_kernel_types_FieldType_ref_target_01044950(t_159);
{ let __nm_s = t_160;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_164 = t_142;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_161 = __f0.clone();
t_162 = v_161.f_0.clone();
t_163 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_162, v_158)) };
r_164 = { let mut __t = t_142; let __v = t_163; __nm_push("strata.kernel.read.audience_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_166 = r_164;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_165 = __f0.clone();
r_166 = t_142;
}
_ => {
__nm_trap();
}
}
}
r_167 = r_166;
}
_ => {
__nm_trap();
}
}
}
r_169 = r_167;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_168 = __f0.clone();
r_169 = t_142;
}
_ => {
__nm_trap();
}
}
}
t_142 = r_169;
t_144 = (t_144).wrapping_add(1u64);
}
r_170 = t_142;
}
_ => {
__nm_trap();
}
}
}
return r_170;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_24(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_25(mut cp_27: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_26: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_28: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_38: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_71: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_26 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_71 = k_std_set_insert_9d1a40e7_u(t_33, cp_27, v_31);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_34 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C4 => {
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C5 => {
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_35 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_36 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_37 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_38 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_44 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_45 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_46 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_51 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_52 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_53 = __f0.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
v_56 = __f2.clone();
v_57 = __f3.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_71 = cp_27;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_70 = __f0.clone();
r_71 = cp_27;
}
_ => {
__nm_trap();
}
}
}
return r_71;
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_88(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstd_Set_284063f7 { k_strata_kernel_read_audience_needs_3570adbd_u_l_89(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstd_Set_284063f7>) };
}

pub fn k_strata_kernel_read_audience_needs_3570adbd_u_l_89(mut cp_91: Tstd_Set_284063f7, mut a0: Tstrata_types_Expr) -> Tstd_Set_284063f7 {
let mut v_90: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_92: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_102: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_103: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_127: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_135: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_90 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
t_97 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_135 = k_std_set_insert_9d1a40e7_u(t_97, cp_91, v_95);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_98 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C4 => {
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C5 => {
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_99 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_100 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_101 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_102 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_108 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_109 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_110 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_115 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_116 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_117 = __f0.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
v_120 = __f2.clone();
v_121 = __f3.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
v_124 = __f2.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
v_127 = __f2.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
r_135 = cp_91;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_134 = __f0.clone();
r_135 = cp_91;
}
_ => {
__nm_trap();
}
}
}
return r_135;
}

pub fn k_strata_kernel_read_read_needs_155572f4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ReadRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
t_0 = Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
return k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(a0, a1, t_0);
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ReadRequest, mut a2: Tstd_Option_bb81b09c) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_3: Tstd_Option_05b8896e = Tstd_Option_05b8896e::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_6: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_7: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>);
let mut t_17: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut r_21: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_22: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_ReadRequest::C0(__f0, __f1, __f2, __f3) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
v_3 = __f3.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_5 = a0.f_8.clone();
t_6 = k_std_map_get_44a7418e_u(t_4, t_5, v_0);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_7 = __f0.clone();
r_8 = k_strata_kernel_query_plan_named_needs_74e94e94_u(a0, v_7, v_1, v_2, v_3, a2);
}
_ => {
__nm_trap();
}
}
}
r_22 = r_8;
}
__nm_Tstrata_types_ReadRequest::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = __nm_bofu((((v_10.len() as u64)) as u128));
t_12 = k_strata_kernel_limits_MAX_READ_IDS_77935527(0u8);
t_13 = __nm_ble(t_11, t_12);
if (t_13) != 0 {
t_16 = { let __c0 = v_9; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_StateNeed { k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_l_14(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_StateNeed>) };
t_17 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_18 = 0u64;
t_19 = (v_10.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.read.read_needs_with_stats");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
{ let __v = (&*(t_16.clone()))(v_10[__nm_ix(t_18)].clone()); __nm_push("strata.kernel.read.read_needs_with_stats", &mut t_17, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
r_21 = t_17;
} else {
r_21 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
r_22 = r_21;
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_read_read_needs_with_stats_2c4a0045_u_l_14(mut cp_15: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_StateNeed {
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(cp_15, a0)) };
}

pub fn k_strata_kernel_retention_due_need_2ab47f41_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Timestamp, mut a2: Tstd_Option_7793767e) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_1: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_2: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_6: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u32 = 0u32;
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut t_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_12: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u32 = 0u32;
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: i64 = 0i64;
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_22: i64 = 0i64;
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: u32 = 0u32;
let mut r_27: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_28: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_28 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_3 = a0.f_0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_6 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_1.clone();
r_6 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_5)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_7.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_8 = ((__nm_btos(t_7)) as u32);
r_27 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_3, r_6, t_8)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_9 = a0.f_0.clone();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_7793767e::C0 => {
r_12 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_7793767e::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_1.clone();
r_12 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_13 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_14 = ((__nm_btos(t_13)) as u32);
r_27 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(t_9, r_12, t_14)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_15 = __f0.clone();
t_16 = a0.f_0.clone();
t_17 = __nm_blit("9223372036854775808");
t_18 = __nm_bneg(t_17);
if (((__nm_blt(t_18.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_18.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_19 = ((__nm_btos(t_18)) as i64);
t_20 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_19)) };
t_21 = Tstrata_types_IndexBound { f_0: t_20, f_1: 1u8 };
t_22 = k_strata_kernel_retention_cutoff_c18b6553_u(v_1, a1);
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_22)) };
t_24 = Tstrata_types_IndexBound { f_0: t_23, f_1: 1u8 };
t_25 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_25.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_need", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_26 = ((__nm_btos(t_25)) as u32);
r_27 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C6(t_16, v_15, t_21, t_24, 0u8, a2, t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(r_27)) };
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_7793767e) -> Tstrata_types_Result_faa702cf {
let mut x_0: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_3: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut v_4: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_5: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_6: u8 = 0u8;
let mut x_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_10: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_13: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_14: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_25: u32 = 0u32;
let mut t_33: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_34: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_35: Big = Big::default();
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut r_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_43: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_46: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_47: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_48: u8 = 0u8;
let mut v_49: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_50: u32 = 0u32;
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_53: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut v_55: u8 = 0u8;
let mut v_56: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_57: u32 = 0u32;
let mut v_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut x_67: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_68: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_69: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_70: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut v_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_72: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_74: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_75: Tstrata_types_IndexPosition = Tstrata_types_IndexPosition::__nm_zero();
let mut r_76: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut x_77: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut x_82: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_83: Big = Big::default();
let mut x_84: u8 = 0u8;
let mut t_85: Tstrata_kernel_retention_DuePage = Tstrata_kernel_retention_DuePage::__nm_zero();
let mut t_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
let mut r_88: Tstrata_types_Result_faa702cf = Tstrata_types_Result_faa702cf::__nm_zero();
x_0 = k_strata_kernel_retention_due_need_2ab47f41_u(a1.clone(), a2.clone(), a3);
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_1 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_2 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
t_3 = Tstrata_kernel_retention_DuePage { f_0: t_1, f_1: t_2, f_2: 0u8 };
r_88 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_3)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_4 = __f0.clone();
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_5, v_4.clone());
if (t_6) != 0 {
x_7 = a1.f_0.clone();
x_8 = x_7;
x_9 = a0.f_0.clone();
x_10 = a0.f_1.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = x_9.f_7.clone();
t_13 = k_std_map_get_c0f25c9a_u(t_11, t_12, x_8);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_15 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_14 = __f0.clone();
r_15 = k_std_map_values_f3310c06(v_14);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
{ let __nm_s = v_4;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_22 = __f0.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
t_33 = { let __c0 = v_24; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_u_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_34 = k_std_array_filter_7cea53a3_u(t_33, x_16);
x_35 = __nm_bofu(((v_25) as u128));
x_36 = __nm_bofu((((x_34.len() as u64)) as u128));
t_37 = Big::S(0i64);
t_38 = __nm_blt(x_35.clone(), x_36.clone());
if (t_38) != 0 {
r_39 = x_35;
} else {
r_39 = x_36;
}
t_40 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (((__nm_blt(r_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_37.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_37.clone()), r_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_59 = __nm_arr_slice("strata.kernel.retention.due_page", x_34, ((__nm_btos(t_37)) as u64), ((__nm_btos(r_39)) as u64));
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_43 = __f0.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
v_48 = __f4.clone();
v_49 = __f5.clone();
v_50 = __f6.clone();
r_59 = k_strata_kernel_query_plan_index_page_b3ecd293_u(x_16, v_45, v_46, v_47, v_48, v_49, v_50);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
v_53 = __f2.clone();
v_54 = __f3.clone();
v_55 = __f4.clone();
v_56 = __f5.clone();
v_57 = __f6.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_58 = __f0.clone();
r_59 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
x_61 = __nm_bofu((((x_60.len() as u64)) as u128));
t_62 = Big::S(0i64);
t_63 = __nm_blt(t_62, x_61.clone());
if (t_63) != 0 {
t_64 = Big::S(1i64);
t_65 = __nm_bsub(x_61.clone(), t_64);
t_66 = __nm_bofu((((x_60.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.retention.due_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_67 = x_60[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
t_68 = a1.f_4.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_69 = __f0.clone();
t_70 = v_69.f_1.clone();
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_72 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_72 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_71 = __f0.clone();
r_72 = k_strata_kernel_state_Record_get_4ef205d7_u(x_67.clone(), v_71);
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
t_74 = x_67.f_0.clone();
t_75 = Tstrata_types_IndexPosition { f_0: r_73, f_1: t_74 };
r_76 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C1(t_75)) };
} else {
r_76 = Tstd_Option_7793767e { v: Arc::new(__nm_Tstd_Option_7793767e::C0) };
}
x_77 = r_76;
t_81 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_retention_due_page_182e01fb_u_l_78(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
x_82 = k_std_array_filter_7cea53a3_u(t_81, x_60);
t_83 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
x_84 = __nm_ble(t_83, x_61);
t_85 = Tstrata_kernel_retention_DuePage { f_0: x_82, f_1: x_77, f_2: x_84 };
r_87 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C0(t_85)) };
} else {
t_86 = k_strata_kernel_rules_insufficient_f1fa08ec(v_4);
r_87 = Tstrata_types_Result_faa702cf { v: Arc::new(__nm_Tstrata_types_Result_faa702cf::C1(t_86)) };
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
return r_88;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_l_26(mut cp_27: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_31: u64 = 0u64;
let mut r_32: u8 = 0u8;
{ let __nm_s = cp_27;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_32 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_0.clone();
t_30 = a0.f_0.clone();
t_31 = t_30.f_0.clone();
r_32 = (((t_29) < (t_31)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_retention_due_page_182e01fb_u_l_78(mut cp_79: Tstrata_types_ObjectTypeDef, mut cp_80: Tstrata_types_Timestamp, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_kernel_retention_ended_a1e8debd_u(cp_79, a0, cp_80);
}

pub fn k_strata_kernel_rewrite_new_cells_04ff42d5_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8f02d251>> {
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
let mut t_75: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_76: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_81: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_83: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_84: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_85: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_96: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_97: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_98: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_99: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
t_75 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_76 = Tstd_Tuple2_8f02d251 { f_0: v_72, f_1: v_74 };
r_99 = { let mut __t = t_75; let __v = t_76; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
v_80 = __f3.clone();
t_81 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1, v_77, v_79);
{ let __nm_s = t_81;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_85 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_82 = __f0.clone();
t_83 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_84 = Tstd_Tuple2_8f02d251 { f_0: v_82, f_1: v_80 };
r_85 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.rewrite.new_cells", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_85;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
v_90 = __f4.clone();
v_91 = __f5.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_94 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_95 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_96 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_97 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_98 = __f0.clone();
r_99 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
}
_ => {
__nm_trap();
}
}
}
return r_99;
}

pub fn k_strata_kernel_rules_held_capabilities_53793ef5_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_284063f7 {
let mut t_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_1 = k_std_set_elements_7ed4fff1(t_0);
t_2 = k_std_set_empty_f00da84b();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rules.held_capabilities");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = a0.f_5.clone();
t_10 = k_strata_kernel_rules_role_capabilities_72752e36_u(t_9, t_4);
t_3 = k_std_set_union_d531662b_u(t_8, t_3, t_10);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_rules_owners_of_6c59172a(mut a0: Tstrata_types_TenantState) -> Tstd_Set_129b97bf {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut x_3: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_7: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_13: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>);
let mut t_21: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = a0.f_6.clone();
t_2 = k_std_map_keys_3a6562bb(t_1);
x_3 = k_std_set_of_array_c128c3e2_u(t_0, t_2);
t_4 = a0.f_5.clone();
t_5 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(t_4);
t_6 = x_3;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.rules.owners_of");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_12 = t_7.f_2.clone();
t_6 = k_std_set_union_8196d67e_u(t_11, t_6, t_12);
t_8 = (t_8).wrapping_add(1u64);
}
x_13 = t_6;
t_20 = { let __c0 = a0.f_6.clone(); let __c1 = a0.f_5.clone(); (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> u8 { k_strata_kernel_rules_owners_of_6c59172a_l_14(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>) };
t_21 = k_std_set_elements_46e3272e(x_13);
x_22 = k_std_array_filter_6dbe1226_u(t_20, t_21);
t_23 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
return k_std_set_of_array_c128c3e2_u(t_23, x_22);
}

pub fn k_strata_kernel_rules_owners_of_6c59172a_l_14(mut cp_16: Tstd_Map_b4c7e4e8, mut cp_17: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PrincipalId) -> u8 {
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(cp_16, cp_17, a0);
t_19 = k_strata_kernel_types_owner_role_01c29659(0u8);
return k_std_set_has_4580e789_u(t_15, t_18, t_19);
}

pub fn k_strata_kernel_search_MAX_FIELD_TOKENS_de208c29(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_search_MAX_TOKEN_CHARS_e6288f4a(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f(mut a0: Arc<str>) -> Tstd_Option_b2fc6127 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut x_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_23: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u32 = 0u32;
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut x_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_47: Tstrata_kernel_search_SearchCursor = Tstrata_kernel_search_SearchCursor::__nm_zero();
let mut r_48: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
let mut r_49: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
let mut r_50: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
let mut r_51: Tstd_Option_b2fc6127 = Tstd_Option_b2fc6127::__nm_zero();
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("~"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_51 = Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C0) };
} else {
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_6 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_7 = Big::S(1i64);
t_8 = __nm_badd(x_0.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_10 = __nm_bsub(t_9, x_0);
t_11 = Big::S(1i64);
t_12 = __nm_bsub(t_10, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_15 = __nm_sslice(&*(a0), ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
t_16 = __nm_bofu(((__nm_sblen(&*(x_6.clone()))) as u128));
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
t_19 = Big::S(20i64);
t_20 = __nm_bofu(((__nm_sblen(&*(x_6.clone()))) as u128));
t_21 = __nm_blt(t_19, t_20);
t_23 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_search_SearchCursor_decode_2dea1a6f_l_22(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_24 = k_std_str_all_chars_2cab6ee1_u(x_6.clone(), t_23);
t_25 = ((t_24) ^ (1u8));
t_26 = ((t_21) | (t_25));
t_27 = ((t_18) | (t_26));
if (t_27) != 0 {
r_50 = Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C0) };
} else {
t_28 = k_std_str_chars_34ebed42(x_6);
t_29 = Big::S(0i64);
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.search.SearchCursor.decode");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = Big::S(10i64);
t_36 = __nm_bmul(t_30, t_35);
t_37 = k_std_char_code_b1b749bb(t_31);
t_38 = Big::S(48i64);
t_39 = __nm_bsub(t_37, t_38);
t_30 = __nm_badd(t_36, t_39);
t_32 = (t_32).wrapping_add(1u64);
}
x_40 = t_30;
t_41 = __nm_blit("18446744073709551616");
t_42 = __nm_blt(x_40.clone(), t_41);
if (t_42) != 0 {
t_43 = k_strata_kernel_blocks_is_name_8ec86330(x_15.clone());
if (t_43) != 0 {
t_44 = Tstrata_types_ObjectTypeId { f_0: x_15 };
if (((__nm_blt(x_40.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_40.clone())))) != 0 {
__nm_fail("strata.kernel.search.SearchCursor.decode", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_45 = ((__nm_btos(x_40)) as u64);
t_46 = Tstrata_types_RecordId { f_0: t_45 };
t_47 = Tstrata_kernel_search_SearchCursor { f_0: t_44, f_1: t_46 };
r_48 = Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C1(t_47)) };
} else {
r_48 = Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C0) };
}
r_49 = r_48;
} else {
r_49 = Tstd_Option_b2fc6127 { v: Arc::new(__nm_Tstd_Option_b2fc6127::C0) };
}
r_50 = r_49;
}
r_51 = r_50;
}
return r_51;
}

pub fn k_strata_kernel_search_SearchCursor_decode_2dea1a6f_l_22(mut a0: u32) -> u8 {
return k_std_char_is_ascii_digit_17c11b4a(a0);
}

pub fn k_strata_kernel_search_SearchCursor_encode_8657b833(mut a0: Tstrata_kernel_search_SearchCursor) -> Arc<str> {
let mut t_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_1.clone();
t_1 = t_0.f_0.clone();
t_2 = __nm_bofu(((t_1) as u128));
t_3 = __nm_bdec(t_2);
t_4 = a0.f_0.clone();
t_5 = t_4.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("~")), &*(t_5));
return __nm_cat(&*(t_3), &*(t_6));
}

pub fn k_strata_kernel_search_entries_of_821c06e8_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record) -> Arc<Vec<Tstd_Tuple2_98a2d717>> {
let mut t_0: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Tuple2_98a2d717 = Tstd_Tuple2_98a2d717::__nm_zero();
let mut r_14: Arc<Vec<Tstd_Tuple2_98a2d717>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_search_indexed_fields_f99e694d(a0);
t_1 = k_std_set_elements_78e553b6(t_0);
t_2 = Arc::new(Vec::<Tstd_Tuple2_98a2d717>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.search.entries_of");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_4.clone());
x_9 = k_strata_kernel_search_field_tokens_c17dc30e(t_8);
t_10 = Big::S(0i64);
t_11 = __nm_bofu((((x_9.len() as u64)) as u128));
t_12 = __nm_blt(t_10, t_11);
if (t_12) != 0 {
t_13 = Tstd_Tuple2_98a2d717 { f_0: t_4, f_1: x_9 };
r_14 = { let mut __t = t_3; let __v = t_13; __nm_push("strata.kernel.search.entries_of", &mut __t, __v); __t };
} else {
r_14 = t_3;
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_search_field_tokens_c17dc30e(mut a0: Tstrata_types_Value) -> Arc<Vec<Arc<str>>> {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: u8 = 0u8;
let mut v_13: i64 = 0i64;
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_19: i64 = 0i64;
let mut v_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_25 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_25 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_25 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_25 = k_strata_kernel_search_tokens_of_dd27961b(v_2);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_25 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_25 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
t_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_7 = t_6;
t_9 = 0u64;
t_10 = (v_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.search.field_tokens");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = v_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_22 = t_7;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_12 = __f0.clone();
r_22 = t_7;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_13 = __f0.clone();
r_22 = t_7;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_14 = __f0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_14)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("\u{a}")), &*(v_14));
t_17 = __nm_cat(&*(v_15), &*(t_16));
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_17)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_18;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_19 = __f0.clone();
r_22 = t_7;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_20 = __f0.clone();
r_22 = t_7;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_21 = __f0.clone();
r_22 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_22;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_24 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_23 = __f0.clone();
r_24 = v_23;
}
_ => {
__nm_trap();
}
}
}
r_25 = k_strata_kernel_search_tokens_of_dd27961b(r_24);
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_search_indexed_fields_f99e694d(mut a0: Tstrata_types_ObjectTypeDef) -> Tstd_Set_9f8c6afd {
let mut t_0: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_3: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_18: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = { let __c0 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_search_indexed_fields_f99e694d_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_18 = k_std_array_filter_39d6e810_u(t_17, x_3);
return k_std_set_of_array_9490bc44_u(t_4, t_18);
}

pub fn k_strata_kernel_search_indexed_fields_f99e694d_l_5(mut cp_7: Tstd_Map_32c06dab, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_8: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_13: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_8 = k_std_map_get_57f6cd71_u(t_6, cp_7, a0);
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_16 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_2.clone();
t_11 = k_strata_kernel_search_text_like_31815e69(t_10);
if (t_11) != 0 {
t_12 = v_9.f_7.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_13 = __f0.clone();
r_14 = v_13.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
} else {
r_15 = 0u8;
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

pub fn k_strata_kernel_search_is_search_40ee9cb6(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_92 = 1u8;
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

pub fn k_strata_kernel_search_tokens_of_dd27961b(mut a0: Arc<str>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut t_4: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut t_5: u32 = 0u32;
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_24: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut x_25: Tstd_Tuple2_26f6df2e = Tstd_Tuple2_26f6df2e::__nm_zero();
let mut x_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_30: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Big = Big::default();
let mut x_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_39: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_43: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_46: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut x_47: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_48: Big = Big::default();
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Big = Big::default();
let mut t_51: u8 = 0u8;
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut r_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = __nm_cat(&*(a0), &*(Arc::<str>::from(" ")));
x_1 = k_std_str_chars_34ebed42(t_0);
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = Tstd_Tuple2_26f6df2e { f_0: Arc::<str>::from(""), f_1: t_2 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (x_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.search.tokens_of");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_1[__nm_ix(t_6)].clone();
t_9 = k_std_char_is_alphanumeric_87bc086a(t_5);
if (t_9) != 0 {
t_10 = t_4.f_0.clone();
t_11 = Arc::new(Vec::<Big>::new());
t_12 = k_std_char_code_b1b749bb(t_5);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.search.tokens_of", &mut __t, __v); __t };
t_14 = k_std_unicode_encode_7dd1ca56(t_13);
t_15 = __nm_cat(&*(t_10), &*(t_14));
t_16 = t_4.f_1.clone();
r_24 = Tstd_Tuple2_26f6df2e { f_0: t_15, f_1: t_16 };
} else {
t_17 = t_4.f_0.clone();
t_18 = __nm_bofu(((__nm_sblen(&*(t_17))) as u128));
t_19 = Big::S(0i64);
t_20 = __nm_beq(t_18, t_19);
if (t_20) != 0 {
r_23 = t_4.f_1.clone();
} else {
t_21 = t_4.f_1.clone();
t_22 = t_4.f_0.clone();
r_23 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.kernel.search.tokens_of", &mut __t, __v); __t };
}
r_24 = Tstd_Tuple2_26f6df2e { f_0: Arc::<str>::from(""), f_1: r_23 };
}
t_4 = r_24;
t_6 = (t_6).wrapping_add(1u64);
}
x_25 = t_4;
x_26 = x_25.f_1.clone();
t_27 = k_std_set_empty_f00da84b();
t_28 = Arc::new(Vec::<Arc<str>>::new());
t_29 = Tstd_Tuple2_40db81b6 { f_0: t_27, f_1: t_28 };
t_30 = t_29;
t_32 = 0u64;
t_33 = (x_26.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.search.tokens_of");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = x_26[__nm_ix(t_32)].clone();
t_35 = k_std_str_to_lowercase_dad1948f(t_31);
t_36 = k_strata_kernel_search_MAX_TOKEN_CHARS_e6288f4a(0u8);
x_37 = k_std_str_prefix_chars_8554a0ae_u(t_35, t_36);
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_39 = t_30.f_0.clone();
t_40 = k_std_set_has_d3ea80de_u(t_38, t_39, x_37.clone());
if (t_40) != 0 {
r_46 = t_30;
} else {
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = t_30.f_0.clone();
t_43 = k_std_set_insert_9d1a40e7_u(t_41, t_42, x_37.clone());
t_44 = t_30.f_1.clone();
t_45 = { let mut __t = t_44; let __v = x_37; __nm_push("strata.kernel.search.tokens_of", &mut __t, __v); __t };
r_46 = Tstd_Tuple2_40db81b6 { f_0: t_43, f_1: t_45 };
}
t_30 = r_46;
t_32 = (t_32).wrapping_add(1u64);
}
x_47 = t_30;
t_48 = k_strata_kernel_search_MAX_FIELD_TOKENS_de208c29(0u8);
t_49 = x_47.f_1.clone();
t_50 = __nm_bofu((((t_49.len() as u64)) as u128));
t_51 = __nm_blt(t_48, t_50);
if (t_51) != 0 {
t_52 = x_47.f_1.clone();
t_53 = Big::S(0i64);
t_54 = k_strata_kernel_search_MAX_FIELD_TOKENS_de208c29(0u8);
t_55 = __nm_bofu((((t_52.len() as u64)) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), t_53.clone())) | (__nm_blt(__nm_bsub(t_55.clone(), t_53.clone()), t_54.clone())))))))) != 0 {
__nm_fail("strata.kernel.search.tokens_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_56 = __nm_arr_slice("strata.kernel.search.tokens_of", t_52, ((__nm_btos(t_53)) as u64), ((__nm_btos(t_54)) as u64));
} else {
r_56 = x_47.f_1.clone();
}
return r_56;
}

pub fn k_strata_kernel_segments_BATCH_6cf76940(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(mut a0: Tstrata_kernel_segments_BatchScope, mut a1: Tstrata_kernel_segments_BatchScope) -> u8 {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut v_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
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
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
r_6 = Big::S(0i64);
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_6 = Big::S(1i64);
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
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
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
r_16 = 1u8;
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
r_15 = 0u8;
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
t_13 = k_strata_types_FieldId_eq_929a38f5_u(v_9, v_11);
if (t_13) != 0 {
r_14 = k_strata_types_RecordId_eq_5262f089_u(v_10, v_12);
} else {
r_14 = 0u8;
}
r_15 = r_14;
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
r_16 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
} else {
r_17 = 0u8;
}
return r_17;
}

pub fn k_strata_kernel_segments_BatchScope_key_9f4db964(mut a0: Tstrata_kernel_segments_BatchScope) -> Arc<str> {
let mut v_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
r_8 = Arc::<str>::from("all");
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = v_0.f_0.clone();
t_3 = __nm_cat(&*(Arc::<str>::from("ref:")), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(":")));
t_5 = v_1.f_0.clone();
t_6 = __nm_bofu(((t_5) as u128));
t_7 = __nm_bdec(t_6);
r_8 = __nm_cat(&*(t_4), &*(t_7));
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
r_8 = Arc::<str>::from("due");
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_segments_Locate_cmp_9b66a71e_u(mut a0: Tstrata_kernel_segments_Locate, mut a1: Tstrata_kernel_segments_Locate) -> Tstd_Ordering {
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut v_3: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_9: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_0 = __f0.clone();
r_1 = Big::S(0i64);
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
r_1 = Big::S(1i64);
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_1 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_3 = __f0.clone();
r_4 = Big::S(0i64);
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
r_4 = Big::S(1i64);
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_4 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = __nm_blt(x_2.clone(), x_5.clone());
if (t_6) != 0 {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_7 = __nm_blt(x_5, x_2);
if (t_7) != 0 {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_types_RecordId_cmp_56318dd7_u(v_8, v_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(mut a0: u8) -> Big {
return Big::S(5i64);
}

pub fn k_strata_kernel_segments_MAX_HOPS_e209aa89(mut a0: u8) -> Big {
return Big::S(2i64);
}

pub fn k_strata_kernel_segments_MAX_NAME_CHARS_5514e03b(mut a0: u8) -> Big {
return Big::S(120i64);
}

pub fn k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(mut a0: u8) -> u32 {
return 86400u32;
}

pub fn k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(mut a0: u8) -> Big {
return Big::S(25i64);
}

pub fn k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_segments_MIN_FULL_REFRESH__a43febeb(mut a0: u8) -> u32 {
return 900u32;
}

pub fn k_strata_kernel_segments_MIN_REFRESH_SECON_3af568fc(mut a0: u8) -> u32 {
return 60u32;
}

pub fn k_strata_kernel_segments_Membership_eq_5c9d9b75(mut a0: Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_Membership_eq_5c9d9b75_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
}

pub fn k_strata_kernel_segments_Membership_eq_5c9d9b75_l_0(mut cp_1: Tstrata_kernel_segments_Membership, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_12: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_SegmentId_eq_70eafeff_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_PrincipalId_eq_f32e258b_u(t_5, t_6);
if (t_7) != 0 {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_std_eq_u64_3c6fe15f_u(t_8, t_9);
if (t_10) != 0 {
t_11 = cp_1.f_3.clone();
t_12 = a0.f_3.clone();
r_13 = k_strata_types_Timestamp_eq_9e38908b_u(t_11, t_12);
} else {
r_13 = 0u8;
}
r_14 = r_13;
} else {
r_14 = 0u8;
}
r_15 = r_14;
} else {
r_15 = 0u8;
}
return r_15;
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(mut a0: Tstrata_kernel_segments_Reads, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_20: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut t_43: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = a0.f_2.clone();
t_2 = k_std_map_entries_72674ccf(t_1);
t_3 = a0.f_0.clone();
t_4 = k_std_set_elements_78e553b6(t_3);
t_9 = { let __c0 = a1.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_u_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_10 = Arc::new(Vec::<Arc<str>>::new());
t_11 = 0u64;
t_12 = (t_4.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_4[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.segments.Reads.field_names", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
t_14 = t_10;
t_16 = 0u64;
t_17 = (t_2.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_2[__nm_ix(t_16)].clone();
t_19 = t_15.f_0.clone();
t_20 = t_15.f_1.clone();
t_21 = t_20.f_0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = a0.f_0.clone();
t_24 = t_15.f_0.clone();
t_25 = k_std_set_has_f402d93c_u(t_22, t_23, t_24);
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
t_27 = a1.f_0.clone();
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(".")));
t_29 = t_19.f_0.clone();
t_30 = __nm_cat(&*(t_28), &*(t_29));
r_31 = { let mut __t = t_14; let __v = t_30; __nm_push("strata.kernel.segments.Reads.field_names", &mut __t, __v); __t };
} else {
r_31 = t_14;
}
t_32 = t_20.f_1.clone();
t_33 = k_std_set_elements_78e553b6(t_32);
t_38 = { let __c0 = t_21.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_segments_Reads_field_names_aed2ab3f_u_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_39 = Arc::new(Vec::<Arc<str>>::new());
t_40 = 0u64;
t_41 = (t_33.len() as u64);
'l_L_42: loop {
__nm_tick("strata.kernel.segments.Reads.field_names");
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
{ let __v = (&*(t_38.clone()))(t_33[__nm_ix(t_40)].clone()); __nm_push("strata.kernel.segments.Reads.field_names", &mut t_39, __v); }
t_40 = (t_40).wrapping_add(1u64);
}
t_14 = k_std_array_concat_2da9cacc_u(r_31, t_39);
t_16 = (t_16).wrapping_add(1u64);
}
t_43 = k_std_set_of_array_7ceb5b19_u(t_0, t_14);
return k_std_set_elements_d9bfcab4(t_43);
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_u_l_34(mut cp_35: Arc<str>, mut a0: Tstrata_types_FieldId) -> Arc<str> {
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
t_36 = __nm_cat(&*(cp_35), &*(Arc::<str>::from(".")));
t_37 = a0.f_0.clone();
return __nm_cat(&*(t_36), &*(t_37));
}

pub fn k_strata_kernel_segments_Reads_field_names_aed2ab3f_u_l_5(mut cp_6: Arc<str>, mut a0: Tstrata_types_FieldId) -> Arc<str> {
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
t_7 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(".")));
t_8 = a0.f_0.clone();
return __nm_cat(&*(t_7), &*(t_8));
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(mut a0: Tstrata_kernel_segments_Reads, mut a1: Tstrata_types_ObjectTypeId) -> Tstd_Set_ea0251ef {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId> = (Arc::new(|_p0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>);
let mut t_7: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_2 = { let mut __t = t_1; let __v = a1; __nm_push("strata.kernel.segments.Reads.objects", &mut __t, __v); __t };
t_3 = a0.f_2.clone();
t_4 = k_std_map_values_3b09f76e(t_3);
t_6 = { (Arc::new(move |_a0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_l_5(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>) };
t_7 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.segments.Reads.objects");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_4[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.segments.Reads.objects", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
t_11 = k_std_array_concat_a4672ecc_u(t_2, t_7);
return k_std_set_of_array_d9fc5f50_u(t_0, t_11);
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_l_5(mut a0: Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("segments-read");
}

pub fn k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("segments-read-own");
}

pub fn k_strata_kernel_segments_Target_cmp_0be6f87e(mut a0: Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstd_Ordering { k_strata_kernel_segments_Target_cmp_0be6f87e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_segments_Target_cmp_0be6f87e_l_0(mut cp_1: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Target) -> Tstd_Ordering {
let mut t_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_7: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_SegmentId_cmp_c8179957_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_PrincipalId_cmp_9022100c_u(t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_strata_kernel_segments_Locate_cmp_9b66a71e_u(t_8, t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
__nm_Tstd_Ordering::C2 => {
r_13 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_segments_affine_73531a67(mut a0: Tstrata_types_Expr) -> u8 {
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
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut r_47: u8 = 0u8;
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_55: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_55 = 1u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_16 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_17 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_18 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_23 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_24 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_25 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
{ let __nm_s = v_33;
match &*__nm_s.v {
__nm_Tstrata_types_ArithOp::C0 => {
t_36 = k_strata_kernel_segments_affine_73531a67(v_34.clone());
t_37 = k_strata_kernel_segments_reads_now_fa44504a(v_35.clone());
t_38 = ((t_37) ^ (1u8));
t_39 = ((t_36) & (t_38));
t_40 = k_strata_kernel_segments_affine_73531a67(v_35);
t_41 = k_strata_kernel_segments_reads_now_fa44504a(v_34);
t_42 = ((t_41) ^ (1u8));
t_43 = ((t_40) & (t_42));
r_47 = ((t_39) | (t_43));
}
__nm_Tstrata_types_ArithOp::C1 => {
t_44 = k_strata_kernel_segments_affine_73531a67(v_34);
t_45 = k_strata_kernel_segments_reads_now_fa44504a(v_35);
t_46 = ((t_45) ^ (1u8));
r_47 = ((t_44) & (t_46));
}
__nm_Tstrata_types_ArithOp::C2 => {
r_47 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_47;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_54 = __f0.clone();
r_55 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_55;
}

pub fn k_strata_kernel_segments_after_map_dbfdb546(mut a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstd_Map_3aa39e81 {
let mut t_0: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_1: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
let mut t_2: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_9: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_10: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_13: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_16: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_17: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_19: Tstd_Map_3aa39e81 = Tstd_Map_3aa39e81::__nm_zero();
t_0 = k_std_map_empty_8dff5603();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segments.after_map");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = t_2.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_8 = t_2.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_7 = __f0.clone();
r_8 = t_2.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
{ let __nm_s = x_9;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_19 = t_1;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_Tuple2_cmp_5f72b2af(t_11);
t_13 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_14 = (&*(t_12))(t_13);
t_15 = v_10.f_1.clone();
t_16 = v_10.f_0.clone();
t_17 = Tstd_Tuple2_da862ef4 { f_0: t_15, f_1: t_16 };
t_18 = t_2.f_1.clone();
r_19 = k_std_map_insert_29d0893e_u(t_14, t_1, t_17, t_18);
}
_ => {
__nm_trap();
}
}
}
t_1 = r_19;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_971ee488 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_7: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_8: Big = Big::default();
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Big = Big::default();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_24: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_25: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_26: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_27: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_28: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_29: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_30: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_31: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_53: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut x_54: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut x_55: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_56: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_57: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_62: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_70: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_73: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_74: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_75: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_76: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_83: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut v_84: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_85: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_92: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut x_93: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut x_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_95: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_96: Arc<Vec<Tstd_Tuple2_d023be05>> = Arc::new(Vec::new());
let mut t_97: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_98: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut t_99: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut t_100: Tstd_Tuple2_d023be05 = Tstd_Tuple2_d023be05::__nm_zero();
let mut t_101: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_108: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_109: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_110: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_111: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_113: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_114: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_116: u64 = 0u64;
let mut v_117: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_118: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_119: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_120: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_121: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_130: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_131: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_132: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_133: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_138: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_139: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_140: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_141: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_143: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_144: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: u64 = 0u64;
let mut t_147: u64 = 0u64;
let mut t_149: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_152: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_153: u8 = 0u8;
let mut t_154: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_155: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_156: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_158: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_159: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_165: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut v_166: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_167: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_168: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_174: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut x_175: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_176: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_177: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_178: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_179: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_180: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_181: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_182: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut r_183: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut v_184: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_185: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_187: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut x_188: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut t_189: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_190: Big = Big::default();
let mut t_191: Big = Big::default();
let mut t_192: u8 = 0u8;
let mut r_193: Big = Big::default();
let mut x_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: u8 = 0u8;
let mut t_197: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Big = Big::default();
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut r_205: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_206: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_207: Big = Big::default();
let mut t_208: Big = Big::default();
let mut t_209: u8 = 0u8;
let mut t_210: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_211: u8 = 0u8;
let mut t_212: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_213: u8 = 0u8;
let mut t_214: u8 = 0u8;
let mut t_215: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: u8 = 0u8;
let mut t_219: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut r_220: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut r_221: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
x_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1.clone());
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = a1.f_0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("unknown subject object type ")), &*(t_4));
t_6 = { let mut __t = t_3; let __v = t_5; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_221 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C1(t_6)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_7 = __f0.clone();
x_8 = k_strata_kernel_definitions_expr_nodes_9ca76adc(a2.clone());
x_9 = Arc::new(Vec::<Arc<str>>::new());
t_10 = k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(0u8);
t_11 = __nm_blt(t_10, x_8.clone());
if (t_11) != 0 {
t_12 = __nm_bdec(x_8.clone());
t_13 = __nm_cat(&*(Arc::<str>::from("the predicate has ")), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" nodes, more than the maximum of ")));
t_15 = k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(0u8);
t_16 = __nm_bdec(t_15);
t_17 = __nm_cat(&*(t_14), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" (SEG-004)")));
r_19 = { let mut __t = x_9; let __v = t_18; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
} else {
r_19 = x_9;
}
x_20 = r_19;
t_21 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_22 = a0.f_2.clone();
t_23 = k_std_map_keys_ba6a3fde(t_22);
x_24 = k_std_set_of_array_d69bd383_u(t_21, t_23);
t_25 = v_7.f_2.clone();
t_26 = k_std_set_empty_f00da84b();
t_27 = a0.f_1.clone();
x_28 = Tstrata_kernel_expr_TypeEnv { f_0: t_25, f_1: t_26, f_2: x_24, f_3: t_27 };
t_29 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_28);
t_30 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a2.clone(), t_29);
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_31 = __f0.clone();
{ let __nm_s = v_31.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_47 = x_20;
}
__nm_Tstrata_types_Shape::C1 => {
t_32 = k_strata_kernel_debug_types_Shape_d236c0b5(v_31);
t_33 = __nm_cat(&*(Arc::<str>::from("the predicate is ")), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(", not a truth value")));
r_47 = { let mut __t = x_20; let __v = t_34; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C2 => {
t_35 = k_strata_kernel_debug_types_Shape_d236c0b5(v_31);
t_36 = __nm_cat(&*(Arc::<str>::from("the predicate is ")), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(", not a truth value")));
r_47 = { let mut __t = x_20; let __v = t_37; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C3 => {
t_38 = k_strata_kernel_debug_types_Shape_d236c0b5(v_31);
t_39 = __nm_cat(&*(Arc::<str>::from("the predicate is ")), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(", not a truth value")));
r_47 = { let mut __t = x_20; let __v = t_40; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C4 => {
t_41 = k_strata_kernel_debug_types_Shape_d236c0b5(v_31);
t_42 = __nm_cat(&*(Arc::<str>::from("the predicate is ")), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(", not a truth value")));
r_47 = { let mut __t = x_20; let __v = t_43; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C5 => {
t_44 = k_strata_kernel_debug_types_Shape_d236c0b5(v_31);
t_45 = __nm_cat(&*(Arc::<str>::from("the predicate is ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(", not a truth value")));
r_47 = { let mut __t = x_20; let __v = t_46; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C6 => {
r_47 = x_20;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_47;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_48 = __f0.clone();
t_49 = __nm_cat(&*(Arc::<str>::from("the predicate: ")), &*(v_48));
r_50 = { let mut __t = x_20; let __v = t_49; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
t_52 = k_std_set_empty_f00da84b();
t_53 = k_std_map_empty_a0bc9526();
x_54 = Tstrata_kernel_segments_Raw { f_0: t_52, f_1: 0u8, f_2: t_53, f_3: 0u8, f_4: 0u8 };
x_55 = k_strata_kernel_segments_walk_10df1aa9_u(a2.clone(), x_54, x_51);
t_56 = x_55.f_0.clone();
t_57 = t_56.f_0.clone();
t_58 = k_std_set_elements_d9bfcab4(t_57);
t_59 = k_std_set_empty_2e508217();
t_60 = x_55.f_1.clone();
t_61 = Tstd_Tuple2_bf336508 { f_0: t_59, f_1: t_60 };
t_62 = t_61;
t_64 = 0u64;
t_65 = (t_58.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.segments.analyze");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = t_58[__nm_ix(t_64)].clone();
t_67 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_63.clone());
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_68 = __f0.clone();
t_69 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_70 = v_7.f_2.clone();
t_71 = k_std_map_has_e02d1ba1_u(t_69, t_70, v_68.clone());
if (t_71) != 0 {
t_72 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_73 = t_62.f_0.clone();
t_74 = k_std_set_insert_7629e770_u(t_72, t_73, v_68);
t_75 = t_62.f_1.clone();
r_83 = Tstd_Tuple2_bf336508 { f_0: t_74, f_1: t_75 };
} else {
t_76 = t_62.f_0.clone();
t_77 = t_62.f_1.clone();
t_78 = a1.f_0.clone();
t_79 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(t_78));
t_80 = __nm_cat(&*(t_79), &*(Arc::<str>::from(".")));
t_81 = __nm_cat(&*(t_80), &*(t_63));
t_82 = { let mut __t = t_77; let __v = t_81; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_83 = Tstd_Tuple2_bf336508 { f_0: t_76, f_1: t_82 };
}
r_92 = r_83;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_84 = __f0.clone();
t_85 = t_62.f_0.clone();
t_86 = t_62.f_1.clone();
t_87 = a1.f_0.clone();
t_88 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(t_87));
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(".")));
t_90 = __nm_cat(&*(t_89), &*(t_63));
t_91 = { let mut __t = t_86; let __v = t_90; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_92 = Tstd_Tuple2_bf336508 { f_0: t_85, f_1: t_91 };
}
_ => {
__nm_trap();
}
}
}
t_62 = r_92;
t_64 = (t_64).wrapping_add(1u64);
}
x_93 = t_62;
x_94 = x_93.f_1.clone();
t_95 = t_56.f_2.clone();
t_96 = k_std_map_entries_ba35008f(t_95);
t_97 = k_std_map_empty_c321d8e6();
t_98 = Tstd_Tuple2_7237f1b6 { f_0: t_97, f_1: x_94 };
t_99 = t_98;
t_101 = 0u64;
t_102 = (t_96.len() as u64);
'l_L_103: loop {
__nm_tick("strata.kernel.segments.analyze");
if ((((t_101) >= (t_102)) as u8)) != 0 {
break 'l_L_103;
} else {
}
t_100 = t_96[__nm_ix(t_101)].clone();
t_104 = t_100.f_0.clone();
t_105 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_104);
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_106 = __f0.clone();
t_107 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_108 = v_7.f_2.clone();
t_109 = k_std_map_get_57f6cd71_u(t_107, t_108, v_106.clone());
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_119 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_110 = __f0.clone();
t_111 = v_110.f_2.clone();
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_FieldType::C1 => {
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_FieldType::C2 => {
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_FieldType::C3 => {
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_112)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_114 = __f0.clone();
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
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
x_120 = r_119;
{ let __nm_s = x_120;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_121 = t_99.f_0.clone();
t_122 = t_99.f_1.clone();
t_123 = a1.f_0.clone();
t_124 = __nm_cat(&*(t_123), &*(Arc::<str>::from(".")));
t_125 = t_100.f_0.clone();
t_126 = __nm_cat(&*(t_124), &*(t_125));
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" is not a reference to one record (SEG-002)")));
t_128 = { let mut __t = t_122; let __v = t_127; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_183 = Tstd_Tuple2_7237f1b6 { f_0: t_121, f_1: t_128 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_129 = __f0.clone();
t_130 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_131 = a0.f_1.clone();
x_132 = k_std_map_get_72d7be2b_u(t_130, t_131, v_129.clone());
{ let __nm_s = x_132;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_133 = t_99.f_0.clone();
t_134 = t_99.f_1.clone();
t_135 = v_129.f_0.clone();
t_136 = __nm_cat(&*(Arc::<str>::from("unknown object type ")), &*(t_135));
t_137 = { let mut __t = t_134; let __v = t_136; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_182 = Tstd_Tuple2_7237f1b6 { f_0: t_133, f_1: t_137 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_138 = __f0.clone();
t_139 = t_100.f_1.clone();
t_140 = k_std_set_elements_d9bfcab4(t_139);
t_141 = k_std_set_empty_2e508217();
t_142 = t_99.f_1.clone();
t_143 = Tstd_Tuple2_bf336508 { f_0: t_141, f_1: t_142 };
t_144 = t_143;
t_146 = 0u64;
t_147 = (t_140.len() as u64);
'l_L_148: loop {
__nm_tick("strata.kernel.segments.analyze");
if ((((t_146) >= (t_147)) as u8)) != 0 {
break 'l_L_148;
} else {
}
t_145 = t_140[__nm_ix(t_146)].clone();
t_149 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_145.clone());
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_150 = __f0.clone();
t_151 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_152 = v_138.f_2.clone();
t_153 = k_std_map_has_e02d1ba1_u(t_151, t_152, v_150.clone());
if (t_153) != 0 {
t_154 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_155 = t_144.f_0.clone();
t_156 = k_std_set_insert_7629e770_u(t_154, t_155, v_150);
t_157 = t_144.f_1.clone();
r_165 = Tstd_Tuple2_bf336508 { f_0: t_156, f_1: t_157 };
} else {
t_158 = t_144.f_0.clone();
t_159 = t_144.f_1.clone();
t_160 = v_129.f_0.clone();
t_161 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(t_160));
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(".")));
t_163 = __nm_cat(&*(t_162), &*(t_145));
t_164 = { let mut __t = t_159; let __v = t_163; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_165 = Tstd_Tuple2_bf336508 { f_0: t_158, f_1: t_164 };
}
r_174 = r_165;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_166 = __f0.clone();
t_167 = t_144.f_0.clone();
t_168 = t_144.f_1.clone();
t_169 = v_129.f_0.clone();
t_170 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(t_169));
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(".")));
t_172 = __nm_cat(&*(t_171), &*(t_145));
t_173 = { let mut __t = t_168; let __v = t_172; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_174 = Tstd_Tuple2_bf336508 { f_0: t_167, f_1: t_173 };
}
_ => {
__nm_trap();
}
}
}
t_144 = r_174;
t_146 = (t_146).wrapping_add(1u64);
}
x_175 = t_144;
t_176 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_177 = t_99.f_0.clone();
t_178 = x_175.f_0.clone();
t_179 = Tstd_Tuple2_b29f2922 { f_0: v_129, f_1: t_178 };
t_180 = k_std_map_insert_3faa3e4d_u(t_176, t_177, v_106, t_179);
t_181 = x_175.f_1.clone();
r_182 = Tstd_Tuple2_7237f1b6 { f_0: t_180, f_1: t_181 };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_182;
}
_ => {
__nm_trap();
}
}
}
r_187 = r_183;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_184 = __f0.clone();
t_185 = t_99.f_0.clone();
t_186 = t_99.f_1.clone();
r_187 = Tstd_Tuple2_7237f1b6 { f_0: t_185, f_1: t_186 };
}
_ => {
__nm_trap();
}
}
}
t_99 = r_187;
t_101 = (t_101).wrapping_add(1u64);
}
x_188 = t_99;
t_189 = x_188.f_0.clone();
t_190 = k_std_map_size_65c2ccaf(t_189);
t_191 = Big::S(0i64);
t_192 = __nm_beq(t_190, t_191);
if (t_192) != 0 {
r_193 = Big::S(0i64);
} else {
r_193 = Big::S(1i64);
}
x_194 = r_193;
t_195 = k_strata_kernel_segments_MAX_HOPS_e209aa89(0u8);
t_196 = __nm_blt(t_195, x_194.clone());
if (t_196) != 0 {
t_197 = x_188.f_1.clone();
t_198 = __nm_bdec(x_194);
t_199 = __nm_cat(&*(Arc::<str>::from("the predicate reaches ")), &*(t_198));
t_200 = __nm_cat(&*(t_199), &*(Arc::<str>::from(" references from the subject record, more than ")));
t_201 = k_strata_kernel_segments_MAX_HOPS_e209aa89(0u8);
t_202 = __nm_bdec(t_201);
t_203 = __nm_cat(&*(t_200), &*(t_202));
t_204 = __nm_cat(&*(t_203), &*(Arc::<str>::from(" (SEG-004)")));
r_205 = { let mut __t = t_197; let __v = t_204; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
} else {
r_205 = x_188.f_1.clone();
}
x_206 = r_205;
t_207 = __nm_bofu((((x_206.len() as u64)) as u128));
t_208 = Big::S(0i64);
t_209 = __nm_beq(t_207, t_208);
if (t_209) != 0 {
t_210 = x_93.f_0.clone();
t_211 = t_56.f_1.clone();
t_212 = x_188.f_0.clone();
t_213 = t_56.f_3.clone();
t_214 = t_56.f_4.clone();
t_215 = Tstrata_kernel_segments_Reads { f_0: t_210, f_1: t_211, f_2: t_212, f_3: t_213, f_4: t_214, f_5: x_8 };
t_216 = t_56.f_3.clone();
t_217 = k_strata_kernel_segments_indexable_a5e848cd(a2);
t_218 = ((t_216) & (t_217));
t_219 = Tstrata_kernel_segments_Analysis { f_0: t_215, f_1: t_218 };
r_220 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C0(t_219)) };
} else {
r_220 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C1(x_206)) };
}
r_221 = r_220;
}
_ => {
__nm_trap();
}
}
}
return r_221;
}

pub fn k_strata_kernel_segments_batch_current_c095229c_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_7: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
t_7 = { let __c0 = a1.f_0.clone(); let __c1 = a1.f_2.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_batch_current_c095229c_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
return k_std_array_any_831478f2_u(t_7, a0);
}

pub fn k_strata_kernel_segments_batch_current_c095229c_u_l_0(mut cp_2: Tstrata_types_SegmentId, mut cp_5: u64, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_1: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
t_1 = a0.f_0.clone();
t_3 = k_strata_types_SegmentId_eq_70eafeff_u(t_1, cp_2);
t_4 = a0.f_4.clone();
t_6 = (((t_4) == (cp_5)) as u8);
return ((t_3) & (t_6));
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_kernel_segments_Batch, mut a2: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad {
let mut t_0: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u32 = 0u32;
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_10: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u32 = 0u32;
let mut t_15: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u32 = 0u32;
let mut r_20: Tstrata_kernel_segments_BatchLoad = Tstrata_kernel_segments_BatchLoad::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
t_1 = a0.f_2.clone();
t_2 = a1.f_3.clone();
t_3 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_4 = Big::S(1i64);
t_5 = __nm_badd(t_3, t_4);
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_6 = ((__nm_btos(t_5)) as u32);
r_20 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C0(t_1, t_2, t_6)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
t_9 = a0.f_2.clone();
t_10 = a1.f_3.clone();
t_11 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_12 = Big::S(1i64);
t_13 = __nm_badd(t_11, t_12);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_14 = ((__nm_btos(t_13)) as u32);
r_20 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C1(t_9, v_7, v_8, t_10, t_14)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
t_15 = a0.f_0.clone();
t_16 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_18.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_19 = ((__nm_btos(t_18)) as u32);
r_20 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C2(t_15, a2, t_19)) };
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_kernel_segments_Batch, mut a2: Arc<Vec<Tstrata_types_Record>>, mut a3: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a4: Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75 {
let mut x_0: Big = Big::default();
let mut t_1: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_2: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_3: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut r_14: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_15: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_16: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_17: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut v_23: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_24: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_25: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_26: u8 = 0u8;
let mut x_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut r_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut x_32: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_37: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>);
let mut t_38: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut x_42: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_43: u8 = 0u8;
let mut t_44: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_45: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_48: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_51: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_52: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_55: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut r_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut x_61: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_63: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_64: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_65: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_66: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut t_70: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_71: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_73: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_74: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_75: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_77: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_78: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_79: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_80: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_83: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_84: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut x_85: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_88: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_89: u64 = 0u64;
let mut t_90: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_91: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_92: u64 = 0u64;
let mut t_93: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_94: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_95: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut r_97: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_98: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_100: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
let mut r_101: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
x_0 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_1 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_7 = t_3.f_0.clone();
t_8 = a1.f_0.clone();
t_9 = k_strata_types_SegmentId_eq_70eafeff_u(t_7, t_8);
if (t_9) != 0 {
t_10 = t_3.f_4.clone();
t_11 = a1.f_2.clone();
t_12 = (((t_10) == (t_11)) as u8);
if (t_12) != 0 {
r_13 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_3)) };
} else {
r_13 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_14 = r_13;
} else {
r_14 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
x_17 = t_2;
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_18 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_19 = a1.f_0.clone();
t_20 = a1.f_1.clone();
t_21 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_20);
t_22 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_19, t_21)) };
r_101 = Tstd_Tuple2_ad799d75 { f_0: t_18, f_1: t_22 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_23 = __f0.clone();
t_24 = a1.f_1.clone();
t_25 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
t_26 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_24, t_25);
if (t_26) != 0 {
x_27 = __nm_bofu((((a3.len() as u64)) as u128));
t_28 = Big::S(0i64);
t_29 = __nm_ble(x_27.clone(), x_0.clone());
if (t_29) != 0 {
r_30 = x_27.clone();
} else {
r_30 = x_0.clone();
}
t_31 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(r_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_28.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_28.clone()), r_30.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_32 = __nm_arr_slice("strata.kernel.segments.batch_targets", a3, ((__nm_btos(t_28)) as u64), ((__nm_btos(r_30)) as u64));
t_37 = { let __c0 = v_23.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { k_strata_kernel_segments_batch_targets_3dd986bb_u_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>) };
t_38 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_39 = 0u64;
t_40 = (x_32.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
{ let __v = (&*(t_37.clone()))(x_32[__nm_ix(t_39)].clone()); __nm_push("strata.kernel.segments.batch_targets", &mut t_38, __v); }
t_39 = (t_39).wrapping_add(1u64);
}
x_42 = t_38;
t_43 = __nm_blt(x_0, x_27);
if (t_43) != 0 {
t_44 = a1.f_0.clone();
t_45 = a1.f_1.clone();
t_46 = a1.f_2.clone();
t_47 = a1.f_3.clone();
t_48 = a1.f_4.clone();
t_49 = a1.f_5.clone();
t_50 = Tstrata_kernel_segments_Batch { f_0: t_44, f_1: t_45, f_2: t_46, f_3: t_47, f_4: t_48, f_5: t_49, f_6: a4 };
r_54 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_50)) };
} else {
t_51 = a1.f_0.clone();
t_52 = a1.f_1.clone();
t_53 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_52);
r_54 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_51, t_53)) };
}
x_55 = r_54;
r_100 = Tstd_Tuple2_ad799d75 { f_0: x_42, f_1: x_55 };
} else {
x_56 = __nm_bofu((((a2.len() as u64)) as u128));
t_57 = Big::S(0i64);
t_58 = __nm_ble(x_56.clone(), x_0.clone());
if (t_58) != 0 {
r_59 = x_56.clone();
} else {
r_59 = x_0.clone();
}
t_60 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(r_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), t_57.clone())) | (__nm_blt(__nm_bsub(t_60.clone(), t_57.clone()), r_59.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_61 = __nm_arr_slice("strata.kernel.segments.batch_targets", a2, ((__nm_btos(t_57)) as u64), ((__nm_btos(r_59)) as u64));
t_62 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_63 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_64 = Tstd_Tuple2_e6ca380d { f_0: t_62, f_1: t_63 };
t_65 = t_64;
t_67 = 0u64;
t_68 = (x_61.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = x_61[__nm_ix(t_67)].clone();
t_70 = v_23.f_9.clone();
t_71 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_66.clone(), t_70);
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_72 = t_65.f_0.clone();
t_73 = t_66.f_0.clone();
t_74 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_73)) };
r_84 = Tstd_Tuple2_e6ca380d { f_0: t_72, f_1: t_74 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_75 = __f0.clone();
t_76 = t_65.f_0.clone();
t_77 = v_23.f_0.clone();
t_78 = t_66.f_0.clone();
t_79 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_78)) };
t_80 = Tstrata_kernel_segments_Target { f_0: t_77, f_1: v_75, f_2: t_79 };
t_81 = { let mut __t = t_76; let __v = t_80; __nm_push("strata.kernel.segments.batch_targets", &mut __t, __v); __t };
t_82 = t_66.f_0.clone();
t_83 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_82)) };
r_84 = Tstd_Tuple2_e6ca380d { f_0: t_81, f_1: t_83 };
}
_ => {
__nm_trap();
}
}
}
t_65 = r_84;
t_67 = (t_67).wrapping_add(1u64);
}
x_85 = t_65;
t_86 = __nm_blt(x_0, x_56);
if (t_86) != 0 {
t_87 = a1.f_0.clone();
t_88 = a1.f_1.clone();
t_89 = a1.f_2.clone();
t_90 = x_85.f_1.clone();
t_91 = a1.f_4.clone();
t_92 = a1.f_5.clone();
t_93 = Tstrata_kernel_segments_Batch { f_0: t_87, f_1: t_88, f_2: t_89, f_3: t_90, f_4: t_91, f_5: t_92, f_6: a4 };
r_97 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_93)) };
} else {
t_94 = a1.f_0.clone();
t_95 = a1.f_1.clone();
t_96 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_95);
r_97 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_94, t_96)) };
}
x_98 = r_97;
t_99 = x_85.f_0.clone();
r_100 = Tstd_Tuple2_ad799d75 { f_0: t_99, f_1: x_98 };
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
return r_101;
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_u_l_33(mut cp_34: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target {
let mut t_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_36: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
t_35 = a0.f_1.clone();
t_36 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
return Tstrata_kernel_segments_Target { f_0: cp_34, f_1: t_35, f_2: t_36 };
}

pub fn k_strata_kernel_segments_changes_14599c0f(mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Arc<Vec<Tstd_Tuple2_6da49e2a>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: u64 = 0u64;
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_13: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_16: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut v_17: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_18: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_19: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_20: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_21: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_22: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut v_23: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_24: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_25: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_26: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut v_27: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_28: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_29: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_30: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_31: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_34: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_35: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_36: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_37: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_38: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_39: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_40: u64 = 0u64;
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_6da49e2a>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segments.changes");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = t_2.f_6.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_7 = __f0.clone();
r_42 = t_1;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
r_42 = t_1;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_42 = t_1;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_13 = __f0.clone();
t_14 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_15 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_13)) };
t_16 = Tstd_Tuple2_6da49e2a { f_0: t_14, f_1: t_15 };
r_42 = { let mut __t = t_1; let __v = t_16; __nm_push("strata.kernel.segments.changes", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
t_20 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_17)) };
t_21 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_18)) };
t_22 = Tstd_Tuple2_6da49e2a { f_0: t_20, f_1: t_21 };
r_42 = { let mut __t = t_1; let __v = t_22; __nm_push("strata.kernel.segments.changes", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_23 = __f0.clone();
t_24 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_23)) };
t_25 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_26 = Tstd_Tuple2_6da49e2a { f_0: t_24, f_1: t_25 };
r_42 = { let mut __t = t_1; let __v = t_26; __nm_push("strata.kernel.segments.changes", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
r_42 = t_1;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
r_42 = t_1;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
v_36 = __f3.clone();
v_37 = __f4.clone();
v_38 = __f5.clone();
v_39 = __f6.clone();
v_40 = __f7.clone();
v_41 = __f8.clone();
r_42 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_42;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_segments_cross_33a01584_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Tstrata_kernel_expr_Env, mut a3: Tstrata_kernel_expr_Env, mut a4: Arc<Vec<i64>>) -> Arc<Vec<i64>> {
let mut t_0: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_5: i64 = 0i64;
let mut t_6: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_7: i64 = 0i64;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: i64 = 0i64;
let mut x_20: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: i64 = 0i64;
let mut r_36: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut r_37: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut r_38: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_40: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_41: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_43: Arc<Vec<i64>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, a3);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_expr_eval_1a19cd7b_u(a1, a2);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_segments_number_386e5750(v_1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_39 = a4;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_5 = __f0.clone();
t_6 = k_strata_kernel_segments_number_386e5750(v_3);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_38 = a4;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_7 = __f0.clone();
t_8 = __nm_bofs(((v_7) as i128));
t_9 = __nm_bofs(((v_5) as i128));
x_10 = __nm_bsub(t_8, t_9);
t_11 = Big::S(9223372036854775807i64);
t_12 = __nm_bneg(t_11);
t_13 = Big::S(1i64);
t_14 = __nm_bsub(t_12, t_13);
t_15 = __nm_ble(t_14, x_10.clone());
t_16 = Big::S(9223372036854775807i64);
t_17 = __nm_ble(x_10.clone(), t_16);
t_18 = ((t_15) & (t_17));
if (t_18) != 0 {
if (((__nm_blt(x_10.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_10.clone())))) != 0 {
__nm_fail("strata.kernel.segments.cross", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_19 = ((__nm_btos(x_10.clone())) as i64);
x_20 = { let mut __t = a4; let __v = t_19; __nm_push("strata.kernel.segments.cross", &mut __t, __v); __t };
t_21 = Big::S(9223372036854775807i64);
t_22 = __nm_bneg(t_21);
t_23 = Big::S(1i64);
t_24 = __nm_bsub(t_22, t_23);
t_25 = Big::S(1i64);
t_26 = __nm_badd(x_10.clone(), t_25);
t_27 = __nm_ble(t_24, t_26);
t_28 = Big::S(1i64);
t_29 = __nm_badd(x_10.clone(), t_28);
t_30 = Big::S(9223372036854775807i64);
t_31 = __nm_ble(t_29, t_30);
t_32 = ((t_27) & (t_31));
if (t_32) != 0 {
t_33 = Big::S(1i64);
t_34 = __nm_badd(x_10, t_33);
if (((__nm_blt(t_34.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.segments.cross", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_35 = ((__nm_btos(t_34)) as i64);
r_36 = { let mut __t = x_20; let __v = t_35; __nm_push("strata.kernel.segments.cross", &mut __t, __v); __t };
} else {
r_36 = x_20;
}
r_37 = r_36;
} else {
r_37 = a4;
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
r_41 = r_39;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_40 = __f0.clone();
r_41 = a4;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_42 = __f0.clone();
r_43 = a4;
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Rows, mut a4: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_6: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_17: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_18: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_21: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_22: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_23: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_24: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_25: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_26: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut v_30: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_31: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_32: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_33: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_36: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_38: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_39: u8 = 0u8;
let mut t_40: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_41: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_42: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_45: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_46: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_47: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut x_48: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_49: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_50: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_51: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut t_55: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_56: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_57: u8 = 0u8;
let mut r_58: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_59: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_60: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_61: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_62: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_63: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_64: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_65: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_66: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_68: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_69: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_72: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_73: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_74: u64 = 0u64;
let mut t_75: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_76: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_81: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_87: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_88: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_91: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_93: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_94: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_95: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_96: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_97: u8 = 0u8;
let mut t_98: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_99: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_100: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_101: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_102: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_104: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_105: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_106: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_108: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_110: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_111: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_112: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_114: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_115: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_118: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_120: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_121: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_123: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_124: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_126: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_127: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_128: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_130: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_131: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_132: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_133: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_134: u8 = 0u8;
let mut t_135: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut x_136: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_137: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_138: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut x_140: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_141: u8 = 0u8;
let mut x_142: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_143: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_144: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_145: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_146: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_147: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_148: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_149: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_150: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_151: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_153: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_154: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_155: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_156: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_157: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_158: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_159: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_160: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_161: u64 = 0u64;
let mut t_162: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_163: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_164: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_165: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_166: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_167: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_171: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_172: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_173: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_174: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_175: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_176: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_177: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_178: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_179: u64 = 0u64;
let mut t_180: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_181: u64 = 0u64;
let mut t_182: u64 = 0u64;
let mut t_183: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_184: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_186: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_187: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_188: u64 = 0u64;
let mut t_189: u64 = 0u64;
let mut t_190: u8 = 0u8;
let mut t_191: u8 = 0u8;
let mut t_192: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_193: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_194: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_195: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_196: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_197: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_198: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_199: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_200: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_201: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_202: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_203: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_204: u64 = 0u64;
let mut t_205: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_206: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_207: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_208: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_209: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_210: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_211: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_212: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_213: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_214: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_215: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_216: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_217: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_219: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_220: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_221: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_222: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_223: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_224: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_225: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_227: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_228: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_229: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_230: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_231: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_232: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_233: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_234: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_235: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_236: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_237: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_238: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_239: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_240: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_241: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_242: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_243: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_244: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_245: u64 = 0u64;
let mut t_246: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_247: u64 = 0u64;
let mut t_248: u64 = 0u64;
let mut t_249: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_250: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_251: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_252: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_253: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_254: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_255: u8 = 0u8;
let mut t_256: u8 = 0u8;
let mut t_257: u8 = 0u8;
let mut r_258: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_259: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_260: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_261: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_262: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_263: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_264: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_265: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_266: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_267: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_268: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_269: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_270: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_271: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_272: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_273: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_274: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_275: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_276: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_277: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_278: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_279: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_280: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_281: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_282: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_283: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_284: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_285: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_286: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_287: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_288: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_289: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_290: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_291: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_292: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_293: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_294: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_295: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_296: u8 = 0u8;
let mut t_297: u8 = 0u8;
let mut t_298: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_299: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_300: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_302: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_303: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_304: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_305: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_306: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_307: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_308: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_309: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_310: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_311: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_312: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_313: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_314: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_315: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_316: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_317: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_318: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_319: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_320: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_321: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_322: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_323: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_324: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_325: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_326: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_327: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_328: u8 = 0u8;
let mut x_329: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_330: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_331: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_332: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_333: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_334: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_335: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_336: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_337: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_338: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_339: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_340: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_341: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_342: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_343: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_344: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_345: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_346: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_347: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_348: u64 = 0u64;
let mut t_349: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_350: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_351: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_352: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_353: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_354: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_355: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_356: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_357: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_358: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_359: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_360: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_361: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_362: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_363: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_364: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_365: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_366: u64 = 0u64;
let mut t_367: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_368: u64 = 0u64;
let mut t_369: u64 = 0u64;
let mut t_370: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_371: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_372: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_373: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_374: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_375: u64 = 0u64;
let mut t_376: u64 = 0u64;
let mut t_377: u8 = 0u8;
let mut t_378: u8 = 0u8;
let mut t_379: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_380: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_381: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_382: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_383: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_384: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_385: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_386: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_387: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_388: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_389: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_390: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_391: u64 = 0u64;
let mut t_392: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_393: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_394: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_395: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_396: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_397: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_398: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_399: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_400: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_401: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_402: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_403: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_404: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_405: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_406: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_407: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_408: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_409: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_410: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_411: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_412: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_413: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_414: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_415: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_416: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_417: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_418: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_419: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_420: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_421: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_422: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_423: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_424: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_425: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_426: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_427: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_428: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_429: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_430: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_431: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_432: u64 = 0u64;
let mut t_433: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_434: u64 = 0u64;
let mut t_435: u64 = 0u64;
let mut t_436: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_437: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_438: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_439: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_440: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_441: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_442: u8 = 0u8;
let mut t_443: u8 = 0u8;
let mut t_444: u8 = 0u8;
let mut r_445: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_446: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_447: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_448: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_449: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_450: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_451: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_452: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_453: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_454: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_455: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_456: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_457: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_458: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_459: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_460: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_461: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_462: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_463: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_464: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_465: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_466: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_467: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_468: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_469: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_470: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_471: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_472: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_473: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_474: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_475: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_476: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_477: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_478: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_479: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_480: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_481: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_482: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_483: u8 = 0u8;
let mut t_484: u8 = 0u8;
let mut t_485: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_486: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_487: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_488: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_489: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_490: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_491: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_492: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_493: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_494: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_495: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_496: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_497: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_498: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_499: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_500: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_501: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_502: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_503: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_504: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_505: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_506: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_507: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_508: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_509: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_510: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_511: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_512: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_513: u8 = 0u8;
let mut t_514: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_515: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_516: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_517: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_518: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_519: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_520: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_521: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_522: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_523: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_524: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_525: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_526: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_527: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_528: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_529: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_530: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_531: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_532: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_533: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut r_534: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_535: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_536: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_537: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_538: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_539: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_540: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_541: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_542: Arc<str> = Arc::<str>::from("");
let mut t_543: Arc<str> = Arc::<str>::from("");
let mut t_544: Arc<str> = Arc::<str>::from("");
let mut t_545: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_546: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_547: Arc<str> = Arc::<str>::from("");
let mut t_548: Arc<str> = Arc::<str>::from("");
let mut t_549: Arc<str> = Arc::<str>::from("");
let mut t_550: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_551: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_552: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_553: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_554: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_555: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_556: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_557: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_558: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_559: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut r_560: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_1, Arc::<str>::from("no such tenant"));
r_560 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a1.f_2.clone();
x_5 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: t_4 };
t_6 = k_std_map_empty_07528fba();
t_7 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_9 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_10 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_11 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_12 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_13 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_14 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_15 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_16 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_17 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_18 = Tstrata_kernel_segments_SegmentWrite { f_0: t_6, f_1: t_7, f_2: t_8, f_3: t_9, f_4: t_10, f_5: t_11, f_6: t_12, f_7: t_13, f_8: t_14, f_9: t_15, f_10: t_16, f_11: t_17 };
t_19 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_20 = Arc::new(Vec::<Tstrata_types_Check>::new());
x_21 = Tstrata_kernel_segments_Decided { f_0: t_18, f_1: t_19, f_2: t_20 };
t_22 = k_std_set_empty_dfc58152();
t_23 = Tstd_Tuple2_fada4cb3 { f_0: x_21, f_1: t_22 };
t_24 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_23)) };
t_25 = t_24;
t_27 = 0u64;
t_28 = (a2.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = a2[__nm_ix(t_27)].clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_30 = __f0.clone();
t_31 = t_26.f_0.clone();
t_32 = t_26.f_1.clone();
x_33 = Tstd_Tuple2_8b48a8ec { f_0: t_31, f_1: t_32 };
t_34 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_35 = k_std_Tuple2_cmp_4dab94eb(t_34);
t_36 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_37 = (&*(t_35))(t_36);
t_38 = v_30.f_1.clone();
t_39 = k_std_set_has_51e6e3b1_u(t_37, t_38, x_33.clone());
if (t_39) != 0 {
t_40 = v_30.f_0.clone();
t_41 = v_30.f_1.clone();
t_42 = Tstd_Tuple2_fada4cb3 { f_0: t_40, f_1: t_41 };
r_553 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_42)) };
} else {
t_43 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_44 = k_std_Tuple2_cmp_4dab94eb(t_43);
t_45 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_46 = (&*(t_44))(t_45);
t_47 = v_30.f_1.clone();
x_48 = k_std_set_insert_0b86739c_u(t_46, t_47, x_33.clone());
t_49 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_50 = t_49;
t_52 = 0u64;
t_53 = (a0.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = a0[__nm_ix(t_52)].clone();
{ let __nm_s = t_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_55 = t_51.f_0.clone();
t_56 = t_26.f_0.clone();
t_57 = k_strata_types_SegmentId_eq_70eafeff_u(t_55, t_56);
if (t_57) != 0 {
r_58 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_51)) };
} else {
r_58 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_60 = r_58;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_59 = __f0.clone();
r_60 = t_50;
}
_ => {
__nm_trap();
}
}
}
t_50 = r_60;
t_52 = (t_52).wrapping_add(1u64);
}
x_61 = t_50;
{ let __nm_s = x_61;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_62 = v_30.f_0.clone();
t_63 = Tstd_Tuple2_fada4cb3 { f_0: t_62, f_1: x_48 };
r_552 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_63)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_64 = __f0.clone();
t_65 = v_30.f_0.clone();
t_66 = t_65.f_0.clone();
t_67 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_68 = t_66.f_0.clone();
t_69 = v_64.f_0.clone();
t_70 = k_std_map_has_44c3bb35_u(t_67, t_68, t_69);
if (t_70) != 0 {
r_76 = t_66.f_0.clone();
} else {
t_71 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_72 = t_66.f_0.clone();
t_73 = v_64.f_0.clone();
t_74 = v_64.f_4.clone();
t_75 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_74)) };
r_76 = k_std_map_insert_7ddb8aa8_u(t_71, t_72, t_73, t_75);
}
t_77 = t_66.f_1.clone();
t_78 = t_66.f_2.clone();
t_79 = t_66.f_3.clone();
t_80 = t_66.f_4.clone();
t_81 = t_66.f_5.clone();
t_82 = t_66.f_6.clone();
t_83 = t_66.f_7.clone();
t_84 = t_66.f_8.clone();
t_85 = t_66.f_9.clone();
t_86 = t_66.f_10.clone();
t_87 = t_66.f_11.clone();
t_88 = Tstrata_kernel_segments_SegmentWrite { f_0: r_76, f_1: t_77, f_2: t_78, f_3: t_79, f_4: t_80, f_5: t_81, f_6: t_82, f_7: t_83, f_8: t_84, f_9: t_85, f_10: t_86, f_11: t_87 };
t_89 = t_65.f_1.clone();
t_90 = t_65.f_2.clone();
x_91 = Tstrata_kernel_segments_Decided { f_0: t_88, f_1: t_89, f_2: t_90 };
t_92 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_93 = k_std_Tuple2_cmp_4dab94eb(t_92);
t_94 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_95 = (&*(t_93))(t_94);
t_96 = a3.f_0.clone();
t_97 = k_std_set_has_51e6e3b1_u(t_95, t_96, x_33.clone());
if (t_97) != 0 {
t_98 = x_91.f_0.clone();
t_99 = t_98.f_0.clone();
t_100 = t_98.f_1.clone();
t_101 = v_64.f_0.clone();
t_102 = t_26.f_1.clone();
t_103 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_104 = k_std_Tuple2_cmp_4dab94eb(t_103);
t_105 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_106 = (&*(t_104))(t_105);
t_107 = a3.f_1.clone();
t_108 = k_std_map_get_3c6714a7_u(t_106, t_107, x_33.clone());
t_109 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_110 = k_std_Tuple2_cmp_4dab94eb(t_109);
t_111 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_112 = (&*(t_110))(t_111);
t_113 = a3.f_2.clone();
t_114 = k_std_map_get_ddb72bdb_u(t_112, t_113, x_33.clone());
t_115 = Tstrata_kernel_segments_Seen { f_0: t_101, f_1: t_102, f_2: t_108, f_3: t_114 };
t_116 = { let mut __t = t_100; let __v = t_115; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_117 = t_98.f_2.clone();
t_118 = t_98.f_3.clone();
t_119 = t_98.f_4.clone();
t_120 = t_98.f_5.clone();
t_121 = t_98.f_6.clone();
t_122 = t_98.f_7.clone();
t_123 = t_98.f_8.clone();
t_124 = t_98.f_9.clone();
t_125 = t_98.f_10.clone();
t_126 = t_98.f_11.clone();
t_127 = Tstrata_kernel_segments_SegmentWrite { f_0: t_99, f_1: t_116, f_2: t_117, f_3: t_118, f_4: t_119, f_5: t_120, f_6: t_121, f_7: t_122, f_8: t_123, f_9: t_124, f_10: t_125, f_11: t_126 };
t_128 = x_91.f_1.clone();
t_129 = x_91.f_2.clone();
x_130 = Tstrata_kernel_segments_Decided { f_0: t_127, f_1: t_128, f_2: t_129 };
t_131 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_132 = a3.f_3.clone();
t_133 = t_26.f_1.clone();
t_134 = k_std_set_has_f7dc0dff_u(t_131, t_132, t_133);
if (t_134) != 0 {
t_135 = Tstd_Tuple2_fada4cb3 { f_0: x_130, f_1: x_48 };
r_539 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_135)) };
} else {
x_136 = k_strata_kernel_segments_locate_b6f1ef24_u(v_64.clone(), x_5.clone(), t_26.clone());
{ let __nm_s = x_136;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_137 = __f0.clone();
{ let __nm_s = v_137;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_138 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_139 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
x_140 = Tstrata_kernel_segments_Evaluation { f_0: 0u8, f_1: t_138, f_2: t_139 };
x_141 = x_140.f_0.clone();
x_142 = x_140.f_1.clone();
t_143 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_144 = k_std_Tuple2_cmp_4dab94eb(t_143);
t_145 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_146 = (&*(t_144))(t_145);
t_147 = a3.f_1.clone();
t_148 = k_std_map_get_3c6714a7_u(t_146, t_147, x_33.clone());
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_141) != 0 {
t_149 = x_130.f_0.clone();
t_150 = t_149.f_0.clone();
t_151 = t_149.f_1.clone();
t_152 = t_149.f_2.clone();
t_153 = t_149.f_3.clone();
t_154 = t_149.f_4.clone();
t_155 = t_149.f_5.clone();
t_156 = v_64.f_0.clone();
t_157 = t_26.f_1.clone();
t_158 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_159 = v_64.f_0.clone();
t_160 = t_26.f_1.clone();
t_161 = v_64.f_4.clone();
t_162 = a4.f_3.clone();
t_163 = Tstrata_kernel_segments_Membership { f_0: t_159, f_1: t_160, f_2: t_161, f_3: t_162 };
t_164 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_163)) };
t_165 = Tstrata_kernel_segments_MembershipChange { f_0: t_156, f_1: t_157, f_2: t_158, f_3: t_164 };
t_166 = { let mut __t = t_155; let __v = t_165; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_167 = t_149.f_6.clone();
t_168 = t_149.f_7.clone();
t_169 = t_149.f_8.clone();
t_170 = t_149.f_9.clone();
t_171 = t_149.f_10.clone();
t_172 = t_149.f_11.clone();
t_173 = Tstrata_kernel_segments_SegmentWrite { f_0: t_150, f_1: t_151, f_2: t_152, f_3: t_153, f_4: t_154, f_5: t_166, f_6: t_167, f_7: t_168, f_8: t_169, f_9: t_170, f_10: t_171, f_11: t_172 };
t_174 = x_130.f_1.clone();
t_175 = v_64.f_0.clone();
t_176 = t_26.f_1.clone();
t_177 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) };
t_178 = a4.f_0.clone();
t_179 = v_64.f_4.clone();
t_180 = a4.f_2.clone();
t_181 = a4.f_1.clone();
t_182 = (t_181).wrapping_add(1u64);
t_183 = Tstrata_types_SegmentMembershipEvent { f_0: t_175, f_1: t_176, f_2: t_177, f_3: t_178, f_4: t_179, f_5: t_180, f_6: t_182 };
t_184 = { let mut __t = t_174; let __v = t_183; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_185 = x_130.f_2.clone();
r_186 = Tstrata_kernel_segments_Decided { f_0: t_173, f_1: t_184, f_2: t_185 };
} else {
r_186 = x_130;
}
r_253 = r_186;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_187 = __f0.clone();
if (x_141) != 0 {
t_188 = v_187.f_2.clone();
t_189 = v_64.f_4.clone();
t_190 = (((t_188) == (t_189)) as u8);
t_191 = ((t_190) ^ (1u8));
if (t_191) != 0 {
t_192 = x_130.f_0.clone();
t_193 = t_192.f_0.clone();
t_194 = t_192.f_1.clone();
t_195 = t_192.f_2.clone();
t_196 = t_192.f_3.clone();
t_197 = t_192.f_4.clone();
t_198 = t_192.f_5.clone();
t_199 = v_64.f_0.clone();
t_200 = t_26.f_1.clone();
t_201 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_187.clone())) };
t_202 = v_187.f_0.clone();
t_203 = v_187.f_1.clone();
t_204 = v_64.f_4.clone();
t_205 = v_187.f_3.clone();
t_206 = Tstrata_kernel_segments_Membership { f_0: t_202, f_1: t_203, f_2: t_204, f_3: t_205 };
t_207 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_206)) };
t_208 = Tstrata_kernel_segments_MembershipChange { f_0: t_199, f_1: t_200, f_2: t_201, f_3: t_207 };
t_209 = { let mut __t = t_198; let __v = t_208; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_210 = t_192.f_6.clone();
t_211 = t_192.f_7.clone();
t_212 = t_192.f_8.clone();
t_213 = t_192.f_9.clone();
t_214 = t_192.f_10.clone();
t_215 = t_192.f_11.clone();
t_216 = Tstrata_kernel_segments_SegmentWrite { f_0: t_193, f_1: t_194, f_2: t_195, f_3: t_196, f_4: t_197, f_5: t_209, f_6: t_210, f_7: t_211, f_8: t_212, f_9: t_213, f_10: t_214, f_11: t_215 };
t_217 = x_130.f_1.clone();
t_218 = x_130.f_2.clone();
r_219 = Tstrata_kernel_segments_Decided { f_0: t_216, f_1: t_217, f_2: t_218 };
} else {
r_219 = x_130;
}
r_252 = r_219;
} else {
t_220 = x_130.f_0.clone();
t_221 = t_220.f_0.clone();
t_222 = t_220.f_1.clone();
t_223 = t_220.f_2.clone();
t_224 = t_220.f_3.clone();
t_225 = t_220.f_4.clone();
t_226 = t_220.f_5.clone();
t_227 = v_64.f_0.clone();
t_228 = t_26.f_1.clone();
t_229 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_187)) };
t_230 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_231 = Tstrata_kernel_segments_MembershipChange { f_0: t_227, f_1: t_228, f_2: t_229, f_3: t_230 };
t_232 = { let mut __t = t_226; let __v = t_231; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_233 = t_220.f_6.clone();
t_234 = t_220.f_7.clone();
t_235 = t_220.f_8.clone();
t_236 = t_220.f_9.clone();
t_237 = t_220.f_10.clone();
t_238 = t_220.f_11.clone();
t_239 = Tstrata_kernel_segments_SegmentWrite { f_0: t_221, f_1: t_222, f_2: t_223, f_3: t_224, f_4: t_225, f_5: t_232, f_6: t_233, f_7: t_234, f_8: t_235, f_9: t_236, f_10: t_237, f_11: t_238 };
t_240 = x_130.f_1.clone();
t_241 = v_64.f_0.clone();
t_242 = t_26.f_1.clone();
t_243 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_244 = a4.f_0.clone();
t_245 = v_64.f_4.clone();
t_246 = a4.f_2.clone();
t_247 = a4.f_1.clone();
t_248 = (t_247).wrapping_add(1u64);
t_249 = Tstrata_types_SegmentMembershipEvent { f_0: t_241, f_1: t_242, f_2: t_243, f_3: t_244, f_4: t_245, f_5: t_246, f_6: t_248 };
t_250 = { let mut __t = t_240; let __v = t_249; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_251 = x_130.f_2.clone();
r_252 = Tstrata_kernel_segments_Decided { f_0: t_239, f_1: t_250, f_2: t_251 };
}
r_253 = r_252;
}
_ => {
__nm_trap();
}
}
}
x_254 = r_253;
t_255 = v_64.f_5.clone();
t_256 = v_64.f_6.clone();
t_257 = ((t_255) & (t_256));
if (t_257) != 0 {
r_258 = x_142;
} else {
r_258 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
{ let __nm_s = r_258;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_259 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_260 = k_std_Tuple2_cmp_4dab94eb(t_259);
t_261 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_262 = (&*(t_260))(t_261);
t_263 = a3.f_2.clone();
t_264 = k_std_map_get_ddb72bdb_u(t_262, t_263, x_33);
{ let __nm_s = t_264;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_286 = x_254;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_265 = __f0.clone();
t_266 = x_254.f_0.clone();
t_267 = t_266.f_0.clone();
t_268 = t_266.f_1.clone();
t_269 = t_266.f_2.clone();
t_270 = t_266.f_3.clone();
t_271 = t_266.f_4.clone();
t_272 = t_266.f_5.clone();
t_273 = t_266.f_6.clone();
t_274 = v_64.f_0.clone();
t_275 = t_26.f_1.clone();
t_276 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_274, t_275)) };
t_277 = { let mut __t = t_273; let __v = t_276; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_278 = t_266.f_7.clone();
t_279 = t_266.f_8.clone();
t_280 = t_266.f_9.clone();
t_281 = t_266.f_10.clone();
t_282 = t_266.f_11.clone();
t_283 = Tstrata_kernel_segments_SegmentWrite { f_0: t_267, f_1: t_268, f_2: t_269, f_3: t_270, f_4: t_271, f_5: t_272, f_6: t_277, f_7: t_278, f_8: t_279, f_9: t_280, f_10: t_281, f_11: t_282 };
t_284 = x_254.f_1.clone();
t_285 = x_254.f_2.clone();
r_286 = Tstrata_kernel_segments_Decided { f_0: t_283, f_1: t_284, f_2: t_285 };
}
_ => {
__nm_trap();
}
}
}
r_320 = r_286;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_287 = __f0.clone();
t_288 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_289 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_290 = k_std_Tuple2_cmp_4dab94eb(t_289);
t_291 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_292 = (&*(t_290))(t_291);
t_293 = a3.f_2.clone();
t_294 = k_std_map_get_ddb72bdb_u(t_292, t_293, x_33);
t_295 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_287.clone())) };
t_296 = k_std_Option_eq_39d8a494_u(t_288, t_294, t_295);
t_297 = ((t_296) ^ (1u8));
if (t_297) != 0 {
t_298 = x_254.f_0.clone();
t_299 = t_298.f_0.clone();
t_300 = t_298.f_1.clone();
t_301 = t_298.f_2.clone();
t_302 = t_298.f_3.clone();
t_303 = t_298.f_4.clone();
t_304 = t_298.f_5.clone();
t_305 = t_298.f_6.clone();
t_306 = v_64.f_0.clone();
t_307 = t_26.f_1.clone();
t_308 = Tstrata_kernel_segments_Wake { f_0: t_306, f_1: t_307, f_2: v_287 };
t_309 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_308)) };
t_310 = { let mut __t = t_305; let __v = t_309; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_311 = t_298.f_7.clone();
t_312 = t_298.f_8.clone();
t_313 = t_298.f_9.clone();
t_314 = t_298.f_10.clone();
t_315 = t_298.f_11.clone();
t_316 = Tstrata_kernel_segments_SegmentWrite { f_0: t_299, f_1: t_300, f_2: t_301, f_3: t_302, f_4: t_303, f_5: t_304, f_6: t_310, f_7: t_311, f_8: t_312, f_9: t_313, f_10: t_314, f_11: t_315 };
t_317 = x_254.f_1.clone();
t_318 = x_254.f_2.clone();
r_319 = Tstrata_kernel_segments_Decided { f_0: t_316, f_1: t_317, f_2: t_318 };
} else {
r_319 = x_254;
}
r_320 = r_319;
}
_ => {
__nm_trap();
}
}
}
x_321 = r_320;
t_322 = Tstd_Tuple2_fada4cb3 { f_0: x_321, f_1: x_48 };
r_536 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_322)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_323 = __f0.clone();
t_324 = t_26.f_1.clone();
t_325 = a4.f_3.clone();
x_326 = k_strata_kernel_segments_evaluate_4531040b_u(v_64.clone(), a1.clone(), v_323, t_324, t_325);
{ let __nm_s = x_326;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_327 = __f0.clone();
x_328 = v_327.f_0.clone();
x_329 = v_327.f_1.clone();
t_330 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_331 = k_std_Tuple2_cmp_4dab94eb(t_330);
t_332 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_333 = (&*(t_331))(t_332);
t_334 = a3.f_1.clone();
t_335 = k_std_map_get_3c6714a7_u(t_333, t_334, x_33.clone());
{ let __nm_s = t_335;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_328) != 0 {
t_336 = x_130.f_0.clone();
t_337 = t_336.f_0.clone();
t_338 = t_336.f_1.clone();
t_339 = t_336.f_2.clone();
t_340 = t_336.f_3.clone();
t_341 = t_336.f_4.clone();
t_342 = t_336.f_5.clone();
t_343 = v_64.f_0.clone();
t_344 = t_26.f_1.clone();
t_345 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_346 = v_64.f_0.clone();
t_347 = t_26.f_1.clone();
t_348 = v_64.f_4.clone();
t_349 = a4.f_3.clone();
t_350 = Tstrata_kernel_segments_Membership { f_0: t_346, f_1: t_347, f_2: t_348, f_3: t_349 };
t_351 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_350)) };
t_352 = Tstrata_kernel_segments_MembershipChange { f_0: t_343, f_1: t_344, f_2: t_345, f_3: t_351 };
t_353 = { let mut __t = t_342; let __v = t_352; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_354 = t_336.f_6.clone();
t_355 = t_336.f_7.clone();
t_356 = t_336.f_8.clone();
t_357 = t_336.f_9.clone();
t_358 = t_336.f_10.clone();
t_359 = t_336.f_11.clone();
t_360 = Tstrata_kernel_segments_SegmentWrite { f_0: t_337, f_1: t_338, f_2: t_339, f_3: t_340, f_4: t_341, f_5: t_353, f_6: t_354, f_7: t_355, f_8: t_356, f_9: t_357, f_10: t_358, f_11: t_359 };
t_361 = x_130.f_1.clone();
t_362 = v_64.f_0.clone();
t_363 = t_26.f_1.clone();
t_364 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) };
t_365 = a4.f_0.clone();
t_366 = v_64.f_4.clone();
t_367 = a4.f_2.clone();
t_368 = a4.f_1.clone();
t_369 = (t_368).wrapping_add(1u64);
t_370 = Tstrata_types_SegmentMembershipEvent { f_0: t_362, f_1: t_363, f_2: t_364, f_3: t_365, f_4: t_366, f_5: t_367, f_6: t_369 };
t_371 = { let mut __t = t_361; let __v = t_370; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_372 = x_130.f_2.clone();
r_373 = Tstrata_kernel_segments_Decided { f_0: t_360, f_1: t_371, f_2: t_372 };
} else {
r_373 = x_130;
}
r_440 = r_373;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_374 = __f0.clone();
if (x_328) != 0 {
t_375 = v_374.f_2.clone();
t_376 = v_64.f_4.clone();
t_377 = (((t_375) == (t_376)) as u8);
t_378 = ((t_377) ^ (1u8));
if (t_378) != 0 {
t_379 = x_130.f_0.clone();
t_380 = t_379.f_0.clone();
t_381 = t_379.f_1.clone();
t_382 = t_379.f_2.clone();
t_383 = t_379.f_3.clone();
t_384 = t_379.f_4.clone();
t_385 = t_379.f_5.clone();
t_386 = v_64.f_0.clone();
t_387 = t_26.f_1.clone();
t_388 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_374.clone())) };
t_389 = v_374.f_0.clone();
t_390 = v_374.f_1.clone();
t_391 = v_64.f_4.clone();
t_392 = v_374.f_3.clone();
t_393 = Tstrata_kernel_segments_Membership { f_0: t_389, f_1: t_390, f_2: t_391, f_3: t_392 };
t_394 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_393)) };
t_395 = Tstrata_kernel_segments_MembershipChange { f_0: t_386, f_1: t_387, f_2: t_388, f_3: t_394 };
t_396 = { let mut __t = t_385; let __v = t_395; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_397 = t_379.f_6.clone();
t_398 = t_379.f_7.clone();
t_399 = t_379.f_8.clone();
t_400 = t_379.f_9.clone();
t_401 = t_379.f_10.clone();
t_402 = t_379.f_11.clone();
t_403 = Tstrata_kernel_segments_SegmentWrite { f_0: t_380, f_1: t_381, f_2: t_382, f_3: t_383, f_4: t_384, f_5: t_396, f_6: t_397, f_7: t_398, f_8: t_399, f_9: t_400, f_10: t_401, f_11: t_402 };
t_404 = x_130.f_1.clone();
t_405 = x_130.f_2.clone();
r_406 = Tstrata_kernel_segments_Decided { f_0: t_403, f_1: t_404, f_2: t_405 };
} else {
r_406 = x_130;
}
r_439 = r_406;
} else {
t_407 = x_130.f_0.clone();
t_408 = t_407.f_0.clone();
t_409 = t_407.f_1.clone();
t_410 = t_407.f_2.clone();
t_411 = t_407.f_3.clone();
t_412 = t_407.f_4.clone();
t_413 = t_407.f_5.clone();
t_414 = v_64.f_0.clone();
t_415 = t_26.f_1.clone();
t_416 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_374)) };
t_417 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_418 = Tstrata_kernel_segments_MembershipChange { f_0: t_414, f_1: t_415, f_2: t_416, f_3: t_417 };
t_419 = { let mut __t = t_413; let __v = t_418; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_420 = t_407.f_6.clone();
t_421 = t_407.f_7.clone();
t_422 = t_407.f_8.clone();
t_423 = t_407.f_9.clone();
t_424 = t_407.f_10.clone();
t_425 = t_407.f_11.clone();
t_426 = Tstrata_kernel_segments_SegmentWrite { f_0: t_408, f_1: t_409, f_2: t_410, f_3: t_411, f_4: t_412, f_5: t_419, f_6: t_420, f_7: t_421, f_8: t_422, f_9: t_423, f_10: t_424, f_11: t_425 };
t_427 = x_130.f_1.clone();
t_428 = v_64.f_0.clone();
t_429 = t_26.f_1.clone();
t_430 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_431 = a4.f_0.clone();
t_432 = v_64.f_4.clone();
t_433 = a4.f_2.clone();
t_434 = a4.f_1.clone();
t_435 = (t_434).wrapping_add(1u64);
t_436 = Tstrata_types_SegmentMembershipEvent { f_0: t_428, f_1: t_429, f_2: t_430, f_3: t_431, f_4: t_432, f_5: t_433, f_6: t_435 };
t_437 = { let mut __t = t_427; let __v = t_436; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_438 = x_130.f_2.clone();
r_439 = Tstrata_kernel_segments_Decided { f_0: t_426, f_1: t_437, f_2: t_438 };
}
r_440 = r_439;
}
_ => {
__nm_trap();
}
}
}
x_441 = r_440;
t_442 = v_64.f_5.clone();
t_443 = v_64.f_6.clone();
t_444 = ((t_442) & (t_443));
if (t_444) != 0 {
r_445 = x_329;
} else {
r_445 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
{ let __nm_s = r_445;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_446 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_447 = k_std_Tuple2_cmp_4dab94eb(t_446);
t_448 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_449 = (&*(t_447))(t_448);
t_450 = a3.f_2.clone();
t_451 = k_std_map_get_ddb72bdb_u(t_449, t_450, x_33);
{ let __nm_s = t_451;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_473 = x_441;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_452 = __f0.clone();
t_453 = x_441.f_0.clone();
t_454 = t_453.f_0.clone();
t_455 = t_453.f_1.clone();
t_456 = t_453.f_2.clone();
t_457 = t_453.f_3.clone();
t_458 = t_453.f_4.clone();
t_459 = t_453.f_5.clone();
t_460 = t_453.f_6.clone();
t_461 = v_64.f_0.clone();
t_462 = t_26.f_1.clone();
t_463 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_461, t_462)) };
t_464 = { let mut __t = t_460; let __v = t_463; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_465 = t_453.f_7.clone();
t_466 = t_453.f_8.clone();
t_467 = t_453.f_9.clone();
t_468 = t_453.f_10.clone();
t_469 = t_453.f_11.clone();
t_470 = Tstrata_kernel_segments_SegmentWrite { f_0: t_454, f_1: t_455, f_2: t_456, f_3: t_457, f_4: t_458, f_5: t_459, f_6: t_464, f_7: t_465, f_8: t_466, f_9: t_467, f_10: t_468, f_11: t_469 };
t_471 = x_441.f_1.clone();
t_472 = x_441.f_2.clone();
r_473 = Tstrata_kernel_segments_Decided { f_0: t_470, f_1: t_471, f_2: t_472 };
}
_ => {
__nm_trap();
}
}
}
r_507 = r_473;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_474 = __f0.clone();
t_475 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_476 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_477 = k_std_Tuple2_cmp_4dab94eb(t_476);
t_478 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_479 = (&*(t_477))(t_478);
t_480 = a3.f_2.clone();
t_481 = k_std_map_get_ddb72bdb_u(t_479, t_480, x_33);
t_482 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_474.clone())) };
t_483 = k_std_Option_eq_39d8a494_u(t_475, t_481, t_482);
t_484 = ((t_483) ^ (1u8));
if (t_484) != 0 {
t_485 = x_441.f_0.clone();
t_486 = t_485.f_0.clone();
t_487 = t_485.f_1.clone();
t_488 = t_485.f_2.clone();
t_489 = t_485.f_3.clone();
t_490 = t_485.f_4.clone();
t_491 = t_485.f_5.clone();
t_492 = t_485.f_6.clone();
t_493 = v_64.f_0.clone();
t_494 = t_26.f_1.clone();
t_495 = Tstrata_kernel_segments_Wake { f_0: t_493, f_1: t_494, f_2: v_474 };
t_496 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_495)) };
t_497 = { let mut __t = t_492; let __v = t_496; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_498 = t_485.f_7.clone();
t_499 = t_485.f_8.clone();
t_500 = t_485.f_9.clone();
t_501 = t_485.f_10.clone();
t_502 = t_485.f_11.clone();
t_503 = Tstrata_kernel_segments_SegmentWrite { f_0: t_486, f_1: t_487, f_2: t_488, f_3: t_489, f_4: t_490, f_5: t_491, f_6: t_497, f_7: t_498, f_8: t_499, f_9: t_500, f_10: t_501, f_11: t_502 };
t_504 = x_441.f_1.clone();
t_505 = x_441.f_2.clone();
r_506 = Tstrata_kernel_segments_Decided { f_0: t_503, f_1: t_504, f_2: t_505 };
} else {
r_506 = x_441;
}
r_507 = r_506;
}
_ => {
__nm_trap();
}
}
}
x_508 = r_507;
t_509 = Tstd_Tuple2_fada4cb3 { f_0: x_508, f_1: x_48 };
r_535 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_509)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_510 = __f0.clone();
t_511 = v_510.f_0.clone();
t_512 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_513 = k_strata_types_ErrorKind_eq_2f326402_u(t_511, t_512);
if (t_513) != 0 {
t_514 = x_130.f_0.clone();
t_515 = t_514.f_0.clone();
t_516 = t_514.f_1.clone();
t_517 = t_514.f_2.clone();
t_518 = t_514.f_3.clone();
t_519 = t_514.f_4.clone();
t_520 = t_514.f_5.clone();
t_521 = t_514.f_6.clone();
t_522 = t_514.f_7.clone();
t_523 = t_514.f_8.clone();
t_524 = t_514.f_9.clone();
t_525 = t_514.f_10.clone();
t_526 = t_514.f_11.clone();
t_527 = Tstrata_kernel_segments_SegmentWrite { f_0: t_515, f_1: t_516, f_2: t_517, f_3: t_518, f_4: t_519, f_5: t_520, f_6: t_521, f_7: t_522, f_8: t_523, f_9: t_524, f_10: t_525, f_11: t_526 };
t_528 = x_130.f_1.clone();
t_529 = x_130.f_2.clone();
t_530 = v_510.f_2.clone();
t_531 = k_std_array_concat_a022c4f7_u(t_529, t_530);
t_532 = Tstrata_kernel_segments_Decided { f_0: t_527, f_1: t_528, f_2: t_531 };
t_533 = Tstd_Tuple2_fada4cb3 { f_0: t_532, f_1: x_48 };
r_534 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_533)) };
} else {
r_534 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_510)) };
}
r_535 = r_534;
}
_ => {
__nm_trap();
}
}
}
r_536 = r_535;
}
_ => {
__nm_trap();
}
}
}
r_538 = r_536;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_537 = __f0.clone();
r_538 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_537)) };
}
_ => {
__nm_trap();
}
}
}
r_539 = r_538;
}
r_551 = r_539;
} else {
t_540 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_541 = t_26.f_1.clone();
t_542 = t_541.f_0.clone();
t_543 = __nm_cat(&*(Arc::<str>::from("the membership of ")), &*(t_542));
t_544 = __nm_cat(&*(t_543), &*(Arc::<str>::from(" in segment ")));
t_545 = v_64.f_0.clone();
t_546 = t_545.f_0.clone();
t_547 = t_546.f_0.clone();
t_548 = __nm_cat(&*(t_544), &*(t_547));
t_549 = __nm_cat(&*(t_548), &*(Arc::<str>::from(" was not loaded")));
t_550 = k_strata_kernel_intent_DomainError_new_996df661_u(t_540, t_549);
r_551 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(t_550)) };
}
r_552 = r_551;
}
_ => {
__nm_trap();
}
}
}
r_553 = r_552;
}
r_555 = r_553;
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_554 = __f0.clone();
r_555 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_554)) };
}
_ => {
__nm_trap();
}
}
}
t_25 = r_555;
t_27 = (t_27).wrapping_add(1u64);
}
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_556 = __f0.clone();
t_557 = v_556.f_0.clone();
r_559 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_557)) };
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_558 = __f0.clone();
r_559 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_558)) };
}
_ => {
__nm_trap();
}
}
}
r_560 = r_559;
}
_ => {
__nm_trap();
}
}
}
return r_560;
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Rows, mut a4: Tstrata_kernel_segments_Occasion, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_3861bb73 {
let mut t_0: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut v_1: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_2: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_3: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_15: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_16: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
t_0 = k_strata_kernel_segments_decide_targets_b0650388_u(a0, a1, a2, a3, a4);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3861bb73::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
t_3 = t_2.f_0.clone();
t_4 = t_2.f_1.clone();
t_5 = v_1.f_1.clone();
t_6 = k_strata_kernel_segments_stamp_cc652fbc_u(t_5, a5);
t_7 = t_2.f_3.clone();
t_8 = t_2.f_4.clone();
t_9 = t_2.f_5.clone();
t_10 = t_2.f_6.clone();
t_11 = t_2.f_7.clone();
t_12 = t_2.f_8.clone();
t_13 = t_2.f_9.clone();
t_14 = t_2.f_10.clone();
t_15 = t_2.f_11.clone();
t_16 = Tstrata_kernel_segments_SegmentWrite { f_0: t_3, f_1: t_4, f_2: t_6, f_3: t_7, f_4: t_8, f_5: t_9, f_6: t_10, f_7: t_11, f_8: t_12, f_9: t_13, f_10: t_14, f_11: t_15 };
t_17 = v_1.f_1.clone();
t_18 = v_1.f_2.clone();
t_19 = Tstrata_kernel_segments_Decided { f_0: t_16, f_1: t_17, f_2: t_18 };
r_21 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_19)) };
}
__nm_Tstrata_types_Result_3861bb73::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Tstrata_kernel_segments_Definition, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_10: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut x_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_25: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_26: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_28: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_29: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_39: u8 = 0u8;
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_43: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_46: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_47: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_49: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_50: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_51: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_52: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_53: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_58: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_59: u8 = 0u8;
let mut r_60: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_61: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_62: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_63: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_64: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_66: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: u8 = 0u8;
let mut t_70: u8 = 0u8;
let mut t_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_72: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_77: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_78: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_80: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_81: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_83: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_84: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_85: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_86: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_89: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: u8 = 0u8;
let mut t_93: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_94: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: u64 = 0u64;
let mut t_97: u64 = 0u64;
let mut t_99: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_100: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_102: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: u64 = 0u64;
let mut t_105: u64 = 0u64;
let mut v_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut r_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_114: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_115: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_117: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_118: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_119: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_124: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
let mut t_125: Tstrata_types_Result_d495bdd6 = Tstrata_types_Result_d495bdd6::__nm_zero();
let mut v_126: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut t_127: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut x_128: u8 = 0u8;
let mut t_129: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_132: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_134: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_135: u32 = 0u32;
let mut t_136: u8 = 0u8;
let mut r_137: u32 = 0u32;
let mut x_138: u32 = 0u32;
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: u8 = 0u8;
let mut t_142: u32 = 0u32;
let mut t_143: Big = Big::default();
let mut t_144: Big = Big::default();
let mut t_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
let mut t_147: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_148: Big = Big::default();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Big = Big::default();
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: u32 = 0u32;
let mut t_156: Big = Big::default();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_161: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_162: Big = Big::default();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: u32 = 0u32;
let mut t_167: Big = Big::default();
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_172: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_173: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_174: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_175: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_176: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_177: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_178: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_179: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_180: u32 = 0u32;
let mut t_181: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_182: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_183: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_184: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_185: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_186: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_187: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_188: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_193: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_194: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: u8 = 0u8;
let mut t_200: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_201: Big = Big::default();
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_205: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_206: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_207: Big = Big::default();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_212: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_213: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_214: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_215: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_216: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_217: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_218: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_220: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_222: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_223: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_224: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_225: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_226: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_227: u64 = 0u64;
let mut t_228: u64 = 0u64;
let mut t_230: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_238: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_239: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_240: Big = Big::default();
let mut t_241: Big = Big::default();
let mut t_242: Big = Big::default();
let mut t_243: Big = Big::default();
let mut t_244: u8 = 0u8;
let mut t_245: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_251: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_252: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_253: Big = Big::default();
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_261: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_262: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_263: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_264: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_265: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut v_266: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_267: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_268: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_269: u8 = 0u8;
let mut t_270: u8 = 0u8;
let mut t_271: u8 = 0u8;
let mut t_276: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_277: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_278: Big = Big::default();
let mut t_279: Big = Big::default();
let mut t_280: Big = Big::default();
let mut t_281: Big = Big::default();
let mut t_282: u8 = 0u8;
let mut t_283: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_287: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_288: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_289: Big = Big::default();
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_294: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_295: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_296: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_297: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_298: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_299: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_300: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_301: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_302: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_303: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_304: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_305: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_306: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_307: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_308: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_309: u8 = 0u8;
let mut r_310: u8 = 0u8;
let mut x_311: u8 = 0u8;
let mut v_312: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_313: u64 = 0u64;
let mut r_314: u64 = 0u64;
let mut r_315: u64 = 0u64;
let mut x_316: u64 = 0u64;
let mut t_317: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_318: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_319: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_320: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_321: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_322: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_323: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_324: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_325: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_326: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_327: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_328: u8 = 0u8;
let mut t_329: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_330: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_331: u8 = 0u8;
let mut t_332: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_333: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_334: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_335: u64 = 0u64;
let mut v_336: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_337: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_338: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_339: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_340: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_341: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_342: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_343: u64 = 0u64;
let mut r_344: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_345: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_346: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_347: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_348: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_349: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_350: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_351: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_352: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_353: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_354: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_355: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_356: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_357: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_358: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_359: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_360: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_361: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_362: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_363: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut r_364: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_365: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_366: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_367: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut x_368: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_369: Tstrata_kernel_segments_Defined = Tstrata_kernel_segments_Defined::__nm_zero();
let mut v_370: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_371: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_372: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_373: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_374: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_375: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_376: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_377: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_378: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_379: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_380: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_381: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_382: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_383: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_384: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_385: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_386: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_387: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_388: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_389: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut r_390: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a3.f_0.clone();
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_5 = k_strata_kernel_intent_DomainError_new_996df661_u(t_4, Arc::<str>::from("the snapshot is of another tenant"));
r_390 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(t_5)) };
} else {
x_6 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_7 = a3.f_1.clone();
t_8 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
x_9 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(a0.clone(), t_7, t_8, x_6);
t_10 = x_9.f_0.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_11 = __f0.clone();
t_12 = a2.f_1.clone();
x_13 = k_std_str_trim_f3b21b62(t_12);
t_14 = __nm_bofu(((__nm_sblen(&*(x_13.clone()))) as u128));
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = k_strata_kernel_segments_MAX_NAME_CHARS_5514e03b(0u8);
t_18 = k_std_str_char_len_96e96389(x_13.clone());
t_19 = __nm_blt(t_17, t_18);
t_20 = ((t_16) | (t_19));
if (t_20) != 0 {
t_21 = x_9.f_1.clone();
t_22 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:name"), Arc::<str>::from("a name has 1 to 120 characters"));
x_23 = { let mut __t = t_21; let __v = t_22; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_24 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a segment name has 1 to 120 characters"), x_23.clone());
t_25 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_24)) };
r_28 = Tstd_Tuple2_62acca40 { f_0: t_25, f_1: x_23 };
} else {
t_26 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_27 = x_9.f_1.clone();
r_28 = Tstd_Tuple2_62acca40 { f_0: t_26, f_1: t_27 };
}
t_29 = r_28.f_0.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_38 = { let __c0 = a2.f_0.clone(); let __c1 = x_13.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_u_l_30(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_39 = k_std_array_any_831478f2_u(t_38, a1.clone());
if (x_39) != 0 {
t_40 = r_28.f_1.clone();
t_41 = __nm_cat(&*(x_13.clone()), &*(Arc::<str>::from(" is taken")));
t_42 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:name"), t_41);
x_43 = { let mut __t = t_40; let __v = t_42; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_44 = __nm_cat(&*(Arc::<str>::from("another segment is named ")), &*(x_13.clone()));
t_45 = k_strata_kernel_segments_invalid_67836d3b_u(t_44, x_43.clone());
t_46 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_45)) };
r_49 = Tstd_Tuple2_62acca40 { f_0: t_46, f_1: x_43 };
} else {
t_47 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_48 = r_28.f_1.clone();
r_49 = Tstd_Tuple2_62acca40 { f_0: t_47, f_1: t_48 };
}
t_50 = r_49.f_0.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_51 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_52 = t_51;
t_54 = 0u64;
t_55 = (a1.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = a1[__nm_ix(t_54)].clone();
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_57 = t_53.f_0.clone();
t_58 = a2.f_0.clone();
t_59 = k_strata_types_SegmentId_eq_70eafeff_u(t_57, t_58);
if (t_59) != 0 {
r_60 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_53)) };
} else {
r_60 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_62 = r_60;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_61 = __f0.clone();
r_62 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(v_61)) };
}
_ => {
__nm_trap();
}
}
}
t_52 = r_62;
t_54 = (t_54).wrapping_add(1u64);
}
x_63 = t_52;
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_64 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_65 = r_49.f_1.clone();
r_84 = Tstd_Tuple2_62acca40 { f_0: t_64, f_1: t_65 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_66 = __f0.clone();
t_67 = v_66.f_2.clone();
t_68 = a2.f_2.clone();
t_69 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_67, t_68);
t_70 = ((t_69) ^ (1u8));
t_71 = v_66.f_9.clone();
t_72 = a2.f_5.clone();
t_73 = k_strata_types_FieldId_eq_929a38f5_u(t_71, t_72);
t_74 = ((t_73) ^ (1u8));
t_75 = ((t_70) | (t_74));
if (t_75) != 0 {
t_76 = r_49.f_1.clone();
t_77 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:subject"), Arc::<str>::from("the subject type and principal field of a segment do not change"));
x_78 = { let mut __t = t_76; let __v = t_77; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_79 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("the subject type and principal field of a segment do not change; remove it and define another"), x_78.clone());
t_80 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_79)) };
r_83 = Tstd_Tuple2_62acca40 { f_0: t_80, f_1: x_78 };
} else {
t_81 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_82 = r_49.f_1.clone();
r_83 = Tstd_Tuple2_62acca40 { f_0: t_81, f_1: t_82 };
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
t_85 = r_84.f_0.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_86 = a0.f_5.clone();
t_87 = a2.f_2.clone();
t_88 = a2.f_5.clone();
x_89 = k_strata_kernel_segments_principal_field_p_ce588556_u(t_86, t_87, t_88);
t_90 = Big::S(0i64);
t_91 = __nm_bofu((((x_89.len() as u64)) as u128));
t_92 = __nm_blt(t_90, t_91);
if (t_92) != 0 {
t_93 = r_84.f_1.clone();
t_94 = t_93;
t_96 = 0u64;
t_97 = (x_89.len() as u64);
'l_L_98: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_96) >= (t_97)) as u8)) != 0 {
break 'l_L_98;
} else {
}
t_95 = x_89[__nm_ix(t_96)].clone();
t_99 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:principal-field"), t_95);
{ let __v = t_99; __nm_push("strata.kernel.segments.define", &mut t_94, __v); }
t_96 = (t_96).wrapping_add(1u64);
}
x_100 = t_94;
t_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_102 = t_101;
t_104 = 0u64;
t_105 = (x_89.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = x_89[__nm_ix(t_104)].clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_103)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_107 = __f0.clone();
t_108 = __nm_cat(&*(v_107), &*(Arc::<str>::from("; ")));
t_109 = __nm_cat(&*(t_108), &*(t_103));
r_110 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_109)) };
}
_ => {
__nm_trap();
}
}
}
t_102 = r_110;
t_104 = (t_104).wrapping_add(1u64);
}
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_112 = Arc::<str>::from("");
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
t_113 = k_strata_kernel_segments_invalid_67836d3b_u(r_112, x_100.clone());
t_114 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_113)) };
r_117 = Tstd_Tuple2_62acca40 { f_0: t_114, f_1: x_100 };
} else {
t_115 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_116 = r_84.f_1.clone();
r_117 = Tstd_Tuple2_62acca40 { f_0: t_115, f_1: t_116 };
}
t_118 = r_117.f_0.clone();
{ let __nm_s = t_118;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_119 = a3.f_1.clone();
t_120 = a2.f_2.clone();
t_121 = a2.f_5.clone();
t_122 = a2.f_3.clone();
t_123 = r_117.f_1.clone();
x_124 = k_strata_kernel_segments_predicate_check_8e73533e_u(a0.clone(), t_119, t_120, t_121, t_122, t_123);
t_125 = x_124.f_0.clone();
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
v_126 = __f0.clone();
t_127 = v_126.f_0.clone();
x_128 = t_127.f_3.clone();
if (x_128) != 0 {
t_129 = a2.f_4.clone();
{ let __nm_s = t_129;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_130 = x_124.f_1.clone();
t_131 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), Arc::<str>::from("no refresh interval"));
x_132 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_133 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a predicate that reads the time declares a refresh interval (SEG-017)"), x_132.clone());
t_134 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_133)) };
r_176 = Tstd_Tuple2_62acca40 { f_0: t_134, f_1: x_132 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_135 = __f0.clone();
t_136 = v_126.f_1.clone();
if (t_136) != 0 {
r_137 = k_strata_kernel_segments_MIN_REFRESH_SECON_3af568fc(0u8);
} else {
r_137 = k_strata_kernel_segments_MIN_FULL_REFRESH__a43febeb(0u8);
}
x_138 = r_137;
t_139 = __nm_bofu(((v_135) as u128));
t_140 = __nm_bofu(((x_138) as u128));
t_141 = __nm_blt(t_139, t_140);
t_142 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_143 = __nm_bofu(((t_142) as u128));
t_144 = __nm_bofu(((v_135) as u128));
t_145 = __nm_blt(t_143, t_144);
t_146 = ((t_141) | (t_145));
if (t_146) != 0 {
t_147 = x_124.f_1.clone();
t_148 = __nm_bofu(((v_135) as u128));
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(" s is outside ")));
t_151 = __nm_bofu(((x_138) as u128));
t_152 = __nm_bdec(t_151);
t_153 = __nm_cat(&*(t_150), &*(t_152));
t_154 = __nm_cat(&*(t_153), &*(Arc::<str>::from(" s to ")));
t_155 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_156 = __nm_bofu(((t_155) as u128));
t_157 = __nm_bdec(t_156);
t_158 = __nm_cat(&*(t_154), &*(t_157));
t_159 = __nm_cat(&*(t_158), &*(Arc::<str>::from(" s")));
t_160 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), t_159);
x_161 = { let mut __t = t_147; let __v = t_160; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_162 = __nm_bofu(((x_138) as u128));
t_163 = __nm_bdec(t_162);
t_164 = __nm_cat(&*(Arc::<str>::from("the refresh interval of this predicate is from ")), &*(t_163));
t_165 = __nm_cat(&*(t_164), &*(Arc::<str>::from(" to ")));
t_166 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_167 = __nm_bofu(((t_166) as u128));
t_168 = __nm_bdec(t_167);
t_169 = __nm_cat(&*(t_165), &*(t_168));
t_170 = __nm_cat(&*(t_169), &*(Arc::<str>::from(" seconds (SEG-017, SEG-1546)")));
t_171 = k_strata_kernel_segments_invalid_67836d3b_u(t_170, x_161.clone());
t_172 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_171)) };
r_175 = Tstd_Tuple2_62acca40 { f_0: t_172, f_1: x_161 };
} else {
t_173 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_174 = x_124.f_1.clone();
r_175 = Tstd_Tuple2_62acca40 { f_0: t_173, f_1: t_174 };
}
r_176 = r_175;
}
_ => {
__nm_trap();
}
}
}
r_187 = r_176;
} else {
t_177 = a2.f_4.clone();
{ let __nm_s = t_177;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_178 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_179 = x_124.f_1.clone();
r_186 = Tstd_Tuple2_62acca40 { f_0: t_178, f_1: t_179 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_180 = __f0.clone();
t_181 = x_124.f_1.clone();
t_182 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), Arc::<str>::from("the predicate does not read the time"));
x_183 = { let mut __t = t_181; let __v = t_182; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_184 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a predicate that does not read the time has no refresh interval (SEG-020)"), x_183.clone());
t_185 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_184)) };
r_186 = Tstd_Tuple2_62acca40 { f_0: t_185, f_1: x_183 };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
}
t_188 = r_187.f_0.clone();
{ let __nm_s = t_188;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_193 = { let __c0 = a2.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_u_l_189(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_194 = k_std_array_filter_2844d08f_u(t_193, a1);
t_195 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_196 = __nm_bofu((((x_194.len() as u64)) as u128));
t_197 = Big::S(1i64);
t_198 = __nm_badd(t_196, t_197);
t_199 = __nm_blt(t_195, t_198);
if (t_199) != 0 {
t_200 = r_187.f_1.clone();
t_201 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_202 = __nm_bdec(t_201);
t_203 = __nm_cat(&*(t_202), &*(Arc::<str>::from(" already")));
t_204 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:segments"), t_203);
x_205 = { let mut __t = t_200; let __v = t_204; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_206 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_207 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_208 = __nm_bdec(t_207);
t_209 = __nm_cat(&*(Arc::<str>::from("a tenant holds at most ")), &*(t_208));
t_210 = __nm_cat(&*(t_209), &*(Arc::<str>::from(" segments (SEG-029)")));
t_211 = k_strata_kernel_intent_DomainError_new_996df661_u(t_206, t_210);
t_212 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_211, x_205.clone());
t_213 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_212)) };
r_216 = Tstd_Tuple2_62acca40 { f_0: t_213, f_1: x_205 };
} else {
t_214 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_215 = r_187.f_1.clone();
r_216 = Tstd_Tuple2_62acca40 { f_0: t_214, f_1: t_215 };
}
t_217 = r_216.f_0.clone();
{ let __nm_s = t_217;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_218 = v_126.f_0.clone();
t_219 = a2.f_2.clone();
t_220 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_218, t_219);
t_221 = k_std_set_elements_f0e6db89(t_220);
t_222 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_223 = r_216.f_1.clone();
t_224 = Tstd_Tuple2_62acca40 { f_0: t_222, f_1: t_223 };
t_225 = t_224;
t_227 = 0u64;
t_228 = (t_221.len() as u64);
'l_L_229: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_227) >= (t_228)) as u8)) != 0 {
break 'l_L_229;
} else {
}
t_226 = t_221[__nm_ix(t_227)].clone();
t_230 = t_225.f_0.clone();
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_238 = { let __c0 = a0.f_5.clone(); let __c1 = t_226.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_u_l_231(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_239 = k_std_array_filter_2844d08f_u(t_238, x_194.clone());
x_240 = __nm_bofu((((t_239.len() as u64)) as u128));
t_241 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_242 = Big::S(1i64);
t_243 = __nm_badd(x_240.clone(), t_242);
t_244 = __nm_blt(t_241, t_243);
if (t_244) != 0 {
t_245 = t_225.f_1.clone();
t_246 = __nm_bdec(x_240);
t_247 = __nm_cat(&*(t_246), &*(Arc::<str>::from(" segments read ")));
t_248 = t_226.f_0.clone();
t_249 = __nm_cat(&*(t_247), &*(t_248));
t_250 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:segments-per-object"), t_249);
x_251 = { let mut __t = t_245; let __v = t_250; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_252 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_253 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_254 = __nm_bdec(t_253);
t_255 = __nm_cat(&*(Arc::<str>::from("at most ")), &*(t_254));
t_256 = __nm_cat(&*(t_255), &*(Arc::<str>::from(" segments read ")));
t_257 = t_226.f_0.clone();
t_258 = __nm_cat(&*(t_256), &*(t_257));
t_259 = __nm_cat(&*(t_258), &*(Arc::<str>::from(" (SEG-029)")));
t_260 = k_strata_kernel_intent_DomainError_new_996df661_u(t_252, t_259);
t_261 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_260, x_251.clone());
t_262 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_261)) };
r_265 = Tstd_Tuple2_62acca40 { f_0: t_262, f_1: x_251 };
} else {
t_263 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_264 = t_225.f_1.clone();
r_265 = Tstd_Tuple2_62acca40 { f_0: t_263, f_1: t_264 };
}
r_267 = r_265;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_266 = __f0.clone();
r_267 = t_225;
}
_ => {
__nm_trap();
}
}
}
t_225 = r_267;
t_227 = (t_227).wrapping_add(1u64);
}
t_268 = t_225.f_0.clone();
{ let __nm_s = t_268;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_269 = v_126.f_1.clone();
t_270 = ((t_269) ^ (1u8));
t_271 = ((x_128) & (t_270));
if (t_271) != 0 {
t_276 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_u_l_272(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_277 = k_std_array_filter_2844d08f_u(t_276, x_194);
x_278 = __nm_bofu((((t_277.len() as u64)) as u128));
t_279 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_280 = Big::S(1i64);
t_281 = __nm_badd(x_278.clone(), t_280);
t_282 = __nm_blt(t_279, t_281);
if (t_282) != 0 {
t_283 = t_225.f_1.clone();
t_284 = __nm_bdec(x_278);
t_285 = __nm_cat(&*(t_284), &*(Arc::<str>::from(" segments refresh in full")));
t_286 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:full-refresh"), t_285);
x_287 = { let mut __t = t_283; let __v = t_286; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_288 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_289 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_290 = __nm_bdec(t_289);
t_291 = __nm_cat(&*(Arc::<str>::from("a tenant holds at most ")), &*(t_290));
t_292 = __nm_cat(&*(t_291), &*(Arc::<str>::from(" time-dependent segments that are not indexable (SEG-1547)")));
t_293 = k_strata_kernel_intent_DomainError_new_996df661_u(t_288, t_292);
t_294 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_293, x_287.clone());
t_295 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_294)) };
r_298 = Tstd_Tuple2_62acca40 { f_0: t_295, f_1: x_287 };
} else {
t_296 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_297 = t_225.f_1.clone();
r_298 = Tstd_Tuple2_62acca40 { f_0: t_296, f_1: t_297 };
}
r_301 = r_298;
} else {
t_299 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_300 = t_225.f_1.clone();
r_301 = Tstd_Tuple2_62acca40 { f_0: t_299, f_1: t_300 };
}
t_302 = r_301.f_0.clone();
{ let __nm_s = t_302;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_303 = r_301.f_1.clone();
t_304 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("segment:bounds"), Arc::<str>::from("within the tenant's bounds"));
x_305 = { let mut __t = t_303; let __v = t_304; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_310 = 1u8;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_306 = __f0.clone();
t_307 = v_306.f_3.clone();
t_308 = a2.f_3.clone();
t_309 = k_strata_types_Expr_eq_d8adcf0d_u(t_307, t_308);
r_310 = ((t_309) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_311 = r_310;
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_315 = 1u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_312 = __f0.clone();
if (x_311) != 0 {
t_313 = v_312.f_4.clone();
r_314 = (t_313).wrapping_add(1u64);
} else {
r_314 = v_312.f_4.clone();
}
r_315 = r_314;
}
_ => {
__nm_trap();
}
}
}
x_316 = r_315;
t_317 = a3.f_1.clone();
{ let __nm_s = t_317;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_319 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_318 = __f0.clone();
r_319 = v_318.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_323 = r_319;
}
__nm_Tstrata_types_Principal::C1 => {
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_321 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_320 = __f0.clone();
r_321 = v_320.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_323 = r_321;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_322 = __f0.clone();
r_323 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_322)) };
}
_ => {
__nm_trap();
}
}
}
x_324 = r_323;
t_325 = a2.f_0.clone();
t_326 = a2.f_2.clone();
t_327 = a2.f_3.clone();
t_328 = v_126.f_1.clone();
t_329 = a2.f_4.clone();
t_330 = a2.f_5.clone();
t_331 = a2.f_6.clone();
t_332 = a0.f_5.clone();
t_333 = t_332.f_0.clone();
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_335 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_334 = __f0.clone();
r_335 = v_334.f_12.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_337 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_336 = __f0.clone();
r_337 = v_336.f_13.clone();
}
_ => {
__nm_trap();
}
}
}
x_338 = Tstrata_kernel_segments_Segment { f_0: t_325, f_1: x_13, f_2: t_326, f_3: t_327, f_4: x_316, f_5: x_128, f_6: t_328, f_7: t_329, f_8: x_324, f_9: t_330, f_10: t_331, f_11: t_333, f_12: r_335, f_13: r_337 };
t_339 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_340 = k_std_map_empty_07528fba();
t_341 = a2.f_0.clone();
{ let __nm_s = x_63;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_344 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_342 = __f0.clone();
t_343 = v_342.f_4.clone();
r_344 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_343)) };
}
_ => {
__nm_trap();
}
}
}
t_345 = k_std_map_insert_7ddb8aa8_u(t_339, t_340, t_341, r_344);
t_346 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_347 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_348 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_349 = { let mut __t = t_348; let __v = x_338.clone(); __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_350 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_351 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_352 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
if (x_311) != 0 {
t_353 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_354 = a2.f_0.clone();
r_355 = { let mut __t = t_353; let __v = t_354; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_355 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}
if (x_311) != 0 {
t_356 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_357 = a2.f_0.clone();
t_358 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_359 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_360 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) };
t_361 = a3.f_3.clone();
t_362 = Tstrata_kernel_segments_Batch { f_0: t_357, f_1: t_358, f_2: x_316, f_3: t_359, f_4: t_360, f_5: 0u64, f_6: t_361 };
t_363 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_362)) };
r_364 = { let mut __t = t_356; let __v = t_363; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_364 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}
t_365 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_366 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_367 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
x_368 = Tstrata_kernel_segments_SegmentWrite { f_0: t_345, f_1: t_346, f_2: t_347, f_3: t_349, f_4: t_350, f_5: t_351, f_6: t_352, f_7: r_355, f_8: r_364, f_9: t_365, f_10: t_366, f_11: t_367 };
t_369 = Tstrata_kernel_segments_Defined { f_0: x_338, f_1: x_368, f_2: x_311, f_3: x_305 };
r_371 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C0(t_369)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_370 = __f0.clone();
r_371 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_370)) };
}
_ => {
__nm_trap();
}
}
}
r_373 = r_371;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_372 = __f0.clone();
r_373 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_372)) };
}
_ => {
__nm_trap();
}
}
}
r_375 = r_373;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_374 = __f0.clone();
r_375 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_374)) };
}
_ => {
__nm_trap();
}
}
}
r_377 = r_375;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_376 = __f0.clone();
r_377 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_376)) };
}
_ => {
__nm_trap();
}
}
}
r_379 = r_377;
}
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
v_378 = __f0.clone();
r_379 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_381 = r_379;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_380 = __f0.clone();
r_381 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_380)) };
}
_ => {
__nm_trap();
}
}
}
r_383 = r_381;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_382 = __f0.clone();
r_383 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_382)) };
}
_ => {
__nm_trap();
}
}
}
r_385 = r_383;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_384 = __f0.clone();
r_385 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_384)) };
}
_ => {
__nm_trap();
}
}
}
r_387 = r_385;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_386 = __f0.clone();
r_387 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_386)) };
}
_ => {
__nm_trap();
}
}
}
r_389 = r_387;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_388 = __f0.clone();
r_389 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_388)) };
}
_ => {
__nm_trap();
}
}
}
r_390 = r_389;
}
return r_390;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_u_l_189(mut cp_191: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_190: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_192: u8 = 0u8;
t_190 = a0.f_0.clone();
t_192 = k_strata_types_SegmentId_eq_70eafeff_u(t_190, cp_191);
return ((t_192) ^ (1u8));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_u_l_231(mut cp_233: Tstrata_types_TenantSchema, mut cp_237: Tstrata_types_ObjectTypeId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_232: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_234: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_235: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_236: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_232 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_234 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_233, a0.clone());
t_235 = a0.f_2.clone();
t_236 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_234, t_235);
return k_std_set_has_8a7a6b7d_u(t_232, t_236, cp_237);
}

pub fn k_strata_kernel_segments_define_33ed1fd6_u_l_272(mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_273: u8 = 0u8;
let mut t_274: u8 = 0u8;
let mut t_275: u8 = 0u8;
t_273 = a0.f_5.clone();
t_274 = a0.f_6.clone();
t_275 = ((t_274) ^ (1u8));
return ((t_273) & (t_275));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_u_l_30(mut cp_32: Tstrata_types_SegmentId, mut cp_36: Arc<str>, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_31: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_37: u8 = 0u8;
t_31 = a0.f_0.clone();
t_33 = k_strata_types_SegmentId_eq_70eafeff_u(t_31, cp_32);
t_34 = ((t_33) ^ (1u8));
t_35 = a0.f_1.clone();
t_37 = k_std_eq_str_3d2bf7a2_u(t_35, cp_36);
return ((t_34) & (t_37));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId, mut a4: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_7: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_14: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_23: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_36: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_50: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_52: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_55: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_58: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_59: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_61: u8 = 0u8;
let mut r_62: u8 = 0u8;
let mut r_63: u8 = 0u8;
let mut t_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut r_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a4.f_2.clone();
t_1 = k_std_map_values_3b09f76e(t_0);
t_2 = a4.f_0.clone();
t_3 = k_std_set_elements_78e553b6(t_2);
t_6 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_7 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_8 = 0u64;
t_9 = (t_3.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_3[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
t_11 = Tstd_Tuple2_8f02d251 { f_0: a2.clone(), f_1: a3 };
t_12 = { let mut __t = t_7; let __v = t_11; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_1.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_1[__nm_ix(t_15)].clone();
t_18 = t_14.f_1.clone();
t_19 = k_std_set_elements_78e553b6(t_18);
t_22 = { let __c0 = t_14.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_u_l_20(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_23 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_24 = 0u64;
t_25 = (t_19.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
{ let __v = (&*(t_22.clone()))(t_19[__nm_ix(t_24)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_23, __v); }
t_24 = (t_24).wrapping_add(1u64);
}
t_13 = k_std_array_concat_b1c4d4b8_u(t_13, t_23);
t_15 = (t_15).wrapping_add(1u64);
}
t_27 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(a4, a2);
t_28 = k_std_set_elements_f0e6db89(t_27);
t_29 = Arc::new(Vec::<Arc<str>>::new());
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_36 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_31.clone())) };
t_37 = k_strata_kernel_rules_holds_power_ba340abd_u(a0.clone(), a1.clone(), t_35, t_36);
t_38 = ((t_37) ^ (1u8));
if (t_38) != 0 {
t_39 = t_31.f_0.clone();
t_40 = __nm_cat(&*(Arc::<str>::from("the definer may not read every record of ")), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(", which the predicate reads (SEG-005)")));
r_42 = { let mut __t = t_30; let __v = t_41; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_42 = t_30;
}
t_30 = r_42;
t_32 = (t_32).wrapping_add(1u64);
}
t_43 = t_30;
t_45 = 0u64;
t_46 = (t_13.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_13[__nm_ix(t_45)].clone();
t_48 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_49 = a0.f_5.clone();
t_50 = t_49.f_1.clone();
t_51 = t_44.f_0.clone();
t_52 = k_std_map_get_72d7be2b_u(t_48, t_50, t_51);
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_63 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_53 = __f0.clone();
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = v_53.f_2.clone();
t_56 = t_44.f_1.clone();
t_57 = k_std_map_get_57f6cd71_u(t_54, t_55, t_56);
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_62 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_6.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_61 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_60 = __f0.clone();
r_61 = 1u8;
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
}
_ => {
__nm_trap();
}
}
}
if (r_63) != 0 {
t_64 = t_44.f_0.clone();
t_65 = t_64.f_0.clone();
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(".")));
t_67 = t_44.f_1.clone();
t_68 = t_67.f_0.clone();
t_69 = __nm_cat(&*(t_66), &*(t_68));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from(" has a read rule, so who may see it depends on the reader; a segment may not name it (SEG-005)")));
r_71 = { let mut __t = t_43; let __v = t_70; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_71 = t_43;
}
t_43 = r_71;
t_45 = (t_45).wrapping_add(1u64);
}
return t_43;
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_l_20(mut cp_21: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_21, f_1: a0 };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_l_4(mut cp_5: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_5, f_1: a0 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_25: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut x_26: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_29: u8 = 0u8;
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut x_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut x_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut r_43: Big = Big::default();
let mut x_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: u8 = 0u8;
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut r_49: Big = Big::default();
let mut x_50: Big = Big::default();
let mut t_51: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_52: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u64 = 0u64;
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: u64 = 0u64;
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u64 = 0u64;
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u64 = 0u64;
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: u64 = 0u64;
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut x_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
x_3 = k_std_unicode_encode_7dd1ca56(t_2);
t_4 = __nm_cat(&*(Arc::<str>::from("strata-segment")), &*(x_3.clone()));
t_5 = a0.f_0.clone();
t_6 = __nm_cat(&*(t_4), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(x_3));
t_8 = a1.f_0.clone();
t_9 = __nm_cat(&*(t_7), &*(t_8));
t_10 = k_std_str_bytes_33c0a508(t_9);
x_11 = k_std_crypto_sha256_49443120(t_10);
t_12 = Big::S(16i64);
t_25 = { let __c0 = x_11; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_26 = k_std_array_tabulate_bd59c5d5_u(t_12, t_25);
t_27 = Arc::new(Vec::<Big>::new());
t_28 = t_27;
t_30 = 0u64;
t_31 = (x_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_26[__nm_ix(t_30)].clone();
t_33 = Big::S(4i64);
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("u8 out of range")));
} else {
}
t_34 = ((__nm_btos(t_33)) as u8);
if ((((t_34) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("shift amount out of range")));
} else {
}
t_35 = (t_29).wrapping_shr((t_34) as u32);
x_36 = __nm_bofu(((t_35) as u128));
t_37 = ((t_29) & (15u8));
x_38 = __nm_bofu(((t_37) as u128));
t_39 = Big::S(10i64);
t_40 = __nm_blt(x_36.clone(), t_39);
if (t_40) != 0 {
t_41 = Big::S(48i64);
r_43 = __nm_badd(x_36, t_41);
} else {
t_42 = Big::S(87i64);
r_43 = __nm_badd(x_36, t_42);
}
x_44 = r_43;
t_45 = Big::S(10i64);
t_46 = __nm_blt(x_38.clone(), t_45);
if (t_46) != 0 {
t_47 = Big::S(48i64);
r_49 = __nm_badd(x_38, t_47);
} else {
t_48 = Big::S(87i64);
r_49 = __nm_badd(x_38, t_48);
}
x_50 = r_49;
t_51 = { let mut __t = t_28; let __v = x_44; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_28 = { let mut __t = t_51; let __v = x_50; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_30 = (t_30).wrapping_add(1u64);
}
x_52 = t_28;
x_53 = k_std_unicode_encode_7dd1ca56(x_52);
t_54 = Big::S(0i64);
t_55 = Big::S(8i64);
t_56 = __nm_bofu(((__nm_sblen(&*(x_53.clone()))) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), t_54.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), t_54.clone()), t_55.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_57 = (((__nm_btos(t_54.clone())) as u64)).wrapping_add(((__nm_btos(t_55.clone())) as u64));
if ((((((__nm_sbound(&*(x_53.clone()), ((__nm_btos(t_54.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_53.clone()), t_57)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_58 = __nm_sslice(&*(x_53.clone()), ((__nm_btos(t_54)) as u64), ((__nm_btos(t_55)) as u64));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from("-")));
t_60 = Big::S(8i64);
t_61 = Big::S(4i64);
t_62 = __nm_bofu(((__nm_sblen(&*(x_53.clone()))) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), Big::S(0i64))) | (((__nm_blt(t_62.clone(), t_60.clone())) | (__nm_blt(__nm_bsub(t_62.clone(), t_60.clone()), t_61.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_63 = (((__nm_btos(t_60.clone())) as u64)).wrapping_add(((__nm_btos(t_61.clone())) as u64));
if ((((((__nm_sbound(&*(x_53.clone()), ((__nm_btos(t_60.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_53.clone()), t_63)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_64 = __nm_sslice(&*(x_53.clone()), ((__nm_btos(t_60)) as u64), ((__nm_btos(t_61)) as u64));
t_65 = __nm_cat(&*(t_59), &*(t_64));
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from("-")));
t_67 = Big::S(12i64);
t_68 = Big::S(4i64);
t_69 = __nm_bofu(((__nm_sblen(&*(x_53.clone()))) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), Big::S(0i64))) | (((__nm_blt(t_69.clone(), t_67.clone())) | (__nm_blt(__nm_bsub(t_69.clone(), t_67.clone()), t_68.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_70 = (((__nm_btos(t_67.clone())) as u64)).wrapping_add(((__nm_btos(t_68.clone())) as u64));
if ((((((__nm_sbound(&*(x_53.clone()), ((__nm_btos(t_67.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_53.clone()), t_70)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_71 = __nm_sslice(&*(x_53.clone()), ((__nm_btos(t_67)) as u64), ((__nm_btos(t_68)) as u64));
t_72 = __nm_cat(&*(t_66), &*(t_71));
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from("-")));
t_74 = Big::S(16i64);
t_75 = Big::S(4i64);
t_76 = __nm_bofu(((__nm_sblen(&*(x_53.clone()))) as u128));
if (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), Big::S(0i64))) | (((__nm_blt(t_76.clone(), t_74.clone())) | (__nm_blt(__nm_bsub(t_76.clone(), t_74.clone()), t_75.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_77 = (((__nm_btos(t_74.clone())) as u64)).wrapping_add(((__nm_btos(t_75.clone())) as u64));
if ((((((__nm_sbound(&*(x_53.clone()), ((__nm_btos(t_74.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_53.clone()), t_77)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_78 = __nm_sslice(&*(x_53.clone()), ((__nm_btos(t_74)) as u64), ((__nm_btos(t_75)) as u64));
t_79 = __nm_cat(&*(t_73), &*(t_78));
t_80 = __nm_cat(&*(t_79), &*(Arc::<str>::from("-")));
t_81 = Big::S(20i64);
t_82 = Big::S(12i64);
t_83 = __nm_bofu(((__nm_sblen(&*(x_53.clone()))) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (((__nm_blt(t_82.clone(), Big::S(0i64))) | (((__nm_blt(t_83.clone(), t_81.clone())) | (__nm_blt(__nm_bsub(t_83.clone(), t_81.clone()), t_82.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_84 = (((__nm_btos(t_81.clone())) as u64)).wrapping_add(((__nm_btos(t_82.clone())) as u64));
if ((((((__nm_sbound(&*(x_53.clone()), ((__nm_btos(t_81.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_53.clone()), t_84)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_85 = __nm_sslice(&*(x_53), ((__nm_btos(t_81)) as u64), ((__nm_btos(t_82)) as u64));
x_86 = __nm_cat(&*(t_80), &*(t_85));
t_87 = Tstrata_types_Uuid { f_0: x_86 };
return Tstrata_types_SegmentId { f_0: t_87 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_13(mut cp_14: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_15: Big = Big::default();
let mut x_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_15 = __nm_bofu((((cp_14.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_15, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_16 = cp_14[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_17 = Big::S(6i64);
t_18 = __nm_beq(a0.clone(), t_17);
if (t_18) != 0 {
t_19 = ((x_16) & (15u8));
r_24 = ((t_19) | (128u8));
} else {
t_20 = Big::S(8i64);
t_21 = __nm_beq(a0, t_20);
if (t_21) != 0 {
t_22 = ((x_16) & (63u8));
r_23 = ((t_22) | (128u8));
} else {
r_23 = x_16;
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_segments_erase_1b633f24_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_PrincipalId, mut a4: Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744 {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut x_4: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>);
let mut x_9: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>);
let mut t_16: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut x_20: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_33: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>);
let mut t_34: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut x_38: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_42: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>);
let mut t_43: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut x_47: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_48: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_58: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_59: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
t_3 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_erase_1b633f24_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
x_4 = k_std_array_filter_3cda37ee_u(t_3, a0);
t_8 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> u8 { k_strata_kernel_segments_erase_1b633f24_u_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>) };
x_9 = k_std_array_filter_d2b0d7f3_u(t_8, a1);
t_15 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { k_strata_kernel_segments_erase_1b633f24_u_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>) };
t_16 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_17 = 0u64;
t_18 = (x_4.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
{ let __v = (&*(t_15.clone()))(x_4[__nm_ix(t_17)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_16, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
x_20 = t_16;
t_33 = { let __c0 = a4; let __c1 = a3; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { k_strata_kernel_segments_erase_1b633f24_u_l_21(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>) };
t_34 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_35 = 0u64;
t_36 = (x_4.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
{ let __v = (&*(t_33.clone()))(x_4[__nm_ix(t_35)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_34, __v); }
t_35 = (t_35).wrapping_add(1u64);
}
x_38 = t_34;
t_42 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { k_strata_kernel_segments_erase_1b633f24_u_l_39(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>) };
t_43 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_44 = 0u64;
t_45 = (x_9.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
{ let __v = (&*(t_42.clone()))(x_9[__nm_ix(t_44)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_43, __v); }
t_44 = (t_44).wrapping_add(1u64);
}
x_47 = t_43;
t_48 = k_std_map_empty_07528fba();
t_49 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_50 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_51 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_52 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_53 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_54 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_55 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_56 = { let mut __t = t_55; let __v = a2; __nm_push("strata.kernel.segments.erase", &mut __t, __v); __t };
t_57 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_58 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_59 = Tstrata_kernel_segments_SegmentWrite { f_0: t_48, f_1: t_49, f_2: t_50, f_3: t_51, f_4: t_52, f_5: x_20, f_6: x_47, f_7: t_53, f_8: t_54, f_9: t_56, f_10: t_57, f_11: t_58 };
return Tstd_Tuple2_13c9c744 { f_0: t_59, f_1: x_38 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_u_l_0(mut cp_2: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_1 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_1, cp_2);
}

pub fn k_strata_kernel_segments_erase_1b633f24_u_l_10(mut cp_12: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange {
let mut t_11: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_13: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_14: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
t_11 = a0.f_0.clone();
t_13 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(a0)) };
t_14 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
return Tstrata_kernel_segments_MembershipChange { f_0: t_11, f_1: cp_12, f_2: t_13, f_3: t_14 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_u_l_21(mut cp_22: Tstrata_kernel_segments_Occasion, mut cp_24: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent {
let mut t_23: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_25: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_26: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: Big = Big::default();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
t_23 = a0.f_0.clone();
t_25 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_26 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C3) };
t_27 = a0.f_2.clone();
t_28 = cp_22.f_2.clone();
t_29 = cp_22.f_1.clone();
t_30 = Big::S(1i64);
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_30.clone())))) != 0 {
__nm_fail("strata.kernel.segments.erase", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_31 = ((__nm_btos(t_30)) as u64);
t_32 = (t_29).wrapping_add(t_31);
return Tstrata_types_SegmentMembershipEvent { f_0: t_23, f_1: cp_24, f_2: t_25, f_3: t_26, f_4: t_27, f_5: t_28, f_6: t_32 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_u_l_39(mut cp_41: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange {
let mut t_40: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_40 = a0.f_0.clone();
return Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_40, cp_41)) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_u_l_5(mut cp_7: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> u8 {
let mut t_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_6 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_6, cp_7);
}

pub fn k_strata_kernel_segments_evaluate_4531040b_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_State, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_PrincipalId, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_7: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_14: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_22: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_23: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_24: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_25: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_36: u8 = 0u8;
let mut v_37: i64 = 0i64;
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut v_39: i64 = 0i64;
let mut v_40: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_41: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_43: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut v_44: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_52: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_63: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_64: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_74: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_75: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_77: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut r_78: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut r_79: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_1, Arc::<str>::from("no such tenant"));
r_79 = Tstrata_types_Result_472c5b80 { v: Arc::new(__nm_Tstrata_types_Result_472c5b80::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_5 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_6 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_7 = k_std_map_empty_a5915e25();
t_8 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a3.clone())) };
t_9 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a3.clone())) };
t_10 = k_strata_kernel_rules_roles_of_b70b3808_u(v_3.clone(), t_9);
t_11 = a1.f_2.clone();
t_12 = Tstrata_kernel_rules_Lookup { f_0: v_3.clone(), f_1: t_11 };
t_13 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_12)) };
x_14 = Tstrata_kernel_expr_Env { f_0: t_4, f_1: t_5, f_2: t_6, f_3: t_7, f_4: a4, f_5: t_8, f_6: t_10, f_7: t_13 };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_15, x_14.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_17 = __f0.clone();
t_18 = a0.f_5.clone();
t_19 = a0.f_6.clone();
t_20 = ((t_18) & (t_19));
if (t_20) != 0 {
t_21 = a0.f_3.clone();
r_22 = k_strata_kernel_segments_next_wake_42d6cef9_u(t_21, x_14);
} else {
r_22 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
t_23 = v_3.f_5.clone();
t_24 = k_strata_kernel_segments_reads_of_21f88d02_u(t_23, a0);
t_25 = t_24.f_2.clone();
t_26 = k_std_map_keys_d1fff4b8(t_25);
t_27 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
t_28 = a2.f_0.clone();
t_29 = { let mut __t = t_27; let __v = t_28; __nm_push("strata.kernel.segments.evaluate", &mut __t, __v); __t };
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_26.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.segments.evaluate");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_26[__nm_ix(t_32)].clone();
t_35 = k_strata_kernel_state_Record_get_4ef205d7_u(a2.clone(), t_31);
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_42 = t_30;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_36 = __f0.clone();
r_42 = t_30;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_37 = __f0.clone();
r_42 = t_30;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_38 = __f0.clone();
r_42 = t_30;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_39 = __f0.clone();
r_42 = t_30;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_40 = __f0.clone();
r_42 = { let mut __t = t_30; let __v = v_40; __nm_push("strata.kernel.segments.evaluate", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_41 = __f0.clone();
r_42 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_42;
t_32 = (t_32).wrapping_add(1u64);
}
t_43 = Tstrata_kernel_segments_Evaluation { f_0: v_17, f_1: r_22, f_2: t_30 };
r_78 = Tstrata_types_Result_472c5b80 { v: Arc::new(__nm_Tstrata_types_Result_472c5b80::C0(t_43)) };
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_44 = __f0.clone();
t_45 = a0.f_3.clone();
t_46 = k_strata_kernel_expr_missing_d44c9965_u(t_45, x_14);
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_48 = a0.f_1.clone();
t_49 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" (")));
t_51 = a0.f_0.clone();
t_52 = t_51.f_0.clone();
t_53 = t_52.f_0.clone();
t_54 = __nm_cat(&*(t_50), &*(t_53));
t_55 = __nm_cat(&*(t_54), &*(Arc::<str>::from("), person ")));
t_56 = a3.f_0.clone();
t_57 = __nm_cat(&*(t_55), &*(t_56));
t_58 = __nm_cat(&*(t_57), &*(Arc::<str>::from(": ")));
t_59 = v_44.f_0.clone();
t_60 = __nm_cat(&*(t_58), &*(t_59));
t_61 = k_strata_kernel_intent_DomainError_new_996df661_u(t_47, t_60);
t_62 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_63 = a0.f_0.clone();
t_64 = t_63.f_0.clone();
t_65 = t_64.f_0.clone();
t_66 = __nm_cat(&*(Arc::<str>::from("segment:evaluate:")), &*(t_65));
t_67 = a3.f_0.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("person ")), &*(t_67));
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(": ")));
t_70 = v_44.f_0.clone();
t_71 = __nm_cat(&*(t_69), &*(t_70));
t_72 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_66, t_71);
t_73 = { let mut __t = t_62; let __v = t_72; __nm_push("strata.kernel.segments.evaluate", &mut __t, __v); __t };
t_74 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_61, t_73);
r_77 = Tstrata_types_Result_472c5b80 { v: Arc::new(__nm_Tstrata_types_Result_472c5b80::C1(t_74)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_rules_insufficient_f1fa08ec(v_75);
r_77 = Tstrata_types_Result_472c5b80 { v: Arc::new(__nm_Tstrata_types_Result_472c5b80::C1(t_76)) };
}
_ => {
__nm_trap();
}
}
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
_ => {
__nm_trap();
}
}
}
return r_79;
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey, mut a2: Tstrata_types_SegmentDecl, mut a3: Tstd_Option_e67dac91, mut a4: u8) -> Tstrata_types_Result_c4b92de2 {
let mut t_0: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_5: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut x_6: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_11: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_12: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut v_13: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
t_0 = a2.f_2.clone();
t_1 = t_0.f_0.clone();
t_2 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_5 = k_strata_kernel_model_FieldId_new_e8fb91f0(Arc::<str>::from("principal"));
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(v_4)) };
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(a0, a1);
t_9 = a2.f_0.clone();
t_10 = a2.f_1.clone();
t_11 = a2.f_3.clone();
t_12 = Tstrata_kernel_segments_Definition { f_0: t_8, f_1: t_9, f_2: t_10, f_3: v_3, f_4: t_11, f_5: v_7, f_6: a4 };
r_15 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(t_12)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_13);
r_15 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_segments_indexable_a5e848cd(mut a0: Tstrata_types_Expr) -> u8 {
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
let mut t_10: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_13: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut v_57: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut v_66: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_73: u8 = 0u8;
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.segments.indexable");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_73 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
tcp_a0 = v_8;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_indexable_a5e848cd(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_73 = k_std_array_all_67116d46_u(t_10, v_9);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_indexable_a5e848cd(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_73 = k_std_array_all_67116d46_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
t_16 = k_strata_kernel_segments_affine_73531a67(v_14.clone());
t_17 = k_strata_kernel_segments_reads_now_fa44504a(v_15.clone());
t_18 = ((t_17) ^ (1u8));
t_19 = ((t_16) & (t_18));
t_20 = k_strata_kernel_segments_affine_73531a67(v_15.clone());
t_21 = k_strata_kernel_segments_reads_now_fa44504a(v_14.clone());
t_22 = ((t_21) ^ (1u8));
t_23 = ((t_20) & (t_22));
t_24 = ((t_19) | (t_23));
t_25 = k_strata_kernel_segments_indexable_a5e848cd(v_14);
t_26 = k_strata_kernel_segments_indexable_a5e848cd(v_15);
t_27 = ((t_25) & (t_26));
r_73 = ((t_24) | (t_27));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
t_30 = k_strata_kernel_segments_indexable_a5e848cd(v_28);
t_31 = k_strata_kernel_segments_indexable_a5e848cd(v_29);
r_73 = ((t_30) & (t_31));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_32 = __f0.clone();
tcp_a0 = v_32;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_33 = __f0.clone();
tcp_a0 = v_33;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_34 = __f0.clone();
tcp_a0 = v_34;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
t_37 = k_strata_kernel_segments_indexable_a5e848cd(v_35);
t_38 = k_strata_kernel_segments_indexable_a5e848cd(v_36);
r_73 = ((t_37) & (t_38));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
t_41 = k_strata_kernel_segments_indexable_a5e848cd(v_39);
t_42 = k_strata_kernel_segments_indexable_a5e848cd(v_40);
r_73 = ((t_41) & (t_42));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_43 = __f0.clone();
tcp_a0 = v_43;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_44 = __f0.clone();
tcp_a0 = v_44;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_45 = __f0.clone();
tcp_a0 = v_45;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
v_49 = __f3.clone();
r_73 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
t_53 = k_strata_kernel_segments_indexable_a5e848cd(v_50);
t_54 = k_strata_kernel_segments_indexable_a5e848cd(v_51);
t_55 = k_strata_kernel_segments_indexable_a5e848cd(v_52);
t_56 = ((t_54) & (t_55));
r_73 = ((t_53) & (t_56));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
t_60 = k_strata_kernel_segments_indexable_a5e848cd(v_58);
t_61 = k_strata_kernel_segments_indexable_a5e848cd(v_59);
r_73 = ((t_60) & (t_61));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
t_64 = k_strata_kernel_segments_indexable_a5e848cd(v_62);
t_65 = k_strata_kernel_segments_indexable_a5e848cd(v_63);
r_73 = ((t_64) & (t_65));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
tcp_a0 = v_67;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
t_70 = k_strata_kernel_segments_indexable_a5e848cd(v_68);
t_71 = k_strata_kernel_segments_indexable_a5e848cd(v_69);
r_73 = ((t_70) & (t_71));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_72 = __f0.clone();
tcp_a0 = v_72;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_73;
}
}

pub fn k_strata_kernel_segments_invalid_67836d3b_u(mut a0: Arc<str>, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_1 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, a0);
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_1, a1);
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut v_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_10: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_24: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_25: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut v_29: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_30: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_31: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_36: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_37: u8 = 0u8;
let mut r_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_39: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_43: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
t_0 = a2.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_2.clone();
t_3 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a1, t_2, v_1);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_4 = __f0.clone();
{ let __nm_s = v_4;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_13 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_7 = a0.f_9.clone();
t_8 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_5.clone(), t_7);
t_9 = a2.f_1.clone();
t_10 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_9)) };
t_11 = k_std_Option_eq_07407058_u(t_6, t_8, t_10);
if (t_11) != 0 {
r_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_5)) };
} else {
r_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_15 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_13)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_15;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_16 = a0.f_2.clone();
t_17 = a0.f_9.clone();
t_18 = a2.f_1.clone();
t_19 = t_18.f_0.clone();
t_20 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_19)) };
t_21 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a1, t_16, t_17, t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_22 = __f0.clone();
t_23 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_24 = t_23;
t_26 = 0u64;
t_27 = (v_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.segments.locate");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = v_22[__nm_ix(t_26)].clone();
{ let __nm_s = t_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_30 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_25)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_29 = __f0.clone();
r_30 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_30;
t_26 = (t_26).wrapping_add(1u64);
}
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_39 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_31 = __f0.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_33 = a0.f_9.clone();
t_34 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_31.clone(), t_33);
t_35 = a2.f_1.clone();
t_36 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_35)) };
t_37 = k_std_Option_eq_07407058_u(t_32, t_34, t_36);
if (t_37) != 0 {
r_38 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_31)) };
} else {
r_38 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
r_39 = r_38;
}
_ => {
__nm_trap();
}
}
}
r_41 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_39)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
t_42 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
r_43 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_42)) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_2: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_3: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_16: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_17: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_18: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_19: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_20: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_21: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_27: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_31: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_33: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_52: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
t_0 = k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(0u8);
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
x_2 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(a0.clone(), a1.clone(), t_0, t_1);
t_3 = x_2.f_0.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_segments_suspended_c659b527_u(a0.clone(), a2.clone());
if (t_5) != 0 {
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_7 = a2.f_1.clone();
t_8 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(" is suspended: its definer may no longer read what it names (D-5028)")));
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_9);
t_11 = x_2.f_1.clone();
t_12 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:suspended"), Arc::<str>::from("the definer may no longer define this segment"));
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_14 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_10, t_13);
r_52 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_14)) };
} else {
t_15 = a0.f_5.clone();
x_16 = k_strata_kernel_segments_reads_of_21f88d02_u(t_15, a2.clone());
t_17 = x_16.f_2.clone();
t_18 = k_std_map_values_3b09f76e(t_17);
t_19 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.segments.may_read_members");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_18[__nm_ix(t_22)].clone();
{ let __nm_s = t_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_25 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_26 = t_21.f_0.clone();
t_27 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_26)) };
t_28 = k_strata_kernel_rules_holds_power_ba340abd_u(a0.clone(), a1.clone(), t_25, t_27);
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
t_30 = t_21.f_0.clone();
r_31 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_30)) };
} else {
r_31 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
r_33 = r_31;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_32 = __f0.clone();
r_33 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_33;
t_22 = (t_22).wrapping_add(1u64);
}
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_34 = x_2.f_1.clone();
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("segment:read"), Arc::<str>::from("may read the members"));
t_36 = { let mut __t = t_34; let __v = t_35; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
r_51 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_36)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_37 = __f0.clone();
x_38 = v_37.f_0.clone();
t_39 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_40 = a2.f_1.clone();
t_41 = __nm_cat(&*(Arc::<str>::from("the members of ")), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(" show what its predicate reads of ")));
t_43 = __nm_cat(&*(t_42), &*(x_38.clone()));
t_44 = __nm_cat(&*(t_43), &*(Arc::<str>::from(", which the reader may not read in full")));
t_45 = k_strata_kernel_intent_DomainError_new_996df661_u(t_39, t_44);
t_46 = x_2.f_1.clone();
t_47 = __nm_cat(&*(Arc::<str>::from("may not read every record of ")), &*(x_38));
t_48 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:reach"), t_47);
t_49 = { let mut __t = t_46; let __v = t_48; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_50 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_45, t_49);
r_51 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_51;
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_53 = __f0.clone();
r_54 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
return r_54;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_types_Record, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_4: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_5: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut r_30: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1, a3, a4);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_1 = __f0.clone();
if (v_1) != 0 {
t_2 = a0.f_0.clone();
t_3 = t_2.f_5.clone();
x_4 = k_strata_kernel_segments_reads_of_21f88d02_u(t_3, a2.clone());
t_5 = x_4.f_0.clone();
t_6 = k_std_set_elements_78e553b6(t_5);
t_7 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_8 = a2.f_9.clone();
t_9 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.segments.member_visible", &mut __t, __v); __t };
x_10 = k_std_array_concat_02eb6597_u(t_6, t_9);
t_27 = { let __c0 = t_2.f_5.clone(); let __c1 = a2.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_member_visible_1e130fae_u_l_11(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_28 = k_std_array_any_5fb98682_u(t_27, x_10);
t_29 = ((t_28) ^ (1u8));
r_30 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_29)) };
} else {
r_30 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_u_l_11(mut cp_12: Tstrata_types_TenantSchema, mut cp_15: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_13: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_16: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_20: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_21: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
t_13 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = cp_12.f_1.clone();
t_16 = k_std_map_get_72d7be2b_u(t_13, t_14, cp_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = v_17.f_2.clone();
t_20 = k_std_map_get_57f6cd71_u(t_18, t_19, a0);
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_21 = __f0.clone();
t_22 = v_21.f_6.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_24 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_23 = __f0.clone();
r_24 = 1u8;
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
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

pub fn k_strata_kernel_segments_members_page_2520b934_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a4: Big, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut x_14: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_17: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_18: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut v_22: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_26: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_27: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_29: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_31: u8 = 0u8;
let mut t_32: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_33: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: Tstrata_types_SegmentMember = Tstrata_types_SegmentMember::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut r_37: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_38: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_39: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut r_40: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_43: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_44: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut x_45: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_53: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_54: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_55: Tstd_Tuple2_99b49fcc = Tstd_Tuple2_99b49fcc::__nm_zero();
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_59: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut r_60: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_1, Arc::<str>::from("no such tenant"));
r_60 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_3.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_5 = __f0.clone();
t_6 = Big::S(1i64);
x_7 = k_std_int_max_e3d80f03_u(a4, t_6);
t_8 = a0.f_2.clone();
x_9 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: t_8 };
t_10 = __nm_bofu((((a3.len() as u64)) as u128));
x_11 = k_std_int_min_dc475d91_u(x_7.clone(), t_10);
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(x_11.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_12.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_12.clone()), x_11.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_14 = __nm_arr_slice("strata.kernel.segments.members_page", a3.clone(), ((__nm_btos(t_12)) as u64), ((__nm_btos(x_11)) as u64));
t_15 = Arc::new(Vec::<Tstrata_types_SegmentMember>::new());
t_16 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_15)) };
t_17 = t_16;
t_19 = 0u64;
t_20 = (x_14.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.members_page");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_14[__nm_ix(t_19)].clone();
{ let __nm_s = t_17.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_22 = __f0.clone();
t_23 = a2.f_0.clone();
t_24 = t_18.f_1.clone();
t_25 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_26 = Tstrata_kernel_segments_Target { f_0: t_23, f_1: t_24, f_2: t_25 };
t_27 = k_strata_kernel_segments_locate_b6f1ef24_u(a2.clone(), x_9.clone(), x_26);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_28 = __f0.clone();
{ let __nm_s = v_28;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_40 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_22)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_29 = __f0.clone();
t_30 = k_strata_kernel_segments_member_visible_1e130fae_u(x_9.clone(), a1.clone(), a2.clone(), v_29, a5.clone());
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_31 = __f0.clone();
if (v_31) != 0 {
t_32 = t_18.f_1.clone();
t_33 = t_18.f_3.clone();
t_34 = t_18.f_2.clone();
t_35 = Tstrata_types_SegmentMember { f_0: t_32, f_1: t_33, f_2: t_34 };
t_36 = { let mut __t = v_22; let __v = t_35; __nm_push("strata.kernel.segments.members_page", &mut __t, __v); __t };
r_37 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_36)) };
} else {
r_37 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_22)) };
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_38 = __f0.clone();
r_39 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_38)) };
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
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_41 = __f0.clone();
r_42 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_43 = __f0.clone();
r_44 = t_17;
}
_ => {
__nm_trap();
}
}
}
t_17 = r_44;
t_19 = (t_19).wrapping_add(1u64);
}
x_45 = t_17;
{ let __nm_s = x_45;
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_46 = __f0.clone();
t_47 = __nm_bofu((((a3.len() as u64)) as u128));
t_48 = __nm_blt(x_7.clone(), t_47);
if (t_48) != 0 {
t_49 = Big::S(1i64);
t_50 = __nm_bsub(x_7, t_49);
t_51 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (__nm_ble(t_51, t_50.clone())))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_52 = a3[__nm_ix(((__nm_btos(t_50)) as u64))].clone();
t_53 = t_52.f_1.clone();
r_54 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_53)) };
} else {
r_54 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
t_55 = Tstd_Tuple2_99b49fcc { f_0: v_46, f_1: r_54 };
r_57 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C0(t_55)) };
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_56 = __f0.clone();
r_57 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_58 = __f0.clone();
r_59 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_58)) };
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
return r_60;
}

pub fn k_strata_kernel_segments_my_segments_b2816875_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_Principal, mut a2: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1 {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut t_13: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_16: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_26: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut x_32: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_33: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_36: Tstrata_types_SegmentSummary = Tstrata_types_SegmentSummary::__nm_zero();
let mut r_37: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut r_38: Tstrata_types_Result_62aa3ec1 = Tstrata_types_Result_62aa3ec1::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_1 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(" is held by signed-in persons")));
t_3 = k_strata_kernel_intent_DomainError_new_996df661_u(t_0, t_2);
r_38 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_3)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_5 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(" is held by signed-in persons")));
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_4, t_6);
r_38 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_8 = __f0.clone();
t_12 = { let __c0 = v_8; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_my_segments_b2816875_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_13 = k_std_array_filter_3cda37ee_u(t_12, a2);
t_14 = Arc::new(Vec::<Tstrata_types_SegmentSummary>::new());
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.my_segments");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
t_25 = { let __c0 = t_16.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_my_segments_b2816875_u_l_20(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_26 = k_std_array_filter_2844d08f_u(t_25, a0.clone());
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((x_26.len() as u64)) as u128));
t_29 = __nm_blt(t_27, t_28);
if (t_29) != 0 {
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((x_26.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.segments.my_segments", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_32 = x_26[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = x_32.f_0.clone();
t_34 = x_32.f_1.clone();
t_35 = t_16.f_3.clone();
t_36 = Tstrata_types_SegmentSummary { f_0: t_33, f_1: t_34, f_2: t_35 };
r_37 = { let mut __t = t_15; let __v = t_36; __nm_push("strata.kernel.segments.my_segments", &mut __t, __v); __t };
} else {
r_37 = t_15;
}
t_15 = r_37;
t_17 = (t_17).wrapping_add(1u64);
}
r_38 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C0(t_15)) };
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_segments_my_segments_b2816875_u_l_20(mut cp_22: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
t_21 = a0.f_0.clone();
t_23 = k_strata_types_SegmentId_eq_70eafeff_u(t_21, cp_22);
t_24 = a0.f_10.clone();
return ((t_23) & (t_24));
}

pub fn k_strata_kernel_segments_my_segments_b2816875_u_l_9(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_10 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_10, cp_11);
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_3: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_11: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_12: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_18: u8 = 0u8;
let mut r_19: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_20: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_21: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_22: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_23: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut v_24: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_26: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_27: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_30: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_31: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_32: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_33: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_34: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_35: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_36: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_37: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_43: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_44: u8 = 0u8;
let mut v_45: i64 = 0i64;
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: i64 = 0i64;
let mut v_48: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_49: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_51: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_56: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_57: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_58: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_59: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_60: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_61: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_62: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_64: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_66: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_67: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_70: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_71: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_74: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_75: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_76: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_77: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_78: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_79: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_80: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_81: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut t_85: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_87: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_88: u8 = 0u8;
let mut v_89: i64 = 0i64;
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: i64 = 0i64;
let mut v_92: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_93: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_100: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_101: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_102: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_103: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_104: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_105: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_106: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_108: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_109: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_110: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_111: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_111 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a1.f_2.clone();
x_3 = Tstrata_kernel_rules_Lookup { f_0: v_1.clone(), f_1: t_2 };
t_4 = k_std_set_empty_e303dcfe();
t_5 = t_4;
t_7 = 0u64;
t_8 = (a2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a2[__nm_ix(t_7)].clone();
t_10 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_11 = t_10;
t_13 = 0u64;
t_14 = (a0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = a0[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_16 = t_12.f_0.clone();
t_17 = t_6.f_0.clone();
t_18 = k_strata_types_SegmentId_eq_70eafeff_u(t_16, t_17);
if (t_18) != 0 {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_12)) };
} else {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_21 = r_19;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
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
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_110 = t_5;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_22 = __f0.clone();
t_23 = t_6.f_2.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_24 = __f0.clone();
t_25 = v_22.f_2.clone();
x_26 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_25, v_24)) };
t_27 = a1.f_2.clone();
t_28 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_27, x_26.clone());
if (t_28) != 0 {
t_29 = k_strata_kernel_segments_locate_b6f1ef24_u(v_22.clone(), x_3.clone(), t_6);
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_30 = __f0.clone();
{ let __nm_s = v_30;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_60 = t_5;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_1.f_5.clone();
x_33 = k_strata_kernel_segments_reads_of_21f88d02_u(t_32, v_22);
t_34 = x_33.f_2.clone();
t_35 = k_std_map_entries_72674ccf(t_34);
t_36 = t_5;
t_38 = 0u64;
t_39 = (t_35.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_35[__nm_ix(t_38)].clone();
t_41 = t_37.f_1.clone();
t_42 = t_37.f_0.clone();
x_43 = k_strata_kernel_state_Record_get_4ef205d7_u(v_31.clone(), t_42);
{ let __nm_s = x_43;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_59 = t_36;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_44 = __f0.clone();
r_59 = t_36;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_45 = __f0.clone();
r_59 = t_36;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_46 = __f0.clone();
r_59 = t_36;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_47 = __f0.clone();
r_59 = t_36;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_48 = __f0.clone();
t_49 = a1.f_2.clone();
t_50 = t_41.f_0.clone();
t_51 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_50, v_48.clone())) };
t_52 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_49, t_51);
t_53 = ((t_52) ^ (1u8));
if (t_53) != 0 {
t_54 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_55 = t_41.f_0.clone();
t_56 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_55, v_48)) };
r_57 = k_std_set_insert_cc1161f9_u(t_54, t_36, t_56);
} else {
r_57 = t_36;
}
r_59 = r_57;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_58 = __f0.clone();
r_59 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_59;
t_38 = (t_38).wrapping_add(1u64);
}
r_60 = t_36;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_60;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_61 = __f0.clone();
r_62 = t_5;
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
} else {
t_63 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_64 = k_std_set_insert_cc1161f9_u(t_63, t_5, x_26);
}
r_109 = r_64;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_65 = v_22.f_2.clone();
t_66 = v_22.f_9.clone();
t_67 = t_6.f_1.clone();
t_68 = t_67.f_0.clone();
t_69 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_68)) };
x_70 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_65, t_66, t_69)) };
t_71 = a1.f_2.clone();
t_72 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_71, x_70.clone());
if (t_72) != 0 {
t_73 = k_strata_kernel_segments_locate_b6f1ef24_u(v_22.clone(), x_3.clone(), t_6);
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_74 = __f0.clone();
{ let __nm_s = v_74;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_104 = t_5;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_75 = __f0.clone();
t_76 = v_1.f_5.clone();
x_77 = k_strata_kernel_segments_reads_of_21f88d02_u(t_76, v_22);
t_78 = x_77.f_2.clone();
t_79 = k_std_map_entries_72674ccf(t_78);
t_80 = t_5;
t_82 = 0u64;
t_83 = (t_79.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = t_79[__nm_ix(t_82)].clone();
t_85 = t_81.f_1.clone();
t_86 = t_81.f_0.clone();
x_87 = k_strata_kernel_state_Record_get_4ef205d7_u(v_75.clone(), t_86);
{ let __nm_s = x_87;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_103 = t_80;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_88 = __f0.clone();
r_103 = t_80;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_89 = __f0.clone();
r_103 = t_80;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_90 = __f0.clone();
r_103 = t_80;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_91 = __f0.clone();
r_103 = t_80;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_92 = __f0.clone();
t_93 = a1.f_2.clone();
t_94 = t_85.f_0.clone();
t_95 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_94, v_92.clone())) };
t_96 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_93, t_95);
t_97 = ((t_96) ^ (1u8));
if (t_97) != 0 {
t_98 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_99 = t_85.f_0.clone();
t_100 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_99, v_92)) };
r_101 = k_std_set_insert_cc1161f9_u(t_98, t_80, t_100);
} else {
r_101 = t_80;
}
r_103 = r_101;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_102 = __f0.clone();
r_103 = t_80;
}
_ => {
__nm_trap();
}
}
}
t_80 = r_103;
t_82 = (t_82).wrapping_add(1u64);
}
r_104 = t_80;
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_105 = __f0.clone();
r_106 = t_5;
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
} else {
t_107 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_108 = k_std_set_insert_cc1161f9_u(t_107, t_5, x_70);
}
r_109 = r_108;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_109 = t_5;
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
t_5 = r_110;
t_7 = (t_7).wrapping_add(1u64);
}
r_111 = k_std_set_elements_51b64cf8(t_5);
}
_ => {
__nm_trap();
}
}
}
return r_111;
}

pub fn k_strata_kernel_segments_next_wake_42d6cef9_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_4: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_5: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_8: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_9: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_12: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_13: i64 = 0i64;
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_18: i64 = 0i64;
let mut t_19: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_20: u8 = 0u8;
let mut v_21: i64 = 0i64;
let mut t_22: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_23: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_24: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_25: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_26: i64 = 0i64;
let mut t_27: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_28: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = a1.f_2.clone();
t_3 = a1.f_3.clone();
t_4 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_5 = a1.f_5.clone();
t_6 = a1.f_6.clone();
t_7 = a1.f_7.clone();
x_8 = Tstrata_kernel_expr_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7 };
t_9 = Arc::new(Vec::<i64>::new());
x_10 = k_strata_kernel_segments_thresholds_c8a32382_u(a0, a1.clone(), x_8, t_9);
t_11 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
t_12 = t_11;
t_14 = 0u64;
t_15 = (x_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.segments.next_wake");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = x_10[__nm_ix(t_14)].clone();
t_17 = a1.f_4.clone();
t_18 = t_17.f_0.clone();
t_19 = k_std_cmp_i64_bee64939_u(t_13, t_18);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_20 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_20) != 0 {
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_24 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_13)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_21 = __f0.clone();
t_22 = k_std_cmp_i64_bee64939_u(t_13, v_21);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_23 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_13)) };
}
__nm_Tstd_Ordering::C1 => {
r_23 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_21)) };
}
__nm_Tstd_Ordering::C2 => {
r_23 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_21)) };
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
r_25 = t_12;
}
t_12 = r_25;
t_14 = (t_14).wrapping_add(1u64);
}
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_28 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_26 = __f0.clone();
t_27 = Tstrata_types_Timestamp { f_0: v_26 };
r_28 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_27)) };
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_segments_number_386e5750(mut a0: Tstrata_types_Value) -> Tstd_Option_960e8fd3 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_1)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_3)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0.clone();
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_segments_overlay_e74f38f0_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut v_3: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_4: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_7: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_8: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_14: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_15: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_20: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_21: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_22: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_23: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_26: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_27: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_29: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_32: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_33: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_34: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_39: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_40: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_41: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_42: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_45: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_46: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_47: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut x_48: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_50: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_53: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_54: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_55: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_56: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_57: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_58: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_59: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut v_60: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_61: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_62: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut r_63: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_63 = a0;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_2.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_4 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_3 = __f0.clone();
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = Tstd_Tuple2_dcc56c7f { f_0: v_1, f_1: x_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.overlay");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a1[__nm_ix(t_9)].clone();
t_12 = t_8.f_1.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_13 = t_8.f_0.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_14 = t_7.f_0.clone();
t_15 = t_7.f_1.clone();
r_34 = Tstd_Tuple2_dcc56c7f { f_0: t_14, f_1: t_15 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_16 = __f0.clone();
x_17 = v_16.f_1.clone();
x_18 = v_16.f_0.clone();
t_19 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_20 = t_7.f_1.clone();
t_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_17.clone(), x_18.clone())) };
x_22 = k_std_set_insert_cc1161f9_u(t_19, t_20, t_21);
t_23 = t_7.f_0.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_25 = t_23.f_7.clone();
t_26 = k_std_map_get_c0f25c9a_u(t_24, t_25, x_17.clone());
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_32 = t_23.f_7.clone();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_29 = t_23.f_7.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_31 = k_std_map_remove_de2b604d_u(t_30, v_27, x_18);
r_32 = k_std_map_insert_f262bfb6_u(t_28, t_29, x_17, t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = Tstrata_types_TenantState { f_7: r_32, ..t_23 };
r_34 = Tstd_Tuple2_dcc56c7f { f_0: x_33, f_1: x_22 };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_34;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0.clone();
x_36 = v_35.f_1.clone();
x_37 = v_35.f_0.clone();
t_38 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_39 = t_7.f_1.clone();
t_40 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_36.clone(), x_37.clone())) };
x_41 = k_std_set_insert_cc1161f9_u(t_38, t_39, t_40);
t_42 = t_7.f_0.clone();
t_43 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_44 = t_42.f_7.clone();
t_45 = k_std_map_get_c0f25c9a_u(t_43, t_44, x_36.clone());
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_47 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_46 = __f0.clone();
r_47 = v_46;
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_50 = t_42.f_7.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_52 = k_std_map_insert_7a9d6b06_u(t_51, x_48, x_37, v_35);
t_53 = k_std_map_insert_f262bfb6_u(t_49, t_50, x_36, t_52);
x_54 = Tstrata_types_TenantState { f_7: t_53, ..t_42 };
r_55 = Tstd_Tuple2_dcc56c7f { f_0: x_54, f_1: x_41 };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_55;
t_9 = (t_9).wrapping_add(1u64);
}
t_56 = a0.f_0.clone();
t_57 = t_7.f_0.clone();
t_58 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_57)) };
t_59 = a0.f_2.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_62 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_60 = __f0.clone();
t_61 = t_7.f_1.clone();
r_62 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = Tstrata_types_State { f_0: t_56, f_1: t_58, f_2: r_62 };
}
_ => {
__nm_trap();
}
}
}
return r_63;
}

pub fn k_strata_kernel_segments_pairs_d51a0978(mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstd_Tuple2_8b48a8ec>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Tuple2_8b48a8ec> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstd_Tuple2_8b48a8ec { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Tuple2_8b48a8ec>);
let mut t_8: Arc<Vec<Tstd_Tuple2_8b48a8ec>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_4dab94eb(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_7 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstd_Tuple2_8b48a8ec { k_strata_kernel_segments_pairs_d51a0978_l_4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Tuple2_8b48a8ec>) };
t_8 = Arc::new(Vec::<Tstd_Tuple2_8b48a8ec>::new());
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.pairs");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(a0[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.segments.pairs", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
t_12 = k_std_set_of_array_2b46c823_u(t_3, t_8);
return k_std_set_elements_2a4da366(t_12);
}

pub fn k_strata_kernel_segments_pairs_d51a0978_l_4(mut a0: Tstrata_kernel_segments_Target) -> Tstd_Tuple2_8b48a8ec {
let mut t_5: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_5 = a0.f_0.clone();
t_6 = a0.f_1.clone();
return Tstd_Tuple2_8b48a8ec { f_0: t_5, f_1: t_6 };
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId) -> Tstd_Option_1e1b3699 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: u8 = 0u8;
let mut v_2: i64 = 0i64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_27: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_32: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_33: i64 = 0i64;
let mut v_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_36: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
t_0 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_36 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0.clone();
r_36 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0.clone();
r_36 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_3 = __f0.clone();
t_4 = Big::S(0i64);
t_5 = k_std_str_char_len_96e96389(v_3.clone());
t_6 = __nm_blt(t_4, t_5);
t_7 = k_std_str_char_len_96e96389(v_3.clone());
t_8 = Big::S(96i64);
t_9 = __nm_ble(t_7, t_8);
t_27 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_segments_person_of_a0ed6d69_u_l_10(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_28 = k_std_str_all_chars_2cab6ee1_u(v_3.clone(), t_27);
t_29 = ((t_9) & (t_28));
t_30 = ((t_6) & (t_29));
if (t_30) != 0 {
t_31 = Tstrata_types_PrincipalId { f_0: v_3 };
r_32 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_31)) };
} else {
r_32 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
r_36 = r_32;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_33 = __f0.clone();
r_36 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_34 = __f0.clone();
r_36 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_35 = __f0.clone();
r_36 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_36;
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_u_l_10(mut a0: u32) -> u8 {
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
t_11 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_11) != 0 {
r_26 = 1u8;
} else {
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_25 = 1u8;
} else {
t_15 = k_std_char_code_b1b749bb(a0);
t_16 = Big::S(58i64);
t_17 = __nm_beq(t_15, t_16);
if (t_17) != 0 {
r_24 = 1u8;
} else {
t_18 = k_std_char_code_b1b749bb(a0);
t_19 = Big::S(46i64);
t_20 = __nm_beq(t_18, t_19);
if (t_20) != 0 {
r_23 = 1u8;
} else {
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(45i64);
r_23 = __nm_beq(t_21, t_22);
}
r_24 = r_23;
}
r_25 = r_24;
}
r_26 = r_25;
}
return r_26;
}

pub fn k_strata_kernel_segments_predicate_check_8e73533e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId, mut a4: Tstrata_types_Expr, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_ae1a42f6 {
let mut x_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_3: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut t_4: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_11: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut x_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_32: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_38: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_39: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut t_44: u8 = 0u8;
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_51: Tstrata_types_Result_d495bdd6 = Tstrata_types_Result_d495bdd6::__nm_zero();
let mut t_52: Tstrata_types_Result_d495bdd6 = Tstrata_types_Result_d495bdd6::__nm_zero();
let mut r_53: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
let mut v_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_61: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_62: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_63: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut t_68: u8 = 0u8;
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut r_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_74: Tstrata_types_Result_d495bdd6 = Tstrata_types_Result_d495bdd6::__nm_zero();
let mut r_75: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
x_0 = a5.clone();
t_1 = a0.f_5.clone();
t_2 = k_strata_kernel_segments_analyze_3fa0f092_u(t_1, a2.clone(), a4);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = t_4.f_5.clone();
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(" nodes, reads ")));
t_8 = v_3.f_0.clone();
t_9 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(t_8, a2.clone());
t_10 = Tstd_Tuple2_18786e56 { f_0: 1u8, f_1: Arc::<str>::from("") };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.predicate_check");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = t_11.f_0.clone();
if (t_16) != 0 {
r_19 = t_12;
} else {
t_17 = t_11.f_1.clone();
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", ")));
r_19 = __nm_cat(&*(t_18), &*(t_12));
}
t_11 = Tstd_Tuple2_18786e56 { f_0: 0u8, f_1: r_19 };
t_13 = (t_13).wrapping_add(1u64);
}
t_20 = t_11.f_1.clone();
t_21 = __nm_cat(&*(t_7), &*(t_20));
t_22 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("segment:predicate"), t_21);
x_23 = { let mut __t = a5; let __v = t_22; __nm_push("strata.kernel.segments.predicate_check", &mut __t, __v); __t };
t_24 = v_3.f_0.clone();
x_25 = k_strata_kernel_segments_definer_problems_777608ef_u(a0, a1, a2, a3, t_24);
t_26 = x_23.clone();
t_28 = 0u64;
t_29 = (x_25.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.segments.predicate_check");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = x_25[__nm_ix(t_28)].clone();
t_31 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:field-forbidden"), t_27);
{ let __v = t_31; __nm_push("strata.kernel.segments.predicate_check", &mut t_26, __v); }
t_28 = (t_28).wrapping_add(1u64);
}
x_32 = t_26;
t_33 = __nm_bofu((((x_25.len() as u64)) as u128));
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
t_36 = ((t_35) ^ (1u8));
if (t_36) != 0 {
t_37 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_38 = Tstd_Tuple2_18786e56 { f_0: 1u8, f_1: Arc::<str>::from("") };
t_39 = t_38;
t_41 = 0u64;
t_42 = (x_25.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.segments.predicate_check");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_25[__nm_ix(t_41)].clone();
t_44 = t_39.f_0.clone();
if (t_44) != 0 {
r_47 = t_40;
} else {
t_45 = t_39.f_1.clone();
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from("; ")));
r_47 = __nm_cat(&*(t_46), &*(t_40));
}
t_39 = Tstd_Tuple2_18786e56 { f_0: 0u8, f_1: r_47 };
t_41 = (t_41).wrapping_add(1u64);
}
t_48 = t_39.f_1.clone();
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_37, t_48);
t_50 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_49, x_32.clone());
t_51 = Tstrata_types_Result_d495bdd6 { v: Arc::new(__nm_Tstrata_types_Result_d495bdd6::C1(t_50)) };
r_53 = Tstd_Tuple2_ae1a42f6 { f_0: t_51, f_1: x_32 };
} else {
t_52 = Tstrata_types_Result_d495bdd6 { v: Arc::new(__nm_Tstrata_types_Result_d495bdd6::C0(v_3)) };
r_53 = Tstd_Tuple2_ae1a42f6 { f_0: t_52, f_1: x_23 };
}
r_75 = r_53;
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_54 = __f0.clone();
t_55 = a5;
t_57 = 0u64;
t_58 = (v_54.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.segments.predicate_check");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = v_54[__nm_ix(t_57)].clone();
t_60 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:predicate"), t_56);
{ let __v = t_60; __nm_push("strata.kernel.segments.predicate_check", &mut t_55, __v); }
t_57 = (t_57).wrapping_add(1u64);
}
x_61 = t_55;
t_62 = Tstd_Tuple2_18786e56 { f_0: 1u8, f_1: Arc::<str>::from("") };
t_63 = t_62;
t_65 = 0u64;
t_66 = (v_54.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.segments.predicate_check");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = v_54[__nm_ix(t_65)].clone();
t_68 = t_63.f_0.clone();
if (t_68) != 0 {
r_71 = t_64;
} else {
t_69 = t_63.f_1.clone();
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from("; ")));
r_71 = __nm_cat(&*(t_70), &*(t_64));
}
t_63 = Tstd_Tuple2_18786e56 { f_0: 0u8, f_1: r_71 };
t_65 = (t_65).wrapping_add(1u64);
}
t_72 = t_63.f_1.clone();
t_73 = k_strata_kernel_segments_invalid_67836d3b_u(t_72, x_61.clone());
t_74 = Tstrata_types_Result_d495bdd6 { v: Arc::new(__nm_Tstrata_types_Result_d495bdd6::C1(t_73)) };
r_75 = Tstd_Tuple2_ae1a42f6 { f_0: t_74, f_1: x_61 };
}
_ => {
__nm_trap();
}
}
}
return r_75;
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_9: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_17: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_18: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
x_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1.clone());
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = a1.f_0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("unknown subject object type ")), &*(t_4));
r_32 = { let mut __t = t_3; let __v = t_5; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = v_6.f_2.clone();
x_9 = k_std_map_get_57f6cd71_u(t_7, t_8, a2.clone());
{ let __nm_s = x_9;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_10 = Arc::new(Vec::<Arc<str>>::new());
t_11 = a1.f_0.clone();
t_12 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(".")));
t_14 = a2.f_0.clone();
t_15 = __nm_cat(&*(t_13), &*(t_14));
r_31 = { let mut __t = t_10; let __v = t_15; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_16 = __f0.clone();
t_17 = v_16.f_2.clone();
t_18 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_19 = k_strata_types_FieldType_eq_ed28b960_u(t_17, t_18);
t_20 = v_16.f_3.clone();
t_21 = v_16.f_4.clone();
t_22 = ((t_20) & (t_21));
t_23 = ((t_19) & (t_22));
if (t_23) != 0 {
r_30 = Arc::new(Vec::<Arc<str>>::new());
} else {
t_24 = Arc::new(Vec::<Arc<str>>::new());
t_25 = a1.f_0.clone();
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(".")));
t_27 = a2.f_0.clone();
t_28 = __nm_cat(&*(t_26), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" holds the principal of the person, so it must be a required unique string field (SEG-1548)")));
r_30 = { let mut __t = t_24; let __v = t_29; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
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
return r_32;
}

pub fn k_strata_kernel_segments_reads_now_fa44504a(mut a0: Tstrata_types_Expr) -> u8 {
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
let mut t_10: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_13: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut v_53: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut v_62: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_69: u8 = 0u8;
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.segments.reads_now");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_69 = 1u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
tcp_a0 = v_8;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_reads_now_fa44504a(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_69 = k_std_array_any_69022441_u(t_10, v_9);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_reads_now_fa44504a(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_69 = k_std_array_any_69022441_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
t_16 = k_strata_kernel_segments_reads_now_fa44504a(v_14);
t_17 = k_strata_kernel_segments_reads_now_fa44504a(v_15);
r_69 = ((t_16) | (t_17));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
t_20 = k_strata_kernel_segments_reads_now_fa44504a(v_18);
t_21 = k_strata_kernel_segments_reads_now_fa44504a(v_19);
r_69 = ((t_20) | (t_21));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_22 = __f0.clone();
tcp_a0 = v_22;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_23 = __f0.clone();
tcp_a0 = v_23;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_24 = __f0.clone();
tcp_a0 = v_24;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
t_27 = k_strata_kernel_segments_reads_now_fa44504a(v_25);
t_28 = k_strata_kernel_segments_reads_now_fa44504a(v_26);
r_69 = ((t_27) | (t_28));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = k_strata_kernel_segments_reads_now_fa44504a(v_29);
t_32 = k_strata_kernel_segments_reads_now_fa44504a(v_30);
r_69 = ((t_31) | (t_32));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_33 = __f0.clone();
tcp_a0 = v_33;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_34 = __f0.clone();
tcp_a0 = v_34;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_35 = __f0.clone();
tcp_a0 = v_35;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
v_39 = __f3.clone();
t_40 = k_strata_kernel_segments_reads_now_fa44504a(v_36);
t_41 = k_strata_kernel_segments_reads_now_fa44504a(v_37);
t_42 = k_strata_kernel_segments_reads_now_fa44504a(v_38);
t_43 = k_strata_kernel_segments_reads_now_fa44504a(v_39);
t_44 = ((t_42) | (t_43));
t_45 = ((t_41) | (t_44));
r_69 = ((t_40) | (t_45));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
t_49 = k_strata_kernel_segments_reads_now_fa44504a(v_46);
t_50 = k_strata_kernel_segments_reads_now_fa44504a(v_47);
t_51 = k_strata_kernel_segments_reads_now_fa44504a(v_48);
t_52 = ((t_50) | (t_51));
r_69 = ((t_49) | (t_52));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
t_56 = k_strata_kernel_segments_reads_now_fa44504a(v_54);
t_57 = k_strata_kernel_segments_reads_now_fa44504a(v_55);
r_69 = ((t_56) | (t_57));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = k_strata_kernel_segments_reads_now_fa44504a(v_58);
t_61 = k_strata_kernel_segments_reads_now_fa44504a(v_59);
r_69 = ((t_60) | (t_61));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
tcp_a0 = v_63;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
t_66 = k_strata_kernel_segments_reads_now_fa44504a(v_64);
t_67 = k_strata_kernel_segments_reads_now_fa44504a(v_65);
r_69 = ((t_66) | (t_67));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_68 = __f0.clone();
tcp_a0 = v_68;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_69;
}
}

pub fn k_strata_kernel_segments_reads_of_21f88d02_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads {
let mut t_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_3: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_6: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_7: Big = Big::default();
let mut r_8: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
t_0 = a1.f_2.clone();
t_1 = a1.f_3.clone();
t_2 = k_strata_kernel_segments_analyze_3fa0f092_u(a0, t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_3 = __f0.clone();
r_8 = v_3.f_0.clone();
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_std_set_empty_2e508217();
t_6 = k_std_map_empty_c321d8e6();
t_7 = Big::S(0i64);
r_8 = Tstrata_kernel_segments_Reads { f_0: t_5, f_1: 0u8, f_2: t_6, f_3: 0u8, f_4: 0u8, f_5: t_7 };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<str>, mut a3: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_19: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
t_0 = k_strata_kernel_segments_holds_capability_2de2fb15_u(a0, a1, a2.clone());
if (t_0) != 0 {
t_1 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_2 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(a2.clone()));
t_3 = __nm_cat(&*(Arc::<str>::from("holds ")), &*(a2));
t_4 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_2, t_3);
t_5 = { let mut __t = a3; let __v = t_4; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
r_19 = Tstd_Tuple2_4e3a805f { f_0: t_1, f_1: t_5 };
} else {
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_7 = __nm_cat(&*(Arc::<str>::from("this needs the capability ")), &*(a2.clone()));
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_7);
t_9 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(a2.clone()));
t_10 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(a2.clone()));
t_11 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_9, t_10);
t_12 = { let mut __t = a3.clone(); let __v = t_11; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
t_13 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_8, t_12);
t_14 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_13)) };
t_15 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(a2.clone()));
t_16 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(a2));
t_17 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_15, t_16);
t_18 = { let mut __t = a3; let __v = t_17; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
r_19 = Tstd_Tuple2_4e3a805f { f_0: t_14, f_1: t_18 };
}
return r_19;
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_u(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a1: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
let mut t_5: Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent> = (Arc::new(|_p0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>);
let mut t_6: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
t_5 = { let __c0 = a1.f_0.clone(); let __c1 = a1.f_3.clone(); let __c2 = a1.f_1.clone(); let __c3 = a1.f_4.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { k_strata_kernel_segments_stamp_cc652fbc_u_l_0(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>) };
t_6 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_7 = 0u64;
t_8 = (a0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.stamp");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(a0[__nm_ix(t_7)].clone()); __nm_push("strata.kernel.segments.stamp", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_u_l_0(mut cp_1: Tstrata_types_TenantId, mut cp_2: Tstrata_types_Timestamp, mut cp_3: Tstrata_types_Principal, mut cp_4: Arc<str>, mut a0: Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent {
return Tstrata_kernel_segments_SegmentEvent { f_0: cp_1, f_1: cp_2, f_2: cp_3, f_3: cp_4, f_4: a0 };
}

pub fn k_strata_kernel_segments_suspended_c659b527_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_0: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_3: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
t_0 = a1.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_16 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_5.clone();
x_3 = k_strata_kernel_segments_reads_of_21f88d02_u(t_2, a1.clone());
t_4 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_1.clone())) };
t_5 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_6 = k_strata_kernel_segments_holds_capability_2de2fb15_u(a0.clone(), t_4, t_5);
t_7 = ((t_6) ^ (1u8));
t_8 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_1)) };
t_9 = a1.f_2.clone();
t_10 = a1.f_9.clone();
t_11 = k_strata_kernel_segments_definer_problems_777608ef_u(a0, t_8, t_9, t_10, x_3);
t_12 = __nm_bofu((((t_11.len() as u64)) as u128));
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
t_15 = ((t_14) ^ (1u8));
r_16 = ((t_7) | (t_15));
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_segments_thresholds_c8a32382_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_expr_Env, mut a3: Arc<Vec<i64>>) -> Arc<Vec<i64>> {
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
let mut t_10: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut v_21: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut x_32: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut r_34: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_38: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_45: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_49: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_58: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_61: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_65: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_66: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_68: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_71: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_75: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_76: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_81: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_82: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_84: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a3: Arc<Vec<i64>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.segments.thresholds");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_84 = a3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_84 = a3;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_84 = a3;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_84 = a3;
}
__nm_Tstrata_types_Expr::C4 => {
r_84 = a3;
}
__nm_Tstrata_types_Expr::C5 => {
r_84 = a3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_84 = a3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
tcp_a0 = v_8;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
t_10 = a3;
t_12 = 0u64;
t_13 = (v_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.segments.thresholds");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_9[__nm_ix(t_12)].clone();
t_10 = k_strata_kernel_segments_thresholds_c8a32382_u(t_11, a1.clone(), a2.clone(), t_10);
t_12 = (t_12).wrapping_add(1u64);
}
r_84 = t_10;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_15 = __f0.clone();
t_16 = a3;
t_18 = 0u64;
t_19 = (v_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.segments.thresholds");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = v_15[__nm_ix(t_18)].clone();
t_16 = k_strata_kernel_segments_thresholds_c8a32382_u(t_17, a1.clone(), a2.clone(), t_16);
t_18 = (t_18).wrapping_add(1u64);
}
r_84 = t_16;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
t_24 = k_strata_kernel_segments_affine_73531a67(v_22.clone());
t_25 = k_strata_kernel_segments_reads_now_fa44504a(v_23.clone());
t_26 = ((t_25) ^ (1u8));
t_27 = ((t_24) & (t_26));
if (t_27) != 0 {
r_35 = k_strata_kernel_segments_cross_33a01584_u(v_22, v_23, a1, a2, a3);
} else {
t_28 = k_strata_kernel_segments_affine_73531a67(v_23.clone());
t_29 = k_strata_kernel_segments_reads_now_fa44504a(v_22.clone());
t_30 = ((t_29) ^ (1u8));
t_31 = ((t_28) & (t_30));
if (t_31) != 0 {
r_34 = k_strata_kernel_segments_cross_33a01584_u(v_23, v_22, a1, a2, a3);
} else {
x_32 = k_strata_kernel_segments_thresholds_c8a32382_u(v_22, a1.clone(), a2.clone(), a3);
tcp_a0 = v_23;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_32;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_34 = x_33;
}
r_35 = r_34;
}
r_84 = r_35;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
x_38 = k_strata_kernel_segments_thresholds_c8a32382_u(v_36, a1.clone(), a2.clone(), a3);
tcp_a0 = v_37;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_38;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_39;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_40 = __f0.clone();
tcp_a0 = v_40;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_41 = __f0.clone();
tcp_a0 = v_41;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_42 = __f0.clone();
tcp_a0 = v_42;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
x_45 = k_strata_kernel_segments_thresholds_c8a32382_u(v_43, a1.clone(), a2.clone(), a3);
tcp_a0 = v_44;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_45;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_46;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
x_49 = k_strata_kernel_segments_thresholds_c8a32382_u(v_47, a1.clone(), a2.clone(), a3);
tcp_a0 = v_48;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_49;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_50;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_51 = __f0.clone();
tcp_a0 = v_51;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_52 = __f0.clone();
tcp_a0 = v_52;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_53 = __f0.clone();
tcp_a0 = v_53;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
v_56 = __f2.clone();
v_57 = __f3.clone();
x_58 = k_strata_kernel_segments_thresholds_c8a32382_u(v_54, a1.clone(), a2.clone(), a3);
x_59 = k_strata_kernel_segments_thresholds_c8a32382_u(v_55, a1.clone(), a2.clone(), x_58);
x_60 = k_strata_kernel_segments_thresholds_c8a32382_u(v_56, a1.clone(), a2.clone(), x_59);
tcp_a0 = v_57;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_60;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_61;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
x_65 = k_strata_kernel_segments_thresholds_c8a32382_u(v_62, a1.clone(), a2.clone(), a3);
x_66 = k_strata_kernel_segments_thresholds_c8a32382_u(v_63, a1.clone(), a2.clone(), x_65);
tcp_a0 = v_64;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_66;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_67;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
v_70 = __f2.clone();
x_71 = k_strata_kernel_segments_thresholds_c8a32382_u(v_69, a1.clone(), a2.clone(), a3);
tcp_a0 = v_70;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_71;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_72;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
x_75 = k_strata_kernel_segments_thresholds_c8a32382_u(v_73, a1.clone(), a2.clone(), a3);
tcp_a0 = v_74;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_75;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_76;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
tcp_a0 = v_78;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
x_81 = k_strata_kernel_segments_thresholds_c8a32382_u(v_79, a1.clone(), a2.clone(), a3);
tcp_a0 = v_80;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = x_81;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
r_84 = x_82;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_83 = __f0.clone();
tcp_a0 = v_83;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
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
return r_84;
}
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_segments_Raw, mut a2: Arc<Vec<Arc<str>>>) -> Tstd_Tuple2_929602ba {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_5: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut r_17: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_30: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_31: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_38: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_39: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_40: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_45: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_62: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_72: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut v_77: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_78: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_84: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_85: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_87: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_88: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_89: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut t_94: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_96: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_97: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_98: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
let mut t_103: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_105: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_109: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_111: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_112: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_116: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_117: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_119: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_120: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_123: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_124: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_127: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_128: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_129: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_131: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_132: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_136: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_137: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_138: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_139: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_140: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_144: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_145: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_146: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_147: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_148: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_149: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_151: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_152: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_153: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_155: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_156: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_158: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_159: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_160: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_161: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_164: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_165: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_166: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_167: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_168: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_169: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_170: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_171: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_172: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_173: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_174: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_175: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_176: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_177: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_179: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_180: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_181: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_182: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_183: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_184: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_185: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_187: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_188: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_189: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_190: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_191: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_193: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_194: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_195: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_196: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_197: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_198: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_199: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_201: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_202: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_203: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_204: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_205: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_206: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_207: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_208: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_209: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_210: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_211: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_212: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_214: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_215: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_216: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_217: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_218: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_219: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_220: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_221: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_222: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_223: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_224: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
{ let __nm_s = v_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
t_3 = k_std_str_starts_with_27c40306_u(v_2.clone(), Arc::<str>::from("$"));
if (t_3) != 0 {
t_4 = a1.f_0.clone();
t_5 = a1.f_2.clone();
t_6 = a1.f_3.clone();
t_7 = a1.f_4.clone();
t_8 = Tstrata_kernel_segments_Raw { f_0: t_4, f_1: 1u8, f_2: t_5, f_3: t_6, f_4: t_7 };
r_17 = Tstd_Tuple2_929602ba { f_0: t_8, f_1: a2 };
} else {
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a1.f_0.clone();
t_11 = k_std_set_insert_9d1a40e7_u(t_9, t_10, v_2);
t_12 = a1.f_1.clone();
t_13 = a1.f_2.clone();
t_14 = a1.f_3.clone();
t_15 = a1.f_4.clone();
t_16 = Tstrata_kernel_segments_Raw { f_0: t_11, f_1: t_12, f_2: t_13, f_3: t_14, f_4: t_15 };
r_17 = Tstd_Tuple2_929602ba { f_0: t_16, f_1: a2 };
}
r_30 = r_17;
}
__nm_Tstrata_types_Scope::C1 => {
t_18 = k_strata_kernel_debug_types_Scope_973fbf08(v_1);
t_19 = __nm_cat(&*(Arc::<str>::from("the predicate reads ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(".")));
t_21 = __nm_cat(&*(t_20), &*(v_2));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from("; a segment predicate reads the record of the person, not old or new (SEG-002)")));
t_23 = { let mut __t = a2; let __v = t_22; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_30 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_23 };
}
__nm_Tstrata_types_Scope::C2 => {
t_24 = k_strata_kernel_debug_types_Scope_973fbf08(v_1);
t_25 = __nm_cat(&*(Arc::<str>::from("the predicate reads ")), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(".")));
t_27 = __nm_cat(&*(t_26), &*(v_2));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from("; a segment predicate reads the record of the person, not old or new (SEG-002)")));
t_29 = { let mut __t = a2; let __v = t_28; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_30 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_29 };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_30;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
{ let __nm_s = v_31.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = a1.f_0.clone();
x_36 = k_std_set_insert_9d1a40e7_u(t_34, t_35, v_32.clone());
t_37 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_38 = a1.f_2.clone();
t_39 = k_std_set_empty_f00da84b();
x_40 = k_std_map_get_or_690a5eff_u(t_37, t_38, v_32.clone(), t_39);
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = a1.f_2.clone();
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = k_std_set_insert_9d1a40e7_u(t_43, x_40, v_33);
x_45 = k_std_map_insert_055606eb_u(t_41, t_42, v_32, t_44);
t_46 = a1.f_1.clone();
t_47 = a1.f_3.clone();
t_48 = a1.f_4.clone();
t_49 = Tstrata_kernel_segments_Raw { f_0: x_36, f_1: t_46, f_2: x_45, f_3: t_47, f_4: t_48 };
r_62 = Tstd_Tuple2_929602ba { f_0: t_49, f_1: a2 };
}
__nm_Tstrata_types_Scope::C1 => {
t_50 = k_strata_kernel_debug_types_Scope_973fbf08(v_31);
t_51 = __nm_cat(&*(Arc::<str>::from("the predicate reads ")), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(".")));
t_53 = __nm_cat(&*(t_52), &*(v_32));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from("; a segment predicate reads the record of the person, not old or new (SEG-002)")));
t_55 = { let mut __t = a2; let __v = t_54; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_62 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_55 };
}
__nm_Tstrata_types_Scope::C2 => {
t_56 = k_strata_kernel_debug_types_Scope_973fbf08(v_31);
t_57 = __nm_cat(&*(Arc::<str>::from("the predicate reads ")), &*(t_56));
t_58 = __nm_cat(&*(t_57), &*(Arc::<str>::from(".")));
t_59 = __nm_cat(&*(t_58), &*(v_32));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from("; a segment predicate reads the record of the person, not old or new (SEG-002)")));
t_61 = { let mut __t = a2; let __v = t_60; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_62 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_61 };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_62;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_63 = __f0.clone();
t_64 = __nm_cat(&*(Arc::<str>::from("the predicate reads param.")), &*(v_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from("; a segment predicate has no parameters (SEG-002)")));
t_66 = { let mut __t = a2; let __v = t_65; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_224 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_66 };
}
__nm_Tstrata_types_Expr::C4 => {
t_67 = a1.f_0.clone();
t_68 = a1.f_1.clone();
t_69 = a1.f_2.clone();
t_70 = a1.f_4.clone();
t_71 = Tstrata_kernel_segments_Raw { f_0: t_67, f_1: t_68, f_2: t_69, f_3: 1u8, f_4: t_70 };
r_224 = Tstd_Tuple2_929602ba { f_0: t_71, f_1: a2 };
}
__nm_Tstrata_types_Expr::C5 => {
t_72 = a1.f_0.clone();
t_73 = a1.f_1.clone();
t_74 = a1.f_2.clone();
t_75 = a1.f_3.clone();
t_76 = Tstrata_kernel_segments_Raw { f_0: t_72, f_1: t_73, f_2: t_74, f_3: t_75, f_4: 1u8 };
r_224 = Tstd_Tuple2_929602ba { f_0: t_76, f_1: a2 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_77 = __f0.clone();
t_78 = a1.f_0.clone();
t_79 = a1.f_1.clone();
t_80 = a1.f_2.clone();
t_81 = a1.f_3.clone();
t_82 = Tstrata_kernel_segments_Raw { f_0: t_78, f_1: t_79, f_2: t_80, f_3: t_81, f_4: 1u8 };
r_224 = Tstd_Tuple2_929602ba { f_0: t_82, f_1: a2 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_segments_walk_10df1aa9_u(v_83, a1, a2);
t_85 = t_84.f_0.clone();
t_86 = t_84.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_85, f_1: t_86 };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_87 = __f0.clone();
t_88 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
t_89 = t_88;
t_91 = 0u64;
t_92 = (v_87.len() as u64);
'l_L_93: loop {
__nm_tick("strata.kernel.segments.walk");
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = v_87[__nm_ix(t_91)].clone();
t_94 = t_89.f_0.clone();
t_95 = t_89.f_1.clone();
t_89 = k_strata_kernel_segments_walk_10df1aa9_u(t_90, t_94, t_95);
t_91 = (t_91).wrapping_add(1u64);
}
r_224 = t_89;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_96 = __f0.clone();
t_97 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
t_98 = t_97;
t_100 = 0u64;
t_101 = (v_96.len() as u64);
'l_L_102: loop {
__nm_tick("strata.kernel.segments.walk");
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
t_99 = v_96[__nm_ix(t_100)].clone();
t_103 = t_98.f_0.clone();
t_104 = t_98.f_1.clone();
t_98 = k_strata_kernel_segments_walk_10df1aa9_u(t_99, t_103, t_104);
t_100 = (t_100).wrapping_add(1u64);
}
r_224 = t_98;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
v_107 = __f2.clone();
t_108 = k_strata_kernel_segments_walk_10df1aa9_u(v_106, a1, a2);
t_109 = t_108.f_0.clone();
t_110 = t_108.f_1.clone();
t_111 = k_strata_kernel_segments_walk_10df1aa9_u(v_107, t_109, t_110);
t_112 = t_111.f_0.clone();
t_113 = t_111.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_112, f_1: t_113 };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
t_116 = k_strata_kernel_segments_walk_10df1aa9_u(v_114, a1, a2);
t_117 = t_116.f_0.clone();
t_118 = t_116.f_1.clone();
t_119 = k_strata_kernel_segments_walk_10df1aa9_u(v_115, t_117, t_118);
t_120 = t_119.f_0.clone();
t_121 = t_119.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_120, f_1: t_121 };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_122 = __f0.clone();
t_123 = k_strata_kernel_segments_walk_10df1aa9_u(v_122, a1, a2);
t_124 = t_123.f_0.clone();
t_125 = t_123.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_124, f_1: t_125 };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_126 = __f0.clone();
t_127 = k_strata_kernel_segments_walk_10df1aa9_u(v_126, a1, a2);
t_128 = t_127.f_0.clone();
t_129 = t_127.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_128, f_1: t_129 };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_130 = __f0.clone();
t_131 = k_strata_kernel_segments_walk_10df1aa9_u(v_130, a1, a2);
t_132 = t_131.f_0.clone();
t_133 = t_131.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_132, f_1: t_133 };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
t_136 = k_strata_kernel_segments_walk_10df1aa9_u(v_134, a1, a2);
t_137 = t_136.f_0.clone();
t_138 = t_136.f_1.clone();
t_139 = k_strata_kernel_segments_walk_10df1aa9_u(v_135, t_137, t_138);
t_140 = t_139.f_0.clone();
t_141 = t_139.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_140, f_1: t_141 };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_142 = __f0.clone();
v_143 = __f1.clone();
t_144 = k_strata_kernel_segments_walk_10df1aa9_u(v_142, a1, a2);
t_145 = t_144.f_0.clone();
t_146 = t_144.f_1.clone();
t_147 = k_strata_kernel_segments_walk_10df1aa9_u(v_143, t_145, t_146);
t_148 = t_147.f_0.clone();
t_149 = t_147.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_148, f_1: t_149 };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_150 = __f0.clone();
t_151 = k_strata_kernel_segments_walk_10df1aa9_u(v_150, a1, a2);
t_152 = t_151.f_0.clone();
t_153 = t_151.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_152, f_1: t_153 };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_154 = __f0.clone();
t_155 = k_strata_kernel_segments_walk_10df1aa9_u(v_154, a1, a2);
t_156 = t_155.f_0.clone();
t_157 = t_155.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_156, f_1: t_157 };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_158 = __f0.clone();
t_159 = k_strata_kernel_segments_walk_10df1aa9_u(v_158, a1, a2);
t_160 = t_159.f_0.clone();
t_161 = t_159.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_160, f_1: t_161 };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_162 = __f0.clone();
v_163 = __f1.clone();
v_164 = __f2.clone();
v_165 = __f3.clone();
t_166 = k_strata_kernel_segments_walk_10df1aa9_u(v_162, a1, a2);
t_167 = t_166.f_0.clone();
t_168 = t_166.f_1.clone();
t_169 = k_strata_kernel_segments_walk_10df1aa9_u(v_163, t_167, t_168);
t_170 = t_169.f_0.clone();
t_171 = t_169.f_1.clone();
t_172 = k_strata_kernel_segments_walk_10df1aa9_u(v_164, t_170, t_171);
t_173 = t_172.f_0.clone();
t_174 = t_172.f_1.clone();
t_175 = k_strata_kernel_segments_walk_10df1aa9_u(v_165, t_173, t_174);
t_176 = t_175.f_0.clone();
t_177 = t_175.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_176, f_1: t_177 };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_178 = __f0.clone();
v_179 = __f1.clone();
v_180 = __f2.clone();
t_181 = k_strata_kernel_segments_walk_10df1aa9_u(v_178, a1, a2);
t_182 = t_181.f_0.clone();
t_183 = t_181.f_1.clone();
t_184 = k_strata_kernel_segments_walk_10df1aa9_u(v_179, t_182, t_183);
t_185 = t_184.f_0.clone();
t_186 = t_184.f_1.clone();
t_187 = k_strata_kernel_segments_walk_10df1aa9_u(v_180, t_185, t_186);
t_188 = t_187.f_0.clone();
t_189 = t_187.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_188, f_1: t_189 };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_190 = __f0.clone();
v_191 = __f1.clone();
v_192 = __f2.clone();
t_193 = k_strata_kernel_segments_walk_10df1aa9_u(v_191, a1, a2);
t_194 = t_193.f_0.clone();
t_195 = t_193.f_1.clone();
t_196 = k_strata_kernel_segments_walk_10df1aa9_u(v_192, t_194, t_195);
t_197 = t_196.f_0.clone();
t_198 = t_196.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_197, f_1: t_198 };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
t_201 = k_strata_kernel_segments_walk_10df1aa9_u(v_199, a1, a2);
t_202 = t_201.f_0.clone();
t_203 = t_201.f_1.clone();
t_204 = k_strata_kernel_segments_walk_10df1aa9_u(v_200, t_202, t_203);
t_205 = t_204.f_0.clone();
t_206 = t_204.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_205, f_1: t_206 };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
t_209 = k_strata_kernel_segments_walk_10df1aa9_u(v_208, a1, a2);
t_210 = t_209.f_0.clone();
t_211 = t_209.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_210, f_1: t_211 };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
t_214 = k_strata_kernel_segments_walk_10df1aa9_u(v_212, a1, a2);
t_215 = t_214.f_0.clone();
t_216 = t_214.f_1.clone();
t_217 = k_strata_kernel_segments_walk_10df1aa9_u(v_213, t_215, t_216);
t_218 = t_217.f_0.clone();
t_219 = t_217.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_218, f_1: t_219 };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_220 = __f0.clone();
t_221 = k_strata_kernel_segments_walk_10df1aa9_u(v_220, a1, a2);
t_222 = t_221.f_0.clone();
t_223 = t_221.f_1.clone();
r_224 = Tstd_Tuple2_929602ba { f_0: t_222, f_1: t_223 };
}
_ => {
__nm_trap();
}
}
}
return r_224;
}

